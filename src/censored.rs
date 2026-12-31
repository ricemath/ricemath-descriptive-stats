//! Statistics for data with limits: the product-limit (Kaplan-Meier) estimate, a log-rank
//! and a Gehan test of two samples, and a generalized Kendall association.
//!
//! A data set is a slice of finite values and a slice `detected` of the same length: `true`
//! is a measured value, `false` is a limit. With [`Censoring::Right`] each limit is a lower
//! limit (the true value is larger). With [`Censoring::Left`] each limit is an upper limit
//! (the true value is smaller).
//!
//! **All functions assume that the censoring does not depend on the true value.** When it
//! does, the results are biased and no function here can tell.
//!
//! The rule of reflection: the `Left` case of the values `x` is the `Right` case of the
//! values `-x`. The code walks the data in the order of the reflected values and changes the
//! sign of a result where it is a value of `x`.
//!
//! Risk set, `Right`: at each distinct detected value `y`, `n(y)` is the count of values
//! (detected or not) that are `>= y`, and `d(y)` is the count of detected values equal to
//! `y`. A limit equal to a detected value counts as larger than it. For `Left`, `n(y)` is
//! the count of values `<= y`.
//!
//! The equations are derived from the definitions; the method names (product-limit
//! estimate, Greenwood variance, log-rank test, Gehan test, generalized Kendall statistic)
//! are cited with `read: none` and `locator: missing`. The functions sort through an index
//! slice `order` as [`crate::order::rank`] does: the data stay as they are. All results are
//! numbers without a unit, except values of the data, which keep their unit.

use core::cmp::Ordering;

use crate::error::{Error, check_data, check_len, invalid, no_value};
use crate::float::Float;
use crate::support::{Sum, count_of, normal_sf};
use crate::types::Alternative;

/// The kind of the limits of a data set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Censoring {
    /// Each limit is a lower limit: the true value is larger.
    Right,
    /// Each limit is an upper limit: the true value is smaller.
    Left,
}

/// The weight of a two-sample test with limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CensoredWeight {
    /// The weight 1 at each detected value (the log-rank test).
    Logrank,
    /// The weight `n_j`, the size of the pooled risk set (the Gehan test).
    Gehan,
}

/// The result of [`kaplan_meier`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KaplanMeier<T> {
    /// The number `r` of distinct detected values; the output slices hold `r` entries.
    pub steps: usize,
    /// The estimate of `P(X < y_1)`: 0 for `Right`, the product over all steps for `Left`.
    pub below_first: T,
    /// The Greenwood variance of `below_first`.
    pub below_first_variance: T,
}

/// The result of [`kaplan_meier_mean`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KaplanMeierMean<T> {
    /// The mean of the estimated distribution.
    pub mean: T,
    /// The variance of the mean.
    pub variance: T,
    /// `true` when the estimate does not reach 0 (`Right`) or 1 (`Left`) at the last
    /// step. The mean then places the remaining probability at the largest value (for
    /// `Left` at the smallest), so it is a bound.
    pub restricted: bool,
}

/// An interval for a probability, from [`kaplan_meier_interval`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CensoredInterval<T> {
    /// The lower end.
    pub low: T,
    /// The upper end.
    pub high: T,
}

/// The result of [`logrank_test`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogrankResult<T> {
    /// The weighted score `L`.
    pub score: T,
    /// The variance `V` of the score (the hypergeometric variance at each step).
    pub variance: T,
    /// The standardized statistic; positive means larger values in the first sample.
    pub statistic: T,
    /// The p-value (normal tail).
    pub p_value: T,
}

/// The result of [`generalized_kendall`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CensoredKendall<T> {
    /// The coefficient `S / sqrt(A2 B2)`.
    pub tau: T,
    /// The score `S`.
    pub score: T,
    /// The variance of `S` over all pairings of `x` with `y`.
    pub variance: T,
    /// `S / sqrt(variance)`.
    pub statistic: T,
    /// The p-value (normal tail, no continuity correction).
    pub p_value: T,
}

