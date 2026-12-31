//! Tests that groups have equal variances: the F test of two variances, the Levene test with
//! three centres (mean, median, trimmed mean), the Brown-Forsythe test (Levene with the
//! median) and Bartlett's test.
//!
//! Sources:
//! the NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.10 (Levene) and
//! section 1.3.5.7 (Bartlett). The F test of two variances is a definition (the ratio of the
//! two sample variances against the F distribution), not read from a source. The links of the
//! F, chi-square tails to the regularised incomplete beta and gamma functions are standard
//! identities that were not read for this text; the oracle confirms them against values
//! of the handbook.
//!
//! The functions do not allocate. `levene` takes a work slice of the total number of values.
//! There is no `_u` form: a test statistic of this kind has no useful first-order rule for a
//! data uncertainty. The functions are generic over [`Float`], so the `f32` forms exist.

use crate::error::{Error, check_data, invalid, no_value, value};
use crate::float::Float;
use crate::location::trimmed_mean;
use crate::moments::{mean, variance};
use crate::order::median;
use crate::regression::inc_beta;
use crate::support::{Sum, count_of};
use crate::types::Bias;

/// The centre `c_i` of a group in the Levene test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Centre<T> {
    /// The group mean (Levene's original test).
    Mean,
    /// The group median (the Brown-Forsythe test).
    Median,
    /// The group trimmed mean with this cut fraction at each end, from 0 up to below 1/2.
    Trimmed(T),
}

/// The result of [`f_test_variances`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FTestResult<T> {
    /// `F = s1^2 / s2^2`.
    pub statistic: T,
    /// Degrees of freedom of the numerator, `n1 - 1`.
    pub df1: T,
    /// Degrees of freedom of the denominator, `n2 - 1`.
    pub df2: T,
    /// `P(F_dist <= F)`, the lower tail.
    pub p_less: T,
    /// `P(F_dist >= F)`, the upper tail.
    pub p_greater: T,
    /// `min(1, 2 min(p_less, p_greater))`.
    pub p_two_sided: T,
}

/// The result of [`levene`] and [`brown_forsythe`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeveneResult<T> {
    /// The statistic `W`.
    pub statistic: T,
    /// `k - 1`.
    pub df1: T,
    /// `N - k`.
    pub df2: T,
    /// The upper tail of F with `(df1, df2)`.
    pub p: T,
}

/// The result of [`bartlett`] and [`bartlett_from_summary`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BartlettResult<T> {
    /// The statistic `T`.
    pub statistic: T,
    /// `k - 1`.
    pub df: T,
    /// The upper tail of chi-square with `df` degrees of freedom.
    pub p: T,
}

fn num<T: Float>(n: usize) -> Result<T, Error> {
    count_of(n).ok_or_else(|| invalid("groups", "has too many values for this type"))
}

/// Upper tail of F with `(d1, d2)` degrees of freedom, and the lower tail.
fn f_tails<T: Float>(f: T, d1: T, d2: T) -> (T, T) {
    if f <= T::ZERO {
        return (T::ZERO, T::ONE);
    }
    let s = d2 + d1 * f;
    let (x, xc) = (d2 / s, d1 * f / s);
    let upper = inc_beta(d2 * T::HALF, d1 * T::HALF, x, xc);
    let lower = inc_beta(d1 * T::HALF, d2 * T::HALF, xc, x);
    (lower, upper)
}

/// Upper tail of chi-square with `df` degrees of freedom: `Q(df/2, x/2)`.
fn chi_square_sf<T: Float>(x: T, df: T) -> T {
    if x <= T::ZERO {
        return T::ONE;
    }
    let (a, x) = (df * T::HALF, x * T::HALF);
    let front = (a * x.ln() - x - a.ln_gamma()).exp();
    if x < a + T::ONE {
        // Series of the lower function; the upper tail is its complement.
        let mut term = T::ONE / a;
        let mut sum = term;
        let mut n = T::ZERO;
        for _ in 0..100_000 {
            n = n + T::ONE;
            term = term * x / (a + n);
            sum = sum + term;
            if term <= T::EPSILON * sum {
                break;
            }
        }
        (T::ONE - front * sum).max(T::ZERO)
    } else {
        // Continued fraction, evaluated backwards with the number of terms doubled.
        let eval = |terms: usize| {
            let mut k = count_of::<T>(terms).unwrap_or(T::NAN);
            let mut t = x + k + k + T::ONE - a;
            while k > T::ZERO {
                let j = k;
                k = k - T::ONE;
                t = x + k + k + T::ONE - a - j * (j - a) / t;
            }
            front / t
        };
        let mut terms = 16;
        let mut prev = eval(terms);
        while terms < 16384 {
            terms *= 2;
            let cur = eval(terms);
            let settled = (cur - prev).abs() <= T::from_f64(4.0) * T::EPSILON * cur.abs();
            prev = cur;
            if settled {
                break;
            }
        }
        prev
    }
}

