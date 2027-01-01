//! Tests that compare empirical distribution functions: Kolmogorov-Smirnov, Kuiper and
//! Anderson-Darling.
//!
//! Every test is two-sided in the sense that a large statistic means disagreement. Equal
//! values are ties (`-0` equals `+0`). The data rules, [`TestResult`], [`Method`], the
//! scratch slices of the caller and the error names are those of
//! [`crate::mann_whitney::mann_whitney`]. The equations are derived from the definitions of
//! the statistics; method names are cited with `read: none` and `locator: missing`.
//!
//! A one-sample test of a model whose parameters were fitted to the same data gives p-values
//! that are too large (the fit makes the data look closer to the model than it is). The
//! one-sample functions here assume a model that was fixed before the data were seen.
//!
//! The p-values of the limit laws and of the Anderson-Darling functions are computed in
//! `f64` inside the function and converted to `T` at the end; the results have no unit.

use crate::error::{Error, check_data, check_len, invalid, no_value};
use crate::float::Float;
use crate::support::{Sum, count_of};
use crate::types::{Method, TestResult};

use core::f64::consts::PI;

/// The result of [`anderson_darling_k_sample`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdKSampleResult<T> {
    /// The statistic `A2`.
    pub statistic: T,
    /// The mean of `A2` without ties, `k - 1`.
    pub mean: T,
    /// The variance of `A2` without ties.
    pub variance: T,
    /// The approximate p-value (an approximation, also without ties).
    pub p_value: T,
}

fn clamp01<T: Float>(v: T) -> T {
    v.max(T::ZERO).min(T::ONE)
}

/// Sum of an alternating or positive series `sum_j sign(j) t(j)` with the stopping rule: stop
/// at the first term of size at or below the epsilon of the type times the sum.
fn series<T: Float>(term: impl Fn(T) -> T, alternate: bool) -> T {
    let mut sum = T::ZERO;
    let mut j = T::ONE;
    let mut sign = T::ONE;
    for _ in 0..10_000 {
        let t = term(j);
        sum = sum + sign * t;
        if t.abs() <= T::EPSILON * sum.abs() {
            break;
        }
        if alternate {
            sign = -sign;
        }
        j = j + T::ONE;
    }
    sum
}

/// Upper tail of the Kolmogorov limit law, `Q(x) = P(K > x)`.
/// Use it to turn a scaled Kolmogorov-Smirnov statistic into a p-value.
///
/// `Q(x) = 2 sum (-1)^(j-1) exp(-2 j^2 x^2)` for `x >= 1`; for `0 < x < 1` the equal form
/// `1 - sqrt(2 pi)/x sum exp(-(2j-1)^2 pi^2/(8 x^2))`. `Q(0) = 1`.
///
/// `x` is finite and at least 0 and has no unit. Accuracy: about the epsilon of the type.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"` when it is negative, NaN or infinite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::kolmogorov_sf;
/// let p = kolmogorov_sf(1.0_f64).unwrap();
/// assert!((p - 0.2700).abs() < 1e-3);
/// ```
///
/// # See also
/// [`kolmogorov_exact_sf`]; reading: [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kolmogorov_sf`.
pub fn kolmogorov_sf<T: Float>(x: T) -> Result<T, Error> {
    check_x(x)?;
    if x == T::ZERO {
        return Ok(T::ONE);
    }
    let x2 = x * x;
    if x >= T::ONE {
        let s = series(|j| (-T::TWO * j * j * x2).exp(), true);
        return Ok(clamp01(T::TWO * s));
    }
    let pi = T::from_f64(PI);
    let first = (-pi * pi / (T::from_f64(8.0) * x2)).exp();
    if first == T::ZERO {
        return Ok(T::ONE);
    }
    let s = series(
        |j| {
            let o = T::TWO * j - T::ONE;
            (-o * o * pi * pi / (T::from_f64(8.0) * x2)).exp()
        },
        false,
    );
    Ok(clamp01(T::ONE - (T::TWO * pi).sqrt() / x * s))
}

/// Upper tail of the Kuiper limit law.
/// Use it to turn a scaled Kuiper statistic into a p-value.
///
/// `Q(x) = 2 sum (4 j^2 x^2 - 1) exp(-2 j^2 x^2)` for `x >= 1`; for `0 < x < 1` the equal form
/// `1 - sqrt(2 pi) pi^2 / x^3 sum j^2 exp(-pi^2 j^2/(2 x^2))`. `Q(0) = 1`.
///
/// Same range, stopping rule and accuracy as [`kolmogorov_sf`].
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"` when it is negative, NaN or infinite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::kuiper_sf;
/// let p = kuiper_sf(1.5_f64).unwrap();
/// assert!(p > 0.0 && p < 1.0);
/// ```
///
/// # See also
/// [`kolmogorov_sf`]; reading: [Kuiper's test](https://en.wikipedia.org/wiki/Kuiper%27s_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kuiper_sf`.
pub fn kuiper_sf<T: Float>(x: T) -> Result<T, Error> {
    check_x(x)?;
    if x == T::ZERO {
        return Ok(T::ONE);
    }
    let x2 = x * x;
    if x >= T::ONE {
        let s = series(
            |j| (T::from_f64(4.0) * j * j * x2 - T::ONE) * (-T::TWO * j * j * x2).exp(),
            false,
        );
        return Ok(clamp01(T::TWO * s));
    }
    let pi = T::from_f64(PI);
    let first = (-pi * pi / (T::TWO * x2)).exp();
    if first == T::ZERO {
        return Ok(T::ONE);
    }
    let s = series(|j| j * j * (-pi * pi * j * j / (T::TWO * x2)).exp(), false);
    Ok(clamp01(
        T::ONE - (T::TWO * pi).sqrt() * pi * pi / (x2 * x) * s,
    ))
}

fn check_x<T: Float>(x: T) -> Result<(), Error> {
    if x.is_finite() && x >= T::ZERO {
        Ok(())
    } else {
        Err(invalid("x", "must be finite and at least 0"))
    }
}

/// Converts a whole number below `2^64` to `T`.
fn from_u128<T: Float>(v: u128) -> Result<T, Error> {
    let error = || invalid("method", "count exceeds the type's limit");
    let high = u32::try_from(v >> 32).map_err(|_| error())?;
    let low = u32::try_from(v & u128::from(u32::MAX)).map_err(|_| error())?;
    Ok(T::from_f64(
        f64::from(high) * (f64::from(u32::MAX) + 1.0) + f64::from(low),
    ))
}