/// The counts at one distinct detected value of the reflected walk.
struct Step<T> {
    y: T,
    n1: usize,
    n2: usize,
    d1: usize,
    d2: usize,
}

/// One or two samples with their flags, addressed by one pooled index.
struct Pool<'a, T> {
    x: &'a [T],
    xd: &'a [bool],
    y: &'a [T],
    yd: &'a [bool],
}

fn cnt<T: Float>(n: usize) -> T {
    count_of(n).unwrap_or(T::NAN)
}

fn check_flags(values: usize, detected: usize, name: &'static str) -> Result<(), Error> {
    if values == detected {
        Ok(())
    } else {
        Err(invalid(name, "must have the length of the values"))
    }
}

impl<T: Float> Pool<'_, T> {
    fn len(&self) -> usize {
        self.x.len() + self.y.len()
    }

    fn val(&self, i: usize) -> T {
        let v = if i < self.x.len() {
            self.x.get(i)
        } else {
            self.y.get(i - self.x.len())
        };
        v.copied().unwrap_or(T::NAN)
    }

    fn det(&self, i: usize) -> bool {
        let d = if i < self.x.len() {
            self.xd.get(i)
        } else {
            self.yd.get(i - self.x.len())
        };
        d.copied().unwrap_or(false)
    }

    /// The pooled indices in increasing order of value (ties by index).
    fn sorted<'o>(&self, order: &'o mut [usize]) -> Result<&'o [usize], Error> {
        check_len("order", order.len(), self.len())?;
        let ord = order.get_mut(..self.len()).unwrap_or_default();
        for (i, slot) in ord.iter_mut().enumerate() {
            *slot = i;
        }
        ord.sort_unstable_by(|&i, &j| {
            self.val(i)
                .partial_cmp(&self.val(j))
                .unwrap_or(Ordering::Equal)
                .then(i.cmp(&j))
        });
        Ok(ord)
    }

    /// Calls `f` at each distinct detected value in increasing order of the reflected
    /// values (`Left`: from the largest value down, `y` with the sign changed).
    fn walk(&self, ord: &[usize], left: bool, mut f: impl FnMut(Step<T>)) {
        let n = ord.len();
        let at = |p: usize| {
            ord.get(if left { n - 1 - p } else { p })
                .copied()
                .unwrap_or(0)
        };
        let (mut passed1, mut passed2) = (0_usize, 0_usize);
        let mut p = 0;
        while p < n {
            let v = self.val(at(p));
            let (mut c1, mut c2, mut d1, mut d2) = (0_usize, 0_usize, 0_usize, 0_usize);
            let mut q = p;
            while q < n && self.val(at(q)) == v {
                let i = at(q);
                let det = usize::from(self.det(i));
                if i < self.x.len() {
                    c1 += 1;
                    d1 += det;
                } else {
                    c2 += 1;
                    d2 += det;
                }
                q += 1;
            }
            if d1 + d2 > 0 {
                f(Step {
                    y: if left { -v } else { v },
                    n1: self.x.len() - passed1,
                    n2: self.y.len() - passed2,
                    d1,
                    d2,
                });
            }
            passed1 += c1;
            passed2 += c2;
            p = q;
        }
    }
}

fn single<'a, T: Float>(values: &'a [T], detected: &'a [bool]) -> Result<Pool<'a, T>, Error> {
    check_data("values", values, 1)?;
    check_flags(values.len(), detected.len(), "detected")?;
    Ok(Pool {
        x: values,
        xd: detected,
        y: &[],
        yd: &[],
    })
}

/// The Greenwood term `d / (n (n - d))`, 0 when `n = d`.
fn greenwood<T: Float>(n: usize, d: usize) -> T {
    if n == d {
        T::ZERO
    } else {
        cnt::<T>(d) / (cnt::<T>(n) * cnt::<T>(n - d))
    }
}

fn put<T: Copy>(slice: &mut [T], i: usize, v: T) {
    if let Some(slot) = slice.get_mut(i) {
        *slot = v;
    }
}