/// Tests whether two samples have equal variances with the F test. Use it to compare the spread of two groups of normal data.
///
/// Units: the data may be in any unit; the statistic and the p-values have no unit.
/// `F = s1^2 / s2^2` with `s^2` the sample variance (divisor `n - 1`), degrees of freedom
/// `(n1 - 1, n2 - 1)`. `p_less` is the lower tail, `p_greater` the upper tail and
/// `p_two_sided = min(1, 2 min(p_less, p_greater))`. This is a definition of the F test of
/// two variances, not read from a source. The test is sensitive to data that are not normal:
/// use [`levene`] for such data.
///
/// # Errors
/// [`Error::InvalidInput`] for fewer than 2 values in a sample or a value that is not finite;
/// [`Error::NoValue`] when the variance of `y` is 0 or the ratio is not finite.
///
/// # Example
/// ```
/// let r = ricemath_descriptive_stats::variance_tests::f_test_variances(
///     &[1.0_f64, 2.0, 4.0, 8.0], &[1.0, 2.0, 3.0, 4.0]).unwrap();
/// assert!(r.statistic > 1.0 && r.p_two_sided <= 1.0);
/// ```
///
/// # See also
/// [`levene()`]; reading: [F-test of equality of variances](https://en.wikipedia.org/wiki/F-test_of_equality_of_variances).
///
/// # References
///
/// Method: `docs/methods/variance_tests.md#f_test_variances`.
pub fn f_test_variances<T: Float>(x: &[T], y: &[T]) -> Result<FTestResult<T>, Error> {
    check_data("x", x, 2)?;
    check_data("y", y, 2)?;
    let (v1, v2) = (variance(x, Bias::Corrected)?, variance(y, Bias::Corrected)?);
    if v2 <= T::ZERO {
        return Err(no_value("the variance of y is zero"));
    }
    let statistic = value(v1 / v2)?;
    let df1 = num::<T>(x.len())? - T::ONE;
    let df2 = num::<T>(y.len())? - T::ONE;
    let (p_less, p_greater) = f_tails(statistic, df1, df2);
    let p_two_sided = (T::TWO * p_less.min(p_greater)).min(T::ONE);
    Ok(FTestResult {
        statistic,
        df1,
        df2,
        p_less,
        p_greater,
        p_two_sided,
    })
}