/// Sorts a CDF value slice in place after checking its range; returns `n`.
fn prepare_cdf<T: Float>(u: &mut [T]) -> Result<T, Error> {
    let n = check_data("cdf_values", u, 1)?;
    if !u.iter().all(|&v| v >= T::ZERO && v <= T::ONE) {
        return Err(invalid("cdf_values", "every value must be from 0 to 1"));
    }
    u.sort_unstable_by(Float::total_cmp);
    Ok(n)
}

/// `(D+, D-)` of sorted model values.
fn one_sample_d<T: Float>(u: &[T], n: T) -> (T, T) {
    let mut dp = T::ZERO;
    let mut dm = T::ZERO;
    let mut i = T::ZERO;
    for &v in u {
        dm = dm.max(v - i / n);
        i = i + T::ONE;
        dp = dp.max(i / n - v);
    }
    (dp, dm)
}

/// The scratch length that [`ks_one_sample`] with `Method::Exact` needs for every `D`:
/// `3 (2 n - 1)^2` elements (saturating). A shorter slice is enough when the actual `D` needs
/// less: the exact method needs `3 (2 k - 1)^2` with `k = floor(n D) + 1`.
/// Use it to size the scratch slice of the exact one-sample test.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::ks_one_sample_work_len;
/// assert_eq!(ks_one_sample_work_len(1), 3);
/// ```
///
/// # See also
/// [`ks_one_sample`]; reading: [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#ks_one_sample_work_len`.
#[must_use]
pub fn ks_one_sample_work_len(n: usize) -> usize {
    matrix_len(n)
}

fn matrix_len(k: usize) -> usize {
    let m = k.saturating_mul(2).saturating_sub(1);
    m.saturating_mul(m).saturating_mul(3)
}