/// The product-limit estimate of the distribution function `F(t) = P(X <= t)` of data with
/// limits, with the variance of Greenwood. Use it for survival times and for values with
/// detection limits.
///
/// The outputs hold, for each distinct detected value `y_1 < ... < y_r` in increasing order,
/// `y_j`, `F(y_j)` and the variance of `F(y_j)`. For `Right`,
/// `F(y_j) = 1 - prod_(i<=j) (1 - d_i/n_i)` and the variance is
/// `S_j^2 sum_(i<=j) d_i/(n_i (n_i - d_i))` with `S_j = 1 - F(y_j)`. For `Left`,
/// `F(y_j) = prod_(i>j) (1 - d_i/n_i)` (1 for `j = r`) and the variance is
/// `F(y_j)^2 sum_(i>j) d_i/(n_i (n_i - d_i))`. A term with `n_i = d_i` is 0. The result
/// holds `steps` (`r`), `below_first` (the estimate of `P(X < y_1)`) and its variance.
///
/// Inputs: `values` (the unit of the data, finite), `detected` (same length), `order` (at
/// least `values.len()` entries, work memory), and the three outputs (at least `r` entries
/// each). The data stay as they are.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"values"` (empty or not finite), `"detected"` (length),
/// `"order"`, `"out_values"`, `"out_cdf"` or `"out_variance"` (too short).
/// [`Error::NoValue`] means no value is detected.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Censoring, kaplan_meier};
/// let values = [1.0_f64, 2.0, 2.0, 3.0, 4.0];
/// let detected = [true, true, false, true, false];
/// let (mut o, mut v, mut f, mut var) = ([0; 5], [0.0; 5], [0.0; 5], [0.0; 5]);
/// let r = kaplan_meier(&values, &detected, Censoring::Right, &mut o, &mut v, &mut f, &mut var)
///     .unwrap();
/// assert_eq!(r.steps, 3);
/// assert!((f[0] - 0.2).abs() < 1e-15 && (f[1] - 0.4).abs() < 1e-15);
/// ```
///
/// # See also
/// [`kaplan_meier_at()`]; reading: [Kaplan-Meier estimator](https://en.wikipedia.org/wiki/Kaplan%E2%80%93Meier_estimator).
///
/// # References
///
/// Method: `docs/methods/censored.md#kaplan_meier`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 8.2.1.5; taken from another text; the work itself was not read.
pub fn kaplan_meier<T: Float>(
    values: &[T],
    detected: &[bool],
    censoring: Censoring,
    order: &mut [usize],
    out_values: &mut [T],
    out_cdf: &mut [T],
    out_variance: &mut [T],
) -> Result<KaplanMeier<T>, Error> {
    let pool = single(values, detected)?;
    let ord = pool.sorted(order)?;
    let left = censoring == Censoring::Left;
    let mut r = 0_usize;
    pool.walk(ord, left, |_| r += 1);
    if r == 0 {
        return Err(no_value("no value is detected"));
    }
    check_len("out_values", out_values.len(), r)?;
    check_len("out_cdf", out_cdf.len(), r)?;
    check_len("out_variance", out_variance.len(), r)?;
    let (mut s, mut g, mut k) = (T::ONE, T::ZERO, 0_usize);
    pool.walk(ord, left, |st| {
        let (n, d) = (st.n1, st.d1);
        if left {
            let j = r - 1 - k;
            put(out_values, j, -st.y);
            put(out_cdf, j, s);
            put(out_variance, j, s * s * g);
        }
        s = s * (T::ONE - cnt::<T>(d) / cnt::<T>(n));
        g = g + greenwood::<T>(n, d);
        if !left {
            put(out_values, k, st.y);
            put(out_cdf, k, T::ONE - s);
            put(out_variance, k, s * s * g);
        }
        k += 1;
    });
    let (below_first, below_first_variance) = if left {
        (s, s * s * g)
    } else {
        (T::ZERO, T::ZERO)
    };
    Ok(KaplanMeier {
        steps: r,
        below_first,
        below_first_variance,
    })
}