/// Tests whether `k` groups have equal variances with the Levene test. Use it before a pooled t test or an ANOVA.
///
/// `Z_ij = |Y_ij - c_i|` where `c_i` is the mean, the median or the trimmed mean of group `i`
/// ([`Centre`]). `W = (N - k)/(k - 1) * sum_i N_i (Zbar_i - Zbar)^2 / sum_ij (Z_ij - Zbar_i)^2`;
/// `p` is the upper tail of F with `(k - 1, N - k)` degrees of freedom (NIST/SEMATECH
/// e-Handbook, section 1.3.5.10). `work` holds the `Z` values and needs at least `N` elements
/// (the total number of values). The data are in any unit; the result has no unit.
///
/// # Errors
/// [`Error::InvalidInput`] for fewer than 2 groups, a group with fewer than 2 values, a value
/// that is not finite, a short `work` or a bad trim fraction; [`Error::NoValue`] when all `Z`
/// of every group are equal.
///
/// # Example
/// ```
/// use ricemath_descriptive_stats::variance_tests::{Centre, levene};
/// let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
/// let mut work = [0.0; 8];
/// let r = levene(&[&a, &b], Centre::Median, &mut work).unwrap();
/// assert_eq!(r.df1, 1.0);
/// assert!(r.p > 0.0 && r.p < 1.0);
/// ```
///
/// # See also
/// [`brown_forsythe()`], [`bartlett()`]; reading: [Levene's test](https://en.wikipedia.org/wiki/Levene%27s_test).
///
/// # References
///
/// Method: `docs/methods/variance_tests.md#levene`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 1.3.5.10; taken from another text; the work itself was not read.
pub fn levene<T: Float>(
    groups: &[&[T]],
    centre: Centre<T>,
    work: &mut [T],
) -> Result<LeveneResult<T>, Error> {
    if groups.len() < 2 {
        return Err(invalid("groups", "needs at least 2 groups"));
    }
    let mut total = 0_usize;
    for g in groups {
        check_data("groups", g, 2)?;
        total += g.len();
    }
    if work.len() < total {
        return Err(invalid("work", "is too short"));
    }
    let mut rest = work
        .get_mut(..total)
        .ok_or_else(|| invalid("work", "is too short"))?;
    for g in groups {
        let (slot, tail) = rest.split_at_mut(g.len());
        rest = tail;
        slot.copy_from_slice(g);
        let c = match centre {
            Centre::Mean => mean(slot)?,
            Centre::Median => median(slot)?,
            Centre::Trimmed(p) => trimmed_mean(slot, p)?,
        };
        for z in slot.iter_mut() {
            *z = (*z - c).abs();
        }
    }
    let zs: &[T] = work.get(..total).unwrap_or_default();
    let (n, k) = (num::<T>(total)?, num::<T>(groups.len())?);
    let mut grand = Sum::new();
    for &z in zs {
        grand.add(z);
    }
    let zbar = grand.value() / n;
    let (mut between, mut within) = (Sum::new(), Sum::new());
    let mut rest = zs;
    for g in groups {
        let (slot, tail) = rest.split_at(g.len());
        rest = tail;
        let mut s = Sum::new();
        for &z in slot {
            s.add(z);
        }
        let ni = num::<T>(g.len())?;
        let zi = s.value() / ni;
        between.add(ni * (zi - zbar) * (zi - zbar));
        for &z in slot {
            within.add((z - zi) * (z - zi));
        }
    }
    let within = within.value();
    if within <= T::ZERO {
        return Err(no_value("all Z values of each group are equal"));
    }
    let df1 = k - T::ONE;
    let df2 = n - k;
    let statistic = value(df2 / df1 * between.value() / within)?;
    let (_, p) = f_tails(statistic, df1, df2);
    Ok(LeveneResult {
        statistic,
        df1,
        df2,
        p,
    })
}

/// The Brown-Forsythe test: [`levene`] with the median as the centre. Use it for data with heavy tails or skew.
///
/// `work` needs at least `N` elements. Units are those of [`levene`].
///
/// # Errors
/// The errors of [`levene`].
///
/// # Example
/// ```
/// use ricemath_descriptive_stats::variance_tests::brown_forsythe;
/// let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
/// let r = brown_forsythe(&[&a, &b], &mut [0.0; 8]).unwrap();
/// assert!(r.statistic > 0.0);
/// ```
///
/// # See also
/// [`levene()`]; reading: [Brown-Forsythe test](https://en.wikipedia.org/wiki/Brown%E2%80%93Forsythe_test).
pub fn brown_forsythe<T: Float>(groups: &[&[T]], work: &mut [T]) -> Result<LeveneResult<T>, Error> {
    levene(groups, Centre::Median, work)
}

fn bartlett_core<T: Float>(
    k: usize,
    get: impl Fn(usize) -> Result<(usize, T), Error>,
) -> Result<BartlettResult<T>, Error> {
    if k < 2 {
        return Err(invalid("groups", "needs at least 2 groups"));
    }
    let (mut total, mut pooled, mut logs, mut recips) =
        (0_usize, Sum::new(), Sum::new(), Sum::new());
    for i in 0..k {
        let (ni, vi) = get(i)?;
        let dfi = num::<T>(ni)? - T::ONE;
        total += ni;
        pooled.add(dfi * vi);
        logs.add(dfi * vi.ln());
        recips.add(T::ONE / dfi);
    }
    let kf = num::<T>(k)?;
    let dfw = num::<T>(total)? - kf;
    let numerator = dfw * (pooled.value() / dfw).ln() - logs.value();
    let correction = T::ONE + (recips.value() - T::ONE / dfw) / (T::from_f64(3.0) * (kf - T::ONE));
    let statistic = value(numerator / correction)?.max(T::ZERO);
    let df = kf - T::ONE;
    Ok(BartlettResult {
        statistic,
        df,
        p: chi_square_sf(statistic, df),
    })
}