/// Kolmogorov-Smirnov test of one sample against a fixed model.
/// Use it to test whether one sample follows a fixed model distribution.
///
/// `cdf_values` holds the model distribution function at each data value (each from 0 to 1,
/// any order); it is sorted in place. `D = max(D+, D-)` with `D+ = max (i/n - u_i)` and
/// `D- = max (u_i - (i-1)/n)`. `Method::Asymptotic`: `p = kolmogorov_sf(sqrt(n) D)`, with no
/// small-sample correction. `Method::Exact`: `p = 1 - P(D_n < D)` from the `n`-th power of a
/// matrix of size `2k - 1` (`k = floor(n D) + 1`), by repeated squaring with power-of-2
/// rescaling; `D >= 1` gives `p = 0`. `scratch` is used by `Exact` only and needs
/// `3 (2k - 1)^2` elements (see [`ks_one_sample_work_len`]).
///
/// The exact p-value has a small absolute error, not a small relative error. A model with
/// parameters fitted to the same data makes these p-values too large.
///
/// The statistic and the p-value have no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"cdf_values"` (empty, not finite, outside 0 to 1) or
/// `"scratch"` (too short).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Method, ecdf_tests::ks_one_sample};
/// let mut u = [0.75_f64];
/// let r = ks_one_sample(&mut u, Method::Exact, &mut [0.0; 3]).unwrap();
/// assert!((r.p_value - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
/// [`ks_two_sample`]; reading: [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#ks_one_sample`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 1.3.5.16; taken from another text; the work itself was not read.
pub fn ks_one_sample<T: Float>(
    cdf_values: &mut [T],
    method: Method,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error> {
    let n = prepare_cdf(cdf_values)?;
    let (dp, dm) = one_sample_d(cdf_values, n);
    let d = dp.max(dm);
    let p_value = match method {
        Method::Asymptotic => kolmogorov_sf(n.sqrt() * d)?,
        Method::Exact => kolmogorov_exact_sf(cdf_values.len(), d, scratch)?,
    };
    Ok(TestResult {
        statistic: d,
        p_value,
    })
}

/// The exact upper tail `P(D_n >= d)` of the one-sample Kolmogorov-Smirnov statistic for `n`
/// values: `1 - P(D_n < d)`, with `P(D_n < d) = (n!/n^n) (H^n)_(k,k)`, `k = floor(n d) + 1`.
/// `d >= 1` gives 0. The absolute error is small; the relative error of a tiny p-value is not.
/// `scratch` needs `3 (2k - 1)^2` elements (at most [`ks_one_sample_work_len`]`(n)`). The result
/// has no unit. A model with parameters fitted to the same data makes this p-value too large.
/// Use it for the exact p-value of a one-sample Kolmogorov-Smirnov statistic.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"n"` (0 or too large for the type), `"d"` (not finite or
/// negative) or `"scratch"` (too short).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::kolmogorov_exact_sf;
/// let p = kolmogorov_exact_sf(1, 0.75_f64, &mut [0.0; 3]).unwrap();
/// assert!((p - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
/// [`ks_one_sample`]; reading: [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kolmogorov_exact_sf`.
pub fn kolmogorov_exact_sf<T: Float>(len: usize, d: T, scratch: &mut [T]) -> Result<T, Error> {
    if len == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    let n = count_of::<T>(len).ok_or_else(|| invalid("n", "is too large for this type"))?;
    if !d.is_finite() || d < T::ZERO {
        return Err(invalid("d", "must be finite and at least 0"));
    }

    if d >= T::ONE {
        return Ok(T::ZERO);
    }
    let nd = n * d;
    let mut k = 1_usize;
    let mut kf = T::ONE;
    while k < len && kf <= nd {
        k += 1;
        kf = kf + T::ONE;
    }
    let size = 2 * k - 1;
    let sq = size * size;
    check_len("scratch", scratch.len(), matrix_len(k))?;
    let h = kf - nd;
    let (base, rest) = scratch.split_at_mut(sq);
    let (acc, tmp) = rest.split_at_mut(sq);
    let tmp = tmp.get_mut(..sq).unwrap_or_default();
    build_h(base, size, h);
    let mut ln_scale = 0.0_f64; // natural log of the power-of-2 scale of the result
    let mut base_exp = 0.0_f64;
    let mut acc_exp = 0.0_f64;
    let mut first = true;
    let mut e = len;
    while e > 0 {
        if e & 1 == 1 {
            if first {
                acc.copy_from_slice(base);
                acc_exp = base_exp;
                first = false;
            } else {
                matmul(acc, base, tmp, size);
                acc_exp += base_exp + normalize(tmp);
                acc.copy_from_slice(tmp);
            }
        }
        e >>= 1;
        if e > 0 {
            matmul(base, base, tmp, size);
            base_exp = 2.0 * base_exp + normalize(tmp);
            base.copy_from_slice(tmp);
        }
    }
    let kk = acc
        .get((k - 1) * size + (k - 1))
        .copied()
        .unwrap_or(T::ZERO)
        .to_f64();
    if kk <= 0.0 {
        return Ok(T::ONE);
    }
    // n!/n^n by logs: ln n! - n ln n.
    let nf = n.to_f64();
    ln_scale += libm::lgamma(nf + 1.0) - nf * libm::log(nf);
    let ln_p = ln_scale + libm::log(kk) + acc_exp * core::f64::consts::LN_2;
    let below = libm::exp(ln_p);
    Ok(clamp01(T::from_f64(1.0 - below)))
}

fn at<T: Float>(m: &[T], i: usize) -> T {
    m.get(i).copied().unwrap_or(T::ZERO)
}

fn build_h<T: Float>(h_mat: &mut [T], size: usize, h: T) {
    // 1/(i-j+1)! for i-j+1 >= 0, else 0 (1-based i, j; here 0-based with the same offsets).
    for i in 0..size {
        for j in 0..size {
            let v = if i + 1 >= j {
                let mut f = 1.0_f64;
                for t in 1..=(i + 1 - j) {
                    f /= count_f64(t);
                }
                f
            } else {
                0.0
            };
            if let Some(slot) = h_mat.get_mut(i * size + j) {
                *slot = T::from_f64(v);
            }
        }
    }
    let hf = h.to_f64();
    // Row i (1-based): subtract h^i / i! from element (i, 1).
    let mut pow = 1.0_f64;
    for i in 1..=size {
        pow = pow * hf / count_f64(i);
        if let Some(slot) = h_mat.get_mut((i - 1) * size) {
            *slot = T::from_f64(slot.to_f64() - pow);
        }
    }
    // Column j: subtract h^(size+1-j)/(size+1-j)! from element (size, j).
    for j in 1..=size {
        let e = size + 1 - j;
        let mut term = 1.0_f64;
        for t in 1..=e {
            term = term * hf / count_f64(t);
        }
        if let Some(slot) = h_mat.get_mut((size - 1) * size + (j - 1)) {
            *slot = T::from_f64(slot.to_f64() - term);
        }
    }
    let g = 2.0 * hf - 1.0;
    if g > 0.0 {
        let mut term = 1.0_f64;
        for t in 1..=size {
            term = term * g / count_f64(t);
        }
        if let Some(slot) = h_mat.get_mut((size - 1) * size) {
            *slot = T::from_f64(slot.to_f64() + term);
        }
    }
}

fn count_f64(t: usize) -> f64 {
    count_of::<f64>(t).unwrap_or(f64::MAX)
}

/// `out = a * b` for `size x size` row-major matrices.
fn matmul<T: Float>(a: &[T], b: &[T], out: &mut [T], size: usize) {
    for i in 0..size {
        for j in 0..size {
            let mut s = Sum::new();
            for t in 0..size {
                s.add(at(a, i * size + t) * at(b, t * size + j));
            }
            if let Some(slot) = out.get_mut(i * size + j) {
                *slot = s.value();
            }
        }
    }
}

/// Scales the matrix by a power of 2 so that its largest element is in `[0.5, 1)`; returns the
/// exponent that was removed.
fn normalize<T: Float>(m: &mut [T]) -> f64 {
    let mut max = 0.0_f64;
    for &v in m.iter() {
        max = max.max(v.to_f64().abs());
    }
    if max == 0.0 {
        return 0.0;
    }
    let (_, e) = libm::frexp(max);
    for v in m.iter_mut() {
        *v = T::from_f64(libm::scalbn(v.to_f64(), -e));
    }
    f64::from(e)
}

/// Two-sample statistics from sorted copies: `(c_max, up_max, down_max)` in exact integers,
/// where the differences are `i n - j m` taken after all equal values are counted.
fn two_sample_walk<T: Float>(xs: &[T], ys: &[T]) -> (u128, u128, u128) {
    let m = xs.len() as u128;
    let n = ys.len() as u128;
    let (mut i, mut j) = (0_usize, 0_usize);
    let (mut up, mut down) = (0_u128, 0_u128);
    while i < xs.len() || j < ys.len() {
        let t = match (xs.get(i), ys.get(j)) {
            (Some(&a), Some(&b)) => a.min(b),
            (Some(&a), None) => a,
            (None, Some(&b)) => b,
            (None, None) => break,
        };
        while xs.get(i).is_some_and(|&v| v == t) {
            i += 1;
        }
        while ys.get(j).is_some_and(|&v| v == t) {
            j += 1;
        }
        let a = (i as u128) * n;
        let b = (j as u128) * m;
        up = up.max(a.saturating_sub(b));
        down = down.max(b.saturating_sub(a));
    }
    (up.max(down), up, down)
}

type Loaded<'a, T> = (&'a mut [T], &'a mut [T], T, T);

/// Copies both samples into `scratch`, sorts each part, and checks the data.
fn load_two<'a, T: Float>(
    x: &[T],
    y: &[T],
    scratch: &'a mut [T],
    extra: usize,
) -> Result<Loaded<'a, T>, Error> {
    let m = check_data("x", x, 1)?;
    let n = check_data("y", y, 1)?;
    let size_error = || invalid("scratch", "required size is not representable");
    let total = x.len().checked_add(y.len()).ok_or_else(size_error)?;
    let need = total.checked_add(extra).ok_or_else(size_error)?;
    check_len("scratch", scratch.len(), need)?;
    let (xs, rest) = scratch.split_at_mut(x.len());
    let (ys, _) = rest.split_at_mut(y.len());
    xs.copy_from_slice(x);
    ys.copy_from_slice(y);
    xs.sort_unstable_by(Float::total_cmp);
    ys.sort_unstable_by(Float::total_cmp);
    Ok((xs, ys, m, n))
}