fn check_steps<T: Float>(values: &[T], cdf: &[T], below: T) -> Result<(), Error> {
    check_data("steps_values", values, 1)?;
    check_flags(values.len(), cdf.len(), "steps_cdf")?;
    check_data("steps_cdf", cdf, 1)?;
    if below.is_finite() {
        Ok(())
    } else {
        Err(invalid("below_first", "must be finite"))
    }
}

/// The estimate `F(t)` from the outputs of [`kaplan_meier`]: `below_first` for `t < y_1`,
/// else `F(y_j)` of the largest `y_j <= t`. Use it to read the estimate at one point.
///
/// `t` has the unit of the data. `steps_values` must be increasing.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"t"` (not finite), `"steps_values"`, `"steps_cdf"` (empty,
/// not finite, or of different length) or `"below_first"` (not finite).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::kaplan_meier_at;
/// let f = kaplan_meier_at(2.5_f64, &[1.0, 2.0, 3.0], &[0.2, 0.4, 0.7], 0.0).unwrap();
/// assert_eq!(f, 0.4);
/// ```
///
/// # See also
/// [`kaplan_meier()`], [`kaplan_meier_quantile()`]; reading: [Step function](https://en.wikipedia.org/wiki/Step_function).
///
/// # References
///
/// Method: `docs/methods/censored.md#kaplan_meier_at`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 8.2.1.5; taken from another text; the work itself was not read.
pub fn kaplan_meier_at<T: Float>(
    t: T,
    steps_values: &[T],
    steps_cdf: &[T],
    below_first: T,
) -> Result<T, Error> {
    if !t.is_finite() {
        return Err(invalid("t", "must be finite"));
    }
    check_steps(steps_values, steps_cdf, below_first)?;
    let k = steps_values.partition_point(|&y| y <= t);
    Ok(k.checked_sub(1)
        .and_then(|j| steps_cdf.get(j).copied())
        .unwrap_or(below_first))
}

/// The quantile of the estimate: the smallest `y_j` with `F(y_j) >= p`, for `p` above 0 and
/// below 1. `p = 1/2` is the median. Use it to find a median or a percentile with limits in
/// the data.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"p"` (not above 0 and below 1) or an input of
/// [`kaplan_meier_at`]. [`Error::NoValue`] means `p <= below_first` (the quantile lies among
/// the upper limits) or no `F(y_j)` reaches `p` (it lies among the lower limits).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::kaplan_meier_quantile;
/// let q = kaplan_meier_quantile(0.5_f64, &[1.0, 2.0, 3.0], &[0.2, 0.4, 0.7], 0.0).unwrap();
/// assert_eq!(q, 3.0);
/// ```
///
/// # See also
/// [`kaplan_meier()`], [`kaplan_meier_at()`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
///
/// # References
///
/// Method: `docs/methods/censored.md#kaplan_meier_quantile`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 8.2.1.5; taken from another text; the work itself was not read.
pub fn kaplan_meier_quantile<T: Float>(
    p: T,
    steps_values: &[T],
    steps_cdf: &[T],
    below_first: T,
) -> Result<T, Error> {
    if !(p > T::ZERO && p < T::ONE) {
        return Err(invalid("p", "must be above 0 and below 1"));
    }
    check_steps(steps_values, steps_cdf, below_first)?;
    if p <= below_first {
        return Err(no_value("the quantile lies among the upper limits"));
    }
    steps_cdf
        .iter()
        .position(|&f| f >= p)
        .and_then(|j| steps_values.get(j).copied())
        .ok_or_else(|| no_value("the quantile lies among the lower limits"))
}