/// Bartlett's test of equal variances for `k` groups of data. Use it when the data are close to normal.
///
/// `sp^2 = sum (N_i - 1) s_i^2 / (N - k)`; `T = [(N - k) ln sp^2 - sum (N_i - 1) ln s_i^2] /
/// [1 + (sum 1/(N_i - 1) - 1/(N - k)) / (3 (k - 1))]`; `p` is the upper tail of chi-square with
/// `k - 1` degrees of freedom (NIST/SEMATECH e-Handbook, section 1.3.5.7). The test is sensitive
/// to data that are not normal. The data are in any unit; the result has no unit.
///
/// # Errors
/// [`Error::InvalidInput`] for fewer than 2 groups, a group with fewer than 2 values or a value
/// that is not finite; [`Error::NoValue`] when a group has zero variance (`ln 0`).
///
/// # Example
/// ```
/// let (a, b) = ([1.0_f64, 2.0, 3.0, 4.0], [1.0, 5.0, 9.0, 13.0]);
/// let r = ricemath_descriptive_stats::variance_tests::bartlett(&[&a, &b]).unwrap();
/// assert_eq!(r.df, 1.0);
/// ```
///
/// # See also
/// [`bartlett_from_summary()`], [`levene()`]; reading: [Bartlett's test](https://en.wikipedia.org/wiki/Bartlett%27s_test).
///
/// # References
///
/// Method: `docs/methods/variance_tests.md#bartlett`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 1.3.5.7; taken from another text; the work itself was not read.
pub fn bartlett<T: Float>(groups: &[&[T]]) -> Result<BartlettResult<T>, Error> {
    for g in groups {
        check_data("groups", g, 2)?;
    }
    bartlett_core(groups.len(), |i| {
        let g = groups.get(i).copied().unwrap_or(&[]);
        let v = variance(g, Bias::Corrected)?;
        if v <= T::ZERO {
            return Err(no_value("a group has zero variance"));
        }
        Ok((g.len(), v))
    })
}

/// Bartlett's test from group sizes and sample variances (divisor `N_i - 1`). Use it when only summaries are known.
///
/// The variances are in the square of the data unit. Equations and result as in [`bartlett`].
///
/// # Errors
/// [`Error::InvalidInput`] for fewer than 2 groups, different lengths of `n` and `variance`, a
/// size below 2, or a variance that is not finite and above 0.
///
/// # Example
/// ```
/// let r = ricemath_descriptive_stats::variance_tests::bartlett_from_summary(
///     &[5, 5], &[1.0_f64, 1.0]).unwrap();
/// assert_eq!(r.statistic, 0.0);
/// assert_eq!(r.p, 1.0);
/// ```
///
/// # See also
/// [`bartlett()`]; reading: [Bartlett's test](https://en.wikipedia.org/wiki/Bartlett%27s_test).
pub fn bartlett_from_summary<T: Float>(
    n: &[usize],
    variance: &[T],
) -> Result<BartlettResult<T>, Error> {
    if n.len() != variance.len() {
        return Err(invalid("variance", "must have the length of n"));
    }
    bartlett_core(n.len(), |i| {
        let (ni, vi) = (
            n.get(i).copied().unwrap_or(0),
            variance.get(i).copied().unwrap_or(T::NAN),
        );
        if ni < 2 {
            return Err(invalid("n", "every size must be at least 2"));
        }
        if !(vi.is_finite() && vi > T::ZERO) {
            return Err(invalid("variance", "must be finite and above 0"));
        }
        Ok((ni, vi))
    })
}

#[rustfmt::skip]
#[path = "generated/variance_tests.rs"]
mod forms;
pub use forms::*;