/// Kolmogorov-Smirnov test of two samples.
/// Use it to test whether two independent samples share one distribution.
///
/// `D = max |F(t) - G(t)|` over `t`, `F` and `G` the fractions of `x` (`m` values) and `y`
/// (`n` values) that are at most `t`; the difference is taken after all pooled values equal to
/// `t` are counted. `D = c/(m n)` with `c = max |i n - j m|` in exact whole numbers.
/// `Method::Asymptotic`: `p = kolmogorov_sf(sqrt(m n/(m+n)) D)`. `Method::Exact`: the count
/// of orders of the pooled sample whose path stays inside, `A(i, j)` with
/// `|i n - j m| < c`, gives `p = 1 - A(m, n)/C(m+n, m)` (the subtraction in whole numbers).
/// The exact method refuses pooled ties and `C(m+n, m) > 2^(T::MANTISSA_DIGITS - 2)`.
///
/// Neither sample is changed. `scratch` needs `m + n` elements (`Exact`: `m + n + n + 1`).
/// The statistic and the p-value have no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"y"`, `"scratch"` (too short) or `"method"` (exact
/// with pooled ties or too many orders).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Method, ecdf_tests::ks_two_sample};
/// let r = ks_two_sample(&[1.0_f64, 2.0], &[3.0, 4.0], Method::Exact, &mut [0.0; 9]).unwrap();
/// assert_eq!(r.statistic, 1.0);
/// assert!((r.p_value - 1.0 / 3.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`ks_one_sample`]; reading: [Kolmogorov–Smirnov test](https://en.wikipedia.org/wiki/Kolmogorov%E2%80%93Smirnov_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#ks_two_sample`.
pub fn ks_two_sample<T: Float>(
    x: &[T],
    y: &[T],
    method: Method,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error> {
    let extra = if method == Method::Exact {
        y.len().saturating_add(1)
    } else {
        0
    };
    let (xs, ys, m, n) = load_two(x, y, scratch, extra)?;
    let (c, _, _) = two_sample_walk(xs, ys);
    let d = from_u128::<T>(c)? / (m * n);
    let p_value = match method {
        Method::Asymptotic => kolmogorov_sf((m * n / (m + n)).sqrt() * d)?,
        Method::Exact => {
            let total = exact_orders::<T>(x.len(), y.len())?;
            let (xs, rest) = scratch.split_at_mut(x.len());
            let (ys, rest) = rest.split_at_mut(y.len());
            if tie_between(xs, ys) {
                return Err(invalid("method", "exact tests require no pooled ties"));
            }
            let row = rest.get_mut(..y.len() + 1).unwrap_or_default();
            let inside = count_inside(x.len(), y.len(), c, row);
            (total - inside) / total
        }
    };
    Ok(TestResult {
        statistic: d,
        p_value,
    })
}

fn tie_between<T: Float>(xs: &[T], ys: &[T]) -> bool {
    let dup = |s: &[T]| s.windows(2).any(|w| matches!(w, [a, b] if a == b));
    dup(xs) || dup(ys) || xs.iter().any(|a| ys.iter().any(|b| a == b))
}

fn count_inside<T: Float>(m: usize, n: usize, c: u128, row: &mut [T]) -> T {
    let (mu, nu) = (m as u128, n as u128);
    for i in 0..=m {
        for j in 0..=n {
            let a = (i as u128) * nu;
            let b = (j as u128) * mu;
            let inside = a.abs_diff(b) < c;
            let up = if i > 0 { at(row, j) } else { T::ZERO };
            let left = if j > 0 { at(row, j - 1) } else { T::ZERO };
            let v = if i == 0 && j == 0 {
                T::ONE
            } else if inside {
                up + left
            } else {
                T::ZERO
            };
            if let Some(slot) = row.get_mut(j) {
                *slot = v;
            }
        }
    }
    at(row, n)
}

fn exact_orders<T: Float>(m: usize, n: usize) -> Result<T, Error> {
    let error = || invalid("method", "exact null counts exceed the type's limit");
    let limit = 1_u128 << (T::MANTISSA_DIGITS - 2);
    let mut count = 1_u128;
    for i in 1..=m {
        let num = u128::try_from(n + i).map_err(|_| error())?;
        let den = u128::try_from(i).map_err(|_| error())?;
        count = count.checked_mul(num).ok_or_else(error)? / den;
        if count > limit {
            return Err(error());
        }
    }
    from_u128(count)
}

/// Kuiper test of one sample against a fixed model.
/// Use it to test one sample against a fixed model when only the shape around a circle matters.
///
/// `V = D+ + D-` of [`ks_one_sample`]; `p = kuiper_sf(sqrt(n) V)`. `cdf_values` (each from 0
/// to 1, any order) is sorted in place. The test is invariant under a shift of the phase of
/// the data on a circle. A model with parameters fitted to the same data makes the p-value too
/// large. The result has no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"cdf_values"` (empty, not finite, outside 0 to 1).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::kuiper_one_sample;
/// let r = kuiper_one_sample(&mut [0.2_f64, 0.5, 0.9]).unwrap();
/// assert!(r.p_value > 0.0 && r.p_value <= 1.0);
/// ```
///
/// # See also
/// [`kuiper_two_sample`]; reading: [Kuiper's test](https://en.wikipedia.org/wiki/Kuiper%27s_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kuiper_one_sample`.
pub fn kuiper_one_sample<T: Float>(cdf_values: &mut [T]) -> Result<TestResult<T>, Error> {
    let n = prepare_cdf(cdf_values)?;
    let (dp, dm) = one_sample_d(cdf_values, n);
    let v = dp + dm;
    Ok(TestResult {
        statistic: v,
        p_value: kuiper_sf(n.sqrt() * v)?,
    })
}

/// Kuiper test of two samples.
/// Use it to test two independent samples for one distribution with the Kuiper statistic.
///
/// `V = max_t (F - G) + max_t (G - F)`, each maximum at least 0, with the tie rule of
/// [`ks_two_sample`]; `p = kuiper_sf(sqrt(m n/(m+n)) V)` (the limit law). Neither sample is
/// changed; `scratch` needs `m + n` elements. The result has no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"y"` or `"scratch"`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::kuiper_two_sample;
/// let r = kuiper_two_sample(&[1.0_f64, 2.0], &[3.0, 4.0], &mut [0.0; 4]).unwrap();
/// assert_eq!(r.statistic, 1.0);
/// ```
///
/// # See also
/// [`kuiper_one_sample`]; reading: [Kuiper's test](https://en.wikipedia.org/wiki/Kuiper%27s_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kuiper_two_sample`.
pub fn kuiper_two_sample<T: Float>(
    x: &[T],
    y: &[T],
    scratch: &mut [T],
) -> Result<TestResult<T>, Error> {
    let (xs, ys, m, n) = load_two(x, y, scratch, 0)?;
    let (_, up, down) = two_sample_walk(xs, ys);
    let v = from_u128::<T>(up + down)? / (m * n);
    Ok(TestResult {
        statistic: v,
        p_value: kuiper_sf((m * n / (m + n)).sqrt() * v)?,
    })
}

/// Complex number helpers for the transform inversion (private).
#[derive(Clone, Copy)]
struct Cx(f64, f64);

fn csqrt(z: Cx) -> Cx {
    let r = libm::hypot(z.0, z.1);
    let a = libm::sqrt(f64::midpoint(r, z.0));
    let b = libm::sqrt(f64::midpoint(r, -z.0));
    Cx(a, if z.1 < 0.0 { -b } else { b })
}

/// `P(X > x)` for `X = sum_(j>=1) Y_j / (j (j + 1))`, the `Y_j` independent chi-square
/// variables with `copies` degrees of freedom each.
/// Use it to turn an Anderson-Darling statistic into a p-value.
///
/// The transform is `M(s) = E exp(s X) = P(s)^(-copies/2)` with
/// `P(s) = prod (1 - 2 s/(j (j+1))) = -cos((pi/2) sqrt(1 + 8 s))/(2 pi s)`. For `x > 0` and
/// `0 < c < 1`: `P(X > x) = (1/pi) integral_0^inf Re[exp(-s x) M(s)/s] dy`, `s = c + i y`,
/// done with the trapezoidal rule (equal steps; the error falls exponentially with
/// `1/step`), ended when the integrand is below the target error; `c` is nearer to 1 for large
/// `x`. For odd `copies` the phase of `P(s)` is followed continuously from 0 at `y = 0`;
/// `ln|cos|` is used so that nothing overflows. `x <= 0` gives 1.
///
/// Valid range and measured accuracy: `copies` from 1 to 1000 and `x` from 0 to 700 (larger
/// `x` gives 0); the absolute error agrees with an independent mpmath integral to 1e-8
/// (copies 1 and 3, `x` from 0.3 to 6), and the tail at `x = 30` agrees between two contour
/// positions to a relative 1e-6 (`tests/ecdf_tests.rs`). Digits are lost for very large `x`. The computation is done in
/// `f64` and converted to `T`. `x` has no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"` (NaN or infinite) or `"copies"` (0 or above 1000).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::anderson_darling_sf;
/// let p = anderson_darling_sf(1.0_f64, 1).unwrap();
/// assert!(p > 0.0 && p < 1.0);
/// ```
///
/// # See also
/// [`anderson_darling_one_sample`]; reading: [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_sf`.
pub fn anderson_darling_sf<T: Float>(x: T, copies: usize) -> Result<T, Error> {
    if !x.is_finite() {
        return Err(invalid("x", "must be finite"));
    }
    if copies == 0 || copies > 1000 {
        return Err(invalid("copies", "must be from 1 to 1000"));
    }
    let xf = x.to_f64();
    if xf <= 0.0 {
        return Ok(T::ONE);
    }
    if xf > 700.0 {
        return Ok(T::ZERO);
    }
    // Start near 1 for a relative accuracy of the far tail. For many copies the integrand grows
    // large and cancels, so `c` is halved until the estimated rounding error is small
    // against the value; the smallest `c` is kept when none is good.
    let mut c = 1.0 - 1.0 / (2.0 + libm::sqrt(xf));
    if copies >= 10 {
        c = c.min(0.3); // exact-ok: numerical tolerance, not a data value
    }
    let mut best = ad_sf_at(xf, copies, c);
    while !(best.1 <= (1e-9 * libm::fabs(best.0)).max(1e-12) // exact-ok: numerical tolerance, not a data value
        && (-1e-9..=1.0 + 1e-9).contains(&best.0)) // exact-ok: numerical tolerance, not a data value
        && c > 2.0 * AD_C_MIN * 5.0
    {
        c *= 0.5;
        best = ad_sf_at(xf, copies, c);
    }
    Ok(clamp01(T::from_f64(best.0)))
}

/// Smallest accepted contour abscissa of [`anderson_darling_sf_at`].
const AD_C_MIN: f64 = 1e-3; // exact-ok: numerical tolerance, not a data value
/// Largest estimated rounding error accepted by [`anderson_darling_sf_at`].
const AD_C_MAX_ERR: f64 = 1e-9; // exact-ok: numerical tolerance, not a data value

/// The integral with a given `c` (used by tests through [`anderson_darling_sf_at`]).
fn ad_sf_at(x: f64, copies: usize, c: f64) -> (f64, f64) {
    let half = count_f64(copies) * 0.5;
    // The aliasing error of the trapezoidal rule is about exp(-2 pi (1 - c) / h).
    let h = (PI * c.min(1.0 - c) / 20.0).min(1.0 / 10.0);
    let ln_2pi = libm::log(2.0 * PI);
    let mut sum = 0.0;
    let mut prev_phase = 0.0_f64;
    let mut env0 = 0.0_f64;
    let mut rough = 0.0_f64;
    for k in 0..4_000_000_u32 {
        let y = f64::from(k) * h;
        let w = csqrt(Cx(1.0 + 8.0 * c, 8.0 * y));
        let (a, b) = (PI * 0.5 * w.0, PI * 0.5 * w.1);
        let (sa, ca) = libm::sincos(a);
        let ln_cos = if b < 1.0 {
            let sh = libm::sinh(b);
            0.5 * libm::log(ca * ca + sh * sh)
        } else {
            let t = libm::exp(-2.0 * b);
            b - core::f64::consts::LN_2 + 0.5 * libm::log1p(2.0 * t * libm::cos(2.0 * a) + t * t)
        };
        let ln_s = 0.5 * libm::log(c * c + y * y);
        let ln_p = ln_cos - ln_2pi - ln_s;
        // arg of -cos(a + i b) is atan2(sin a sinh b, -cos a cosh b)
        let raw = libm::atan2(sa * libm::sinh(b), -ca * libm::cosh(b)) - libm::atan2(y, c);
        let mut phase = raw;
        let two_pi = 2.0 * PI;
        while phase - prev_phase > PI {
            phase -= two_pi;
        }
        while phase - prev_phase < -PI {
            phase += two_pi;
        }
        if k == 0 {
            phase = 0.0;
        }
        prev_phase = phase;
        let ln_env = -c * x - half * ln_p - ln_s;
        let env = libm::exp(ln_env);
        let arg = -y * x - half * phase - libm::atan2(y, c);
        let f = env * libm::cos(arg);
        sum += if k == 0 { 0.5 * f } else { f };
        rough +=
            env * (1.0 + libm::fabs(half * phase) + libm::fabs(y * x) + libm::fabs(half * ln_p));
        if k == 0 {
            env0 = env;
        } else if env < env0 / 1e18 && y > 1.0 {
            break;
        }
    }
    (sum * h / PI, 2.3e-16 * rough * h / PI) // exact-ok: numerical tolerance, not a data value
}

/// The Anderson-Darling tail integral with an explicit contour abscissa `c` (0 < c < 1), for
/// tests that compare two values of `c`.
/// Use it to check that the Anderson-Darling integral does not depend on the contour.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"copies"` or `"c"`. `c` is refused when it is below
/// 0.001, when it is above 0.5 for 10 or more copies, or when the estimated rounding error of the
/// integral is above 1e-9 (many copies make the integrand large, and it cancels). A returned
/// value is always from 0 to 1. The step of the integration depends on the nearer of `c` and
/// `1 - c`, so that the pole at 0 is resolved.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::anderson_darling_sf_at;
/// let a = anderson_darling_sf_at(1.0_f64, 1, 0.4).unwrap();
/// let b = anderson_darling_sf_at(1.0_f64, 1, 0.6).unwrap();
/// assert!((a - b).abs() < 1e-9);
/// ```
///
/// # See also
/// [`anderson_darling_sf`]; reading: [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_sf_at`.
pub fn anderson_darling_sf_at<T: Float>(x: T, copies: usize, c: T) -> Result<T, Error> {
    if !x.is_finite() || x <= T::ZERO || x.to_f64() > 700.0 {
        return Err(invalid("x", "must be above 0 and at most 700"));
    }
    if copies == 0 || copies > 1000 {
        return Err(invalid("copies", "must be from 1 to 1000"));
    }
    if !(c > T::ZERO && c < T::ONE) {
        return Err(invalid("c", "must be above 0 and below 1"));
    }
    if c.to_f64() < AD_C_MIN || (copies >= 10 && c.to_f64() > 0.5) {
        return Err(invalid(
            "c",
            "must be at least 0.001, at most 0.5 for 10 or more copies, and small enough that the rounding error of the integral stays below 1e-9",
        ));
    }
    let (v, err) = ad_sf_at(x.to_f64(), copies, c.to_f64());
    if err.is_nan() || err > AD_C_MAX_ERR {
        return Err(invalid(
            "c",
            "must be at least 0.001, at most 0.5 for 10 or more copies, and small enough that the rounding error of the integral stays below 1e-9",
        ));
    }
    if !(-AD_C_MAX_ERR..=1.0 + AD_C_MAX_ERR).contains(&v) {
        return Err(invalid("c", "the integral is outside 0 to 1 for this c"));
    }
    Ok(T::from_f64(v.clamp(0.0, 1.0)))
}

/// Anderson-Darling test of one sample against a fixed model.
/// Use it to test one sample against a fixed model with weight on the tails.
///
/// With the sorted `u_i` of `cdf_values` (each above 0 and below 1):
/// `A2 = -n - (1/n) sum (2i - 1)(ln u_i + ln(1 - u_(n+1-i)))`; `p = anderson_darling_sf(A2, 1)`,
/// the limit law. The slice is sorted in place. A model with parameters fitted to the same
/// data makes the p-value too large. The result has no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"cdf_values"` (empty, not finite, or a value at 0 or 1).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::anderson_darling_one_sample;
/// let r = anderson_darling_one_sample(&mut [0.1_f64, 0.4, 0.8]).unwrap();
/// assert!(r.p_value > 0.0 && r.p_value <= 1.0);
/// ```
///
/// # See also
/// [`anderson_darling_k_sample`]; reading: [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_one_sample`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 1.3.5.14; taken from another text; the work itself was not read.
pub fn anderson_darling_one_sample<T: Float>(cdf_values: &mut [T]) -> Result<TestResult<T>, Error> {
    let n = check_data("cdf_values", cdf_values, 1)?;
    if !cdf_values.iter().all(|&v| v > T::ZERO && v < T::ONE) {
        return Err(invalid(
            "cdf_values",
            "every value must be above 0 and below 1",
        ));
    }
    cdf_values.sort_unstable_by(Float::total_cmp);
    let len = cdf_values.len();
    let mut s = Sum::new();
    let mut w = T::ONE;
    for (i, &u) in cdf_values.iter().enumerate() {
        let mirror = cdf_values.get(len - 1 - i).copied().unwrap_or(u);
        s.add(w * (u.ln() + (T::ONE - mirror).ln()));
        w = w + T::TWO;
    }
    let a2 = -n - s.value() / n;
    Ok(TestResult {
        statistic: a2,
        p_value: anderson_darling_sf(a2, 1)?,
    })
}

/// Anderson-Darling test of `k >= 2` samples.
/// Use it to test whether k samples share one distribution.
///
/// `data` holds the samples one after the other, `sizes` their lengths (each at least 1,
/// total `N >= 4`). With the distinct pooled values `z_1 < ... < z_L`, `l_j` the count equal
/// to `z_j`, `B_j` the count at most `z_j` and `M_ij` the count of sample `i` at most `z_j`:
/// `A2 = (1/N) sum_i (1/n_i) sum_(j<L) l_j (N M_ij - n_i B_j)^2/(B_j (N - B_j))`.
/// Without ties the mean is `k - 1` and the variance is
/// `(a N^3 + b N^2 + c N + d)/((N-1)(N-2)(N-3))` (see the source for `a` to `d`). The p-value
/// matches the mean and the variance of the limit law (`copies = k - 1`, variance
/// `2 (k-1)(pi^2/3 - 3)`): `p = anderson_darling_sf((k-1) + (A2 - (k-1)) sqrt(w/v), k-1)`.
/// This p-value is an approximation. With ties, the mean, the variance and the p-value are
/// approximations.
///
/// `data` is not changed. `scratch` needs `2 N` elements. The result has no unit.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"data"`, `"sizes"` (fewer than 2, a zero, or a sum that
/// differs from `data.len()`) or `"scratch"`. [`Error::NoValue`]: all pooled values are equal.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::ecdf_tests::anderson_darling_k_sample;
/// let r = anderson_darling_k_sample(&[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], &[3, 3], &mut [0.0; 12]).unwrap();
/// assert_eq!(r.mean, 1.0);
/// ```
///
/// # See also
/// [`anderson_darling_one_sample`]; reading: [Anderson–Darling test](https://en.wikipedia.org/wiki/Anderson%E2%80%93Darling_test).
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_k_sample`.
pub fn anderson_darling_k_sample<T: Float>(
    data: &[T],
    sizes: &[usize],
    scratch: &mut [T],
) -> Result<AdKSampleResult<T>, Error> {
    let nt = check_data("data", data, 4)?;
    let k = sizes.len();
    let kf = count_of::<T>(k).ok_or_else(|| invalid("sizes", "has too many values"))?;
    if k < 2 || sizes.contains(&0) {
        return Err(invalid("sizes", "needs at least 2 samples, each nonempty"));
    }
    let total: usize = sizes
        .iter()
        .try_fold(0_usize, |a, &s| a.checked_add(s))
        .ok_or_else(|| invalid("sizes", "sum overflows"))?;
    if total != data.len() {
        return Err(invalid("sizes", "must add up to the length of data"));
    }
    check_len("scratch", scratch.len(), 2 * total)?;
    let (pooled, per) = scratch.split_at_mut(total);
    let per = per.get_mut(..total).unwrap_or_default();
    pooled.copy_from_slice(data);
    per.copy_from_slice(data);
    pooled.sort_unstable_by(Float::total_cmp);
    let mut start = 0;
    for &s in sizes {
        per.get_mut(start..start + s)
            .unwrap_or_default()
            .sort_unstable_by(Float::total_cmp);
        start += s;
    }
    if pooled.first() == pooled.last() {
        return Err(no_value("all pooled values are equal"));
    }
    let mut acc = Sum::new();
    let mut start = 0;
    for &s in sizes {
        let sample = per.get(start..start + s).unwrap_or_default();
        start += s;
        let ni = count_of::<T>(s).ok_or_else(|| invalid("sizes", "too large"))?;
        let mut inner = Sum::new();
        let (mut b, mut mi) = (0_usize, 0_usize);
        while b < total {
            let z = pooled.get(b).copied().unwrap_or(T::ZERO);
            let mut l = 0_usize;
            while pooled.get(b).is_some_and(|&v| v == z) {
                b += 1;
                l += 1;
            }
            while sample.get(mi).is_some_and(|&v| v <= z) {
                mi += 1;
            }
            if b == total {
                break;
            }
            let bj = count_of::<T>(b).unwrap_or(T::ZERO);
            let lj = count_of::<T>(l).unwrap_or(T::ZERO);
            let mij = count_of::<T>(mi).unwrap_or(T::ZERO);
            let dev = nt * mij - ni * bj;
            inner.add(lj * dev * dev / (bj * (nt - bj)));
        }
        acc.add(inner.value() / ni);
    }
    let a2 = acc.value() / nt;
    let v = ad_null_variance(sizes, total, kf, nt);
    let w = T::TWO * (kf - T::ONE) * (T::from_f64(PI * PI / 3.0 - 3.0));
    let mean = kf - T::ONE;
    let z = mean + (a2 - mean) * (w / v).sqrt();
    Ok(AdKSampleResult {
        statistic: a2,
        mean,
        variance: v,
        p_value: anderson_darling_sf(z, k - 1)?,
    })
}

/// The variance of `A2` without ties.
fn ad_null_variance<T: Float>(sizes: &[usize], total: usize, kf: T, nt: T) -> T {
    let mut h_sum = Sum::new();
    for &s in sizes {
        h_sum.add(T::ONE / count_of::<T>(s).unwrap_or(T::ONE));
    }
    let hh = h_sum.value();
    let mut q = Sum::new();
    for i in 1..total {
        q.add(T::ONE / count_of::<T>(i).unwrap_or(T::ONE));
    }
    let q = q.value();
    // g = sum_(i=1..N-2) S_i/(N-i), S_i = sum_(j=i+1..N-1) 1/j, built downward.
    let mut g = Sum::new();
    let mut run = T::ZERO;
    for i in (1..=total - 2).rev() {
        run = run + T::ONE / count_of::<T>(i + 1).unwrap_or(T::ONE);
        g.add(run / count_of::<T>(total - i).unwrap_or(T::ONE));
    }
    let g = g.value();
    let t = |v: f64| T::from_f64(v);
    let a = (t(4.0) * g - t(6.0)) * (kf - T::ONE) + (t(10.0) - t(6.0) * g) * hh;
    let b = (T::TWO * g - t(4.0)) * kf * kf
        + t(8.0) * q * kf
        + (T::TWO * g - t(14.0) * q - t(4.0)) * hh
        - t(8.0) * q
        + t(4.0) * g
        - t(6.0);
    let c = (t(6.0) * q + T::TWO * g - T::TWO) * kf * kf
        + (t(4.0) * q - t(4.0) * g + t(6.0)) * kf
        + (T::TWO * q - t(6.0)) * hh
        + t(4.0) * q;
    let d = (T::TWO * q + t(6.0)) * kf * kf - t(4.0) * q * kf;
    (a * nt * nt * nt + b * nt * nt + c * nt + d) / ((nt - T::ONE) * (nt - T::TWO) * (nt - t(3.0)))
}

#[rustfmt::skip]
#[path = "generated/ecdf_tests.rs"]
mod forms;
pub use forms::*;

/// Propagates uncertainty in the argument of [`kolmogorov_sf`]; settings remain exact. Use it to carry input measurement error into the result.
///
///
/// Precision: first-order central differences in `f64`, converted once to `T`.
/// The returned value has exactly the bits of the plain call. Inputs are independent.
///
/// # Errors
/// Returns the plain input error, or `Error::NoValue` if no finite slope is resolved.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let r = ricemath_descriptive_stats::ecdf_tests::kolmogorov_sf_u(Measured::new(1.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`kolmogorov_sf`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/ecdf_tests.md#kolmogorov_sf_u`.
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kolmogorov_sf_u`.
pub fn kolmogorov_sf_u<T: Float + num_core::measured::MeasuredFloat>(
    x: num_core::measured::Measured<T>,
) -> Result<num_core::measured::Uncertain<T>, Error> {
    let value = kolmogorov_sf(x.value())?;
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        |&[v]| kolmogorov_sf(v).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )
    .map_err(|_| no_value("no single finite slope at this input"))?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(no_value("standard deviation is not finite"));
    }
    Ok(num_core::measured::Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Propagates uncertainty in the argument of [`kuiper_sf`]; settings remain exact. Use it to carry input measurement error into the result.
///
///
/// Precision: first-order central differences in `f64`, converted once to `T`.
/// The returned value has exactly the bits of the plain call. Inputs are independent.
///
/// # Errors
/// Returns the plain input error, or `Error::NoValue` if no finite slope is resolved.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let r = ricemath_descriptive_stats::ecdf_tests::kuiper_sf_u(Measured::new(1.5_f64, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`kolmogorov_sf`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/ecdf_tests.md#kuiper_sf_u`.
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kuiper_sf_u`.
pub fn kuiper_sf_u<T: Float + num_core::measured::MeasuredFloat>(
    x: num_core::measured::Measured<T>,
) -> Result<num_core::measured::Uncertain<T>, Error> {
    let value = kuiper_sf(x.value())?;
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        |&[v]| kuiper_sf(v).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )
    .map_err(|_| no_value("no single finite slope at this input"))?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(no_value("standard deviation is not finite"));
    }
    Ok(num_core::measured::Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Propagates uncertainty in the argument of [`anderson_darling_sf`]; settings remain exact. Use it to carry input measurement error into the result.
///
///
/// Precision: first-order central differences in `f64`, converted once to `T`.
/// The returned value has exactly the bits of the plain call. Inputs are independent.
///
/// # Errors
/// Returns the plain input error, or `Error::NoValue` if no finite slope is resolved.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let r = ricemath_descriptive_stats::ecdf_tests::anderson_darling_sf_u(Measured::new(1.5_f64, 0.01).unwrap(), 1).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`kolmogorov_sf`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_sf_u`.
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_sf_u`.
pub fn anderson_darling_sf_u<T: Float + num_core::measured::MeasuredFloat>(
    x: num_core::measured::Measured<T>,
    copies: usize,
) -> Result<num_core::measured::Uncertain<T>, Error> {
    let value = anderson_darling_sf(x.value(), copies)?;
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        |&[v]| anderson_darling_sf(v, copies).ok().map(|r| [r]),
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )
    .map_err(|_| no_value("no single finite slope at this input"))?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(no_value("standard deviation is not finite"));
    }
    Ok(num_core::measured::Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Propagates uncertainty in the argument of [`anderson_darling_sf_at`]; settings remain exact. Use it to carry input measurement error into the result.
///
///
/// Precision: first-order central differences in `f64`, converted once to `T`.
/// The returned value has exactly the bits of the plain call. Inputs are independent.
///
/// # Errors
/// Returns the plain input error, or `Error::NoValue` if no finite slope is resolved.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let r = ricemath_descriptive_stats::ecdf_tests::anderson_darling_sf_at_u(Measured::new(1.5_f64, 0.01).unwrap(), 1, 0.4).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`kolmogorov_sf`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_sf_at_u`.
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#anderson_darling_sf_at_u`.
pub fn anderson_darling_sf_at_u<T: Float + num_core::measured::MeasuredFloat>(
    x: num_core::measured::Measured<T>,
    copies: usize,
    c: T,
) -> Result<num_core::measured::Uncertain<T>, Error> {
    let value = anderson_darling_sf_at(x.value(), copies, c)?;
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        |&[v]| {
            anderson_darling_sf_at(v, copies, c.to_f64())
                .ok()
                .map(|r| [r])
        },
        &["x"],
        &[x.value().to_f64()],
        &[x.std_dev().to_f64()],
    )
    .map_err(|_| no_value("no single finite slope at this input"))?;
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(no_value("standard deviation is not finite"));
    }
    Ok(num_core::measured::Uncertain {
        value,
        std_dev,
        warning,
    })
}