/// The mean of the product-limit estimate, with its variance. Use it for the mean of values
/// with limits.
///
/// For `Right`, with `x_max` the largest of all values, `y_(r+1) = x_max` and `S_j` as in
/// [`kaplan_meier`]: `mean = y_1 + sum_(j=1..r) S_j (y_(j+1) - y_j)`; with
/// `A_j = sum_(i=j..r) S_i (y_(i+1) - y_i)` the variance is
/// `sum_j A_j^2 d_j/(n_j (n_j - d_j))` (a term with `n_j = d_j` is 0). `Left` reflects the
/// data and changes the sign of the mean. `restricted` is `true` when `S_r` is above 0:
/// then the estimate does not reach 0 and the mean has the remaining probability at
/// `x_max` (for `Left` at the smallest value), so it is a bound, not an estimate.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"values"`, `"detected"` or `"order"`.
/// [`Error::NoValue`] means no value is detected or the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Censoring, kaplan_meier_mean};
/// let r = kaplan_meier_mean(&[1.0_f64, 2.0, 3.0], &[true; 3], Censoring::Right, &mut [0; 3])
///     .unwrap();
/// assert!((r.mean - 2.0).abs() < 1e-15 && !r.restricted);
/// ```
///
/// # See also
/// [`kaplan_meier()`]; reading: [Kaplan-Meier estimator](https://en.wikipedia.org/wiki/Kaplan%E2%80%93Meier_estimator).
///
/// # References
///
/// Method: `docs/methods/censored.md#kaplan_meier_mean`.
pub fn kaplan_meier_mean<T: Float>(
    values: &[T],
    detected: &[bool],
    censoring: Censoring,
    order: &mut [usize],
) -> Result<KaplanMeierMean<T>, Error> {
    let pool = single(values, detected)?;
    let ord = pool.sorted(order)?;
    let left = censoring == Censoring::Left;
    let mut top = -T::INFINITY;
    for &v in values {
        top = top.max(if left { -v } else { v });
    }
    let mut total = Sum::new();
    let ends = km_terms(&pool, ord, left, top, |s, delta, _| total.add(s * delta));
    let (first, last_s) = ends.ok_or_else(|| no_value("no value is detected"))?;
    let t = total.value();
    let mut part = T::ZERO;
    let mut var = Sum::new();
    km_terms(&pool, ord, left, top, |s, delta, h| {
        let a = t - part;
        var.add(a * a * h);
        part = part + s * delta;
    });
    let mean = first + t;
    crate::error::value(mean)?;
    Ok(KaplanMeierMean {
        mean: if left { -mean } else { mean },
        variance: crate::error::value(var.value())?,
        restricted: last_s > T::ZERO,
    })
}

/// Calls `f(S_j, y_(j+1) - y_j, h_j)` for each reflected step; returns the first reflected
/// value and the last `S_j`.
fn km_terms<T: Float>(
    pool: &Pool<'_, T>,
    ord: &[usize],
    left: bool,
    top: T,
    mut f: impl FnMut(T, T, T),
) -> Option<(T, T)> {
    let mut s = T::ONE;
    let mut first = None;
    let mut pending: Option<(T, T, T)> = None;
    pool.walk(ord, left, |st| {
        s = s * (T::ONE - cnt::<T>(st.d1) / cnt::<T>(st.n1));
        if first.is_none() {
            first = Some(st.y);
        }
        if let Some((py, ps, ph)) = pending {
            f(ps, st.y - py, ph);
        }
        pending = Some((st.y, s, greenwood::<T>(st.n1, st.d1)));
    });
    if let Some((py, ps, ph)) = pending {
        f(ps, top - py, ph);
    }
    first.map(|y| (y, s))
}

/// The upper-tail point `z` with `P(Z > z) = q` for the standard normal law, by bisection.
fn normal_upper_point(q: f64) -> f64 {
    let (mut lo, mut hi) = (0.0_f64, 40.0_f64);
    for _ in 0..200 {
        let mid = f64::midpoint(lo, hi);
        if normal_sf(mid) > q {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    f64::midpoint(lo, hi)
}

/// An interval `[low, high]` for `F` at one point that stays between 0 and 1. Use it to show
/// the uncertainty of one estimate.
///
/// With `P = cdf` for `Left` and `P = 1 - cdf` for `Right` (the product of
/// [`kaplan_meier`]), `z` the standard normal quantile at `(1 + level)/2` and
/// `u = z sqrt(variance) / (P |ln P|)`, the ends for `P` are `P^exp(u)` and `P^exp(-u)`; for
/// `Right` they are changed back to `F`. This is the normal interval of `ln(-ln P)`.
/// `level` is above 0 and below 1, with no default.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"cdf"` (outside `[0, 1]`), `"variance"` (negative or not
/// finite) or `"level"` (not above 0 and below 1). [`Error::NoValue`] means `P = 0` or
/// `P = 1`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Censoring, kaplan_meier_interval};
/// let i = kaplan_meier_interval(0.4_f64, 0.02, Censoring::Right, 0.95).unwrap();
/// assert!(0.0 < i.low && i.low < 0.4 && 0.4 < i.high && i.high < 1.0);
/// ```
///
/// # See also
/// [`kaplan_meier()`]; reading: [Confidence interval](https://en.wikipedia.org/wiki/Confidence_interval).
///
/// # References
///
/// Method: `docs/methods/censored.md#kaplan_meier_interval`.
pub fn kaplan_meier_interval<T: Float>(
    cdf: T,
    variance: T,
    censoring: Censoring,
    level: T,
) -> Result<CensoredInterval<T>, Error> {
    if !(cdf.is_finite() && cdf >= T::ZERO && cdf <= T::ONE) {
        return Err(invalid("cdf", "must be finite, at least 0 and at most 1"));
    }
    if !(variance.is_finite() && variance >= T::ZERO) {
        return Err(invalid("variance", "must be finite and not negative"));
    }
    if !(level > T::ZERO && level < T::ONE) {
        return Err(invalid("level", "must be above 0 and below 1"));
    }
    let right = censoring == Censoring::Right;
    let p = if right { T::ONE - cdf } else { cdf };
    if !(p > T::ZERO && p < T::ONE) {
        return Err(no_value("the estimate is 0 or 1"));
    }
    let z = T::from_f64(normal_upper_point(((T::ONE - level) * T::HALF).to_f64()));
    let ln_p = p.ln();
    let u = z * variance.sqrt() / (p * ln_p.abs());
    let shrunk = (u.exp() * ln_p).exp();
    let grown = ((-u).exp() * ln_p).exp();
    let (low, high) = if right {
        (T::ONE - grown, T::ONE - shrunk)
    } else {
        (shrunk, grown)
    };
    Ok(CensoredInterval { low, high })
}

fn tail<T: Float>(z: T, alternative: Alternative) -> T {
    match alternative {
        Alternative::Greater => normal_sf(z),
        Alternative::Less => normal_sf(-z),
        Alternative::TwoSided => (T::TWO * normal_sf(z.abs())).min(T::ONE),
    }
}

/// A log-rank or Gehan test of two samples with the same kind of limits. Use it to compare two
/// groups of survival times or of values with detection limits.
///
/// At each distinct detected value `j` of the pooled data, `n_1j`, `n_2j` are the risk sets
/// and `d_1j`, `d_2j` the detected counts of the two samples, `n_j = n_1j + n_2j`,
/// `d_j = d_1j + d_2j`. With the weight `w_j` (1 for [`CensoredWeight::Logrank`], `n_j` for
/// [`CensoredWeight::Gehan`]): `L = sum_j w_j (d_1j - d_j n_1j/n_j)` and
/// `V = sum_j w_j^2 d_j (n_1j/n_j)(n_2j/n_j)(n_j - d_j)/(n_j - 1)` (a term with `n_j = 1` is
/// 0). Each term of `V` is the variance of the hypergeometric law of `d_1j` for fixed `n_1j`,
/// `n_2j` and `d_j`; it is used for both weights. The statistic is `-L/sqrt(V)` for `Right`
/// and `+L/sqrt(V)` for `Left`, so a positive value means larger values in the first
/// sample. The p-value is the normal tail of `alternative`.
///
/// `order` needs `x.len() + y.len()` entries.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"y"`, `"x_detected"`, `"y_detected"` or `"order"`.
/// [`Error::NoValue`] means no value is detected or `V = 0`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Alternative, CensoredWeight, Censoring, logrank_test};
/// let (x, y) = ([1.0_f64, 2.0, 3.0], [4.0, 5.0, 6.0]);
/// let r = logrank_test(&x, &[true; 3], &y, &[true; 3], Censoring::Right,
///     CensoredWeight::Logrank, Alternative::TwoSided, &mut [0; 6]).unwrap();
/// assert!(r.statistic < 0.0 && r.p_value < 0.1);
/// ```
///
/// # See also
/// [`kaplan_meier()`], [`crate::mann_whitney::mann_whitney()`]; reading: [Logrank test](https://en.wikipedia.org/wiki/Logrank_test).
///
/// # References
///
/// Method: `docs/methods/censored.md#logrank_test`.
pub fn logrank_test<T: Float>(
    x: &[T],
    x_detected: &[bool],
    y: &[T],
    y_detected: &[bool],
    censoring: Censoring,
    weight: CensoredWeight,
    alternative: Alternative,
    order: &mut [usize],
) -> Result<LogrankResult<T>, Error> {
    check_data("x", x, 1)?;
    check_flags(x.len(), x_detected.len(), "x_detected")?;
    check_data("y", y, 1)?;
    check_flags(y.len(), y_detected.len(), "y_detected")?;
    let pool = Pool {
        x,
        xd: x_detected,
        y,
        yd: y_detected,
    };
    let ord = pool.sorted(order)?;
    let (mut score, mut variance) = (Sum::new(), Sum::new());
    let mut any = false;
    pool.walk(ord, censoring == Censoring::Left, |st| {
        any = true;
        let (n1, n2) = (cnt::<T>(st.n1), cnt::<T>(st.n2));
        let (d1, d) = (cnt::<T>(st.d1), cnt::<T>(st.d1 + st.d2));
        let n = n1 + n2;
        let w = match weight {
            CensoredWeight::Logrank => T::ONE,
            CensoredWeight::Gehan => n,
        };
        score.add(w * (d1 - d * n1 / n));
        if n > T::ONE {
            variance.add(w * w * d * (n1 / n) * (n2 / n) * (n - d) / (n - T::ONE));
        }
    });
    let (l, v) = (score.value(), variance.value());
    if !any || v.is_nan() || v <= T::ZERO {
        return Err(no_value("no value is detected or the variance is zero"));
    }
    let root = v.sqrt();
    let statistic = if censoring == Censoring::Right {
        -l / root
    } else {
        l / root
    };
    Ok(LogrankResult {
        score: l,
        variance: v,
        statistic,
        p_value: tail(statistic, alternative),
    })
}

/// `+1` when `x_i` is certainly smaller than `x_j`, `-1` when certainly larger, else 0.
fn certain<T: Float>(v: &[T], d: &[bool], left: bool, i: usize, j: usize) -> T {
    let flag = |k: usize| d.get(k).copied().unwrap_or(false);
    let smaller = |a: usize, b: usize| {
        let (va, vb) = (v.get(a), v.get(b));
        va < vb && flag(if left { b } else { a })
    };
    match (smaller(i, j), smaller(j, i)) {
        (true, false) => T::ONE,
        (false, true) => -T::ONE,
        _ => T::ZERO,
    }
}

/// The association of `N >= 3` pairs in which `x`, `y` or both can be limits. Use it to measure
/// whether two variables rise together when some values are limits.
///
/// `a_ij` is +1 when `x_i` is certainly smaller than `x_j`, -1 when certainly larger, 0
/// when they are equal or the order is not known; `b_ij` is the same for `y`. For `Right`,
/// `x_i` is certainly smaller than `x_j` when `x_i` is detected and the value `x_i` is below
/// the value `x_j`. For `Left`, when `x_j` is detected and the value `x_i` is below the
/// value `x_j`. Two equal values give 0, also when one is a limit.
///
/// `S = sum_(i,j) a_ij b_ij` over the ordered pairs. With `A2 = sum a_ij^2`,
/// `A3 = sum_i (sum_j a_ij)^2 - A2` and `B2`, `B3` the same for `b`,
/// `Var(S) = 4 A3 B3/(N (N-1)(N-2)) + 2 A2 B2/(N (N-1))`: the exact variance over all `N!`
/// ways to pair the `x` with the `y`. `tau = S/sqrt(A2 B2)`, `statistic = S/sqrt(Var(S))`,
/// and the p-value is the normal tail of `alternative` without continuity correction.
/// Memory: none; time `N^2`. Without limits `tau` equals the tau-b of
/// [`crate::kendall_tau_b()`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"y"` (fewer than 3, not finite, or of different
/// length), `"x_detected"` or `"y_detected"`. [`Error::NoValue`] means `A2 = 0`, `B2 = 0` or
/// `Var(S) = 0`, for example when all values are limits.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Alternative, Censoring, generalized_kendall};
/// let r = generalized_kendall(&[1.0_f64, 2.0, 3.0, 4.0], &[true; 4], Censoring::Right,
///     &[1.0, 3.0, 2.0, 4.0], &[true; 4], Censoring::Right, Alternative::TwoSided).unwrap();
/// assert!((r.tau - 2.0 / 3.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`crate::kendall_tau_b()`]; reading: [Kendall rank correlation](https://en.wikipedia.org/wiki/Kendall_rank_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/censored.md#generalized_kendall`.
pub fn generalized_kendall<T: Float>(
    x: &[T],
    x_detected: &[bool],
    x_censoring: Censoring,
    y: &[T],
    y_detected: &[bool],
    y_censoring: Censoring,
    alternative: Alternative,
) -> Result<CensoredKendall<T>, Error> {
    let n = check_data("x", x, 3)?;
    check_flags(x.len(), x_detected.len(), "x_detected")?;
    check_data("y", y, 3)?;
    check_flags(x.len(), y.len(), "y")?;
    check_flags(y.len(), y_detected.len(), "y_detected")?;
    let (xl, yl) = (
        x_censoring == Censoring::Left,
        y_censoring == Censoring::Left,
    );
    let (mut s, mut a2, mut b2) = (Sum::new(), Sum::new(), Sum::new());
    let (mut a3, mut b3) = (Sum::new(), Sum::new());
    for i in 0..x.len() {
        let (mut ra, mut rb) = (T::ZERO, T::ZERO);
        for j in 0..x.len() {
            let a = certain(x, x_detected, xl, i, j);
            let b = certain(y, y_detected, yl, i, j);
            s.add(a * b);
            a2.add(a * a);
            b2.add(b * b);
            ra = ra + a;
            rb = rb + b;
        }
        a3.add(ra * ra);
        b3.add(rb * rb);
    }
    let (a2, b2) = (a2.value(), b2.value());
    let (a3, b3) = (a3.value() - a2, b3.value() - b2);
    if !(a2 > T::ZERO && b2 > T::ZERO) {
        return Err(no_value("no pair of x or of y has a known order"));
    }
    let score = s.value();
    let n1 = n - T::ONE;
    let variance =
        T::from_f64(4.0) * a3 * b3 / (n * n1 * (n - T::TWO)) + T::TWO * a2 * b2 / (n * n1);
    if variance.is_nan() || variance <= T::ZERO {
        return Err(no_value("the variance of the score is zero"));
    }
    let statistic = score / variance.sqrt();
    Ok(CensoredKendall {
        tau: score / (a2 * b2).sqrt(),
        score,
        variance,
        statistic,
        p_value: tail(statistic, alternative),
    })
}

#[rustfmt::skip]
#[path = "generated/censored.rs"]
mod forms;
pub use forms::*;