/// Propagates uncertainty in the finite-sample Kolmogorov tail limit. Use it to carry input measurement error into the result.
/// `n` is exact; `scratch` has the same requirement as [`kolmogorov_exact_sf`].
///
/// Precision: first-order central differences in `f64`; the value is the plain result bit for bit.
///
/// # Errors
/// Plain input errors or no single finite slope at the input.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let r = ricemath_descriptive_stats::ecdf_tests::kolmogorov_exact_sf_u(
///     1, Measured::new(0.75, 0.01).unwrap(), &mut [0.0; 3]).unwrap();
/// assert!((r.std_dev - 0.02).abs() < 1e-8);
/// ```
///
/// # See also
/// [`kolmogorov_sf`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/ecdf_tests.md#kolmogorov_exact_sf_u`.
///
/// # References
///
/// Method: `docs/methods/ecdf_tests.md#kolmogorov_exact_sf_u`.
pub fn kolmogorov_exact_sf_u(
    n: usize,
    d: num_core::measured::Measured<f64>,
    scratch: &mut [f64],
) -> Result<num_core::measured::Uncertain<f64>, Error> {
    let value = kolmogorov_exact_sf(n, d.value(), scratch)?;
    let work = core::cell::RefCell::new(scratch);
    let ([std_dev], warning) = crate::numeric_slope::std_devs(
        |&[v]| {
            kolmogorov_exact_sf(n, v, &mut work.borrow_mut())
                .ok()
                .map(|r| [r])
        },
        &["d"],
        &[d.value()],
        &[d.std_dev()],
    )
    .map_err(|_| no_value("no single finite slope at this input"))?;
    Ok(num_core::measured::Uncertain {
        value,
        std_dev,
        warning,
    })
}
