//! Student t tests for one sample, two samples and pairs, with effect sizes.
//!
//! Functions: `t_test_one_sample`, `t_test_two_sample`,
//! `t_test_paired`, `t_test_one_sample_from_summary`, `t_test_two_sample_from_summary`,
//! `cohen_d`, `hedges_g`. Equations are in `spec/t_tests.yaml` and `docs/expansion/t-tests-rs.md`.
//!
//! The result holds the standard error and the confidence interval, so these functions have
//! no `_u` form. The functions are generic over `f32` and `f64`; nothing is allocated.

use crate::error::{Error, check_data, invalid, no_value, value};
use crate::float::Float;
use crate::regression::{student_quantile, student_two_sided_p};
use crate::support::{Sum, count_of};

/// Which variance model a two-sample test uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Variances {
    /// Equal variances: pooled standard deviation, `df = n1 + n2 - 2`.
    Pooled,
    /// Unequal variances: Welch statistic with the Welch degrees of freedom.
    Welch,
}

/// The result of a t test. `estimate` is the mean, or the difference of means (in the unit of
/// the data); `ci_low` and `ci_high` are its confidence limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TTestResult<T> {
    /// The t statistic.
    pub statistic: T,
    /// The degrees of freedom (not a whole number for the Welch test).
    pub df: T,
    /// Two-sided p-value `2 min(p_less, p_greater)`.
    pub p_two_sided: T,
    /// `P(T <= t)`.
    pub p_less: T,
    /// `P(T >= t)`, computed as `F_t(-t)`.
    pub p_greater: T,
    /// The mean, or the difference of means.
    pub estimate: T,
    /// The standard error of the estimate.
    pub standard_error: T,
    /// Lower confidence limit.
    pub ci_low: T,
    /// Upper confidence limit.
    pub ci_high: T,
}

pub(crate) fn check_confidence<T: Float>(c: T) -> Result<(), Error> {
    if c.is_finite() && c > T::ZERO && c < T::ONE {
        Ok(())
    } else {
        Err(invalid("confidence", "must be finite, above 0 and below 1"))
    }
}

pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

pub(crate) fn check_count<T: Float>(name: &'static str, n: usize) -> Result<T, Error> {
    if n < 2 {
        return Err(invalid(name, "has too few values (at least 2)"));
    }
    count_of(n).ok_or_else(|| invalid(name, "has too many values for this type"))
}

pub(crate) fn check_sd<T: Float>(name: &'static str, sd: T) -> Result<(), Error> {
    if sd.is_finite() && sd >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and not negative"))
    }
}

/// Mean and sample variance (divisor `n - 1`) of the values of `it`, two passes, compensated.
fn mean_var<T: Float, I: Iterator<Item = T> + Clone>(it: I, n: T) -> (T, T) {
    let mut s = Sum::new();
    for v in it.clone() {
        s.add(v);
    }
    let m = s.value() / n;
    let mut q = Sum::new();
    let mut c = Sum::new();
    for v in it {
        let d = v - m;
        q.add(d * d);
        c.add(d);
    }
    let corr = c.value();
    (m, (q.value() - corr * corr / n) / (n - T::ONE))
}

/// Builds the result from the statistic, degrees of freedom, estimate and standard error.
fn finish<T: Float>(
    est: T,
    se: T,
    df: T,
    confidence: T,
    null_value: T,
) -> Result<TTestResult<T>, Error> {
    let t = (est - null_value) / se;
    if !t.is_finite() || !df.is_finite() || !se.is_finite() {
        return Err(no_value("the statistic is not finite"));
    }
    let half = T::HALF * student_two_sided_p(t, df);
    let (p_less, p_greater) = if t < T::ZERO {
        (half, T::ONE - half)
    } else {
        (T::ONE - half, half)
    };
    // The tail at -|t| is `half`; the other side is its complement (no other way exists).
    let p_two = T::TWO
        * if p_less < p_greater {
            p_less
        } else {
            p_greater
        };
    let q = student_quantile(df, confidence);
    Ok(TTestResult {
        statistic: t,
        df,
        p_two_sided: p_two,
        p_less,
        p_greater,
        estimate: est,
        standard_error: se,
        ci_low: est - q * se,
        ci_high: est + q * se,
    })
}

fn one_sample_core<T: Float>(
    mean: T,
    var: T,
    n: T,
    mu0: T,
    confidence: T,
) -> Result<TTestResult<T>, Error> {
    if var <= T::ZERO {
        return Err(no_value("the standard deviation is zero"));
    }
    let se = (var / n).sqrt();
    finish(mean, se, n - T::ONE, confidence, mu0)
}

/// One-sample t test of the mean of `x` against `mu0`. Use it to compare the mean of one group with a stated value.
///
/// `t = (mean - mu0) / (s / sqrt(n))`, `df = n - 1`, `s` with divisor `n - 1`. The interval is
/// the mean plus and minus the Student quantile at `(1 + confidence) / 2` times `s / sqrt(n)`.
/// Units: the unit of `x`.
///
/// # Errors
///
/// `InvalidInput` for `x` (fewer than 2 values, not finite),
/// `mu0` (not finite) and `confidence` (outside `(0, 1)`); `NoValue` when `x` is constant.
///
/// # See also
///
/// [`t_test_paired`], [`t_test_one_sample_from_summary`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::t_test_one_sample;
/// let r = t_test_one_sample(&[1.0_f64, 2.0, 3.0, 4.0], 2.0, 0.95)?;
/// assert!((r.df - 3.0).abs() < 1e-12);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#t_test_one_sample`.
pub fn t_test_one_sample<T: Float>(
    x: &[T],
    mu0: T,
    confidence: T,
) -> Result<TTestResult<T>, Error> {
    let n = check_data("x", x, 2)?;
    check_finite("mu0", mu0)?;
    check_confidence(confidence)?;
    let (m, v) = mean_var(x.iter().copied(), n);
    one_sample_core(m, v, n, mu0, confidence)
}

/// Paired t test: the one-sample test of the differences `x_i - y_i` against 0. Use it for before-and-after values of the same items.
///
/// Units: the unit of the data.
///
/// # Errors
///
/// as [`t_test_one_sample`]; `InvalidInput` for `y` when
/// its length differs from that of `x`.
///
/// # See also
///
/// [`t_test_one_sample`], [`t_test_two_sample`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::t_test_paired;
/// let r = t_test_paired(&[2.0_f64, 3.0, 5.0, 4.0], &[1.0, 3.0, 3.0, 2.0], 0.95)?;
/// assert!(r.estimate > 0.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#t_test_paired`.
pub fn t_test_paired<T: Float>(x: &[T], y: &[T], confidence: T) -> Result<TTestResult<T>, Error> {
    let n = check_data("x", x, 2)?;
    check_data("y", y, 2)?;
    if x.len() != y.len() {
        return Err(invalid("y", "must have the length of x"));
    }
    check_confidence(confidence)?;
    let d = x.iter().zip(y.iter()).map(|(&a, &b)| a - b);
    let (m, v) = mean_var(d, n);
    one_sample_core(m, v, n, T::ZERO, confidence)
}

/// One-sample t test from the mean, the standard deviation (divisor `n - 1`) and the count. Use it when a paper gives only the mean, the standard deviation and the count.
///
/// # Errors
///
/// `InvalidInput` for `mean`, `sd` (not finite or negative), `n` (below 2), `mu0` and
/// `confidence`; `NoValue` when `sd` is 0.
///
/// # See also
///
/// [`t_test_one_sample`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::t_test_one_sample_from_summary;
/// let r = t_test_one_sample_from_summary(5.0_f64, 2.0, 16, 4.0, 0.95)?;
/// assert!((r.statistic - 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#t_test_one_sample_from_summary`.
pub fn t_test_one_sample_from_summary<T: Float>(
    mean: T,
    sd: T,
    n: usize,
    mu0: T,
    confidence: T,
) -> Result<TTestResult<T>, Error> {
    check_finite("mean", mean)?;
    check_sd("sd", sd)?;
    let nf = check_count("n", n)?;
    check_finite("mu0", mu0)?;
    check_confidence(confidence)?;
    one_sample_core(mean, sd * sd, nf, mu0, confidence)
}

fn two_core<T: Float>(
    (m1, v1, n1): (T, T, T),
    (m2, v2, n2): (T, T, T),
    variances: Variances,
    confidence: T,
) -> Result<TTestResult<T>, Error> {
    if v1 <= T::ZERO && v2 <= T::ZERO {
        return Err(no_value("the standard deviation of every group is zero"));
    }
    let (se, df) = match variances {
        Variances::Welch => {
            let a = v1 / n1;
            let b = v2 / n2;
            let s = a + b;
            (
                s.sqrt(),
                s * s / (a * a / (n1 - T::ONE) + b * b / (n2 - T::ONE)),
            )
        }
        Variances::Pooled => {
            let df = n1 + n2 - T::TWO;
            let sp2 = ((n1 - T::ONE) * v1 + (n2 - T::ONE) * v2) / df;
            ((sp2 * (T::ONE / n1 + T::ONE / n2)).sqrt(), df)
        }
    };
    finish(m1 - m2, se, df, confidence, T::ZERO)
}

/// Two-sample t test of the difference of the means of `x` and `y`. Use it to compare the means of two independent groups.
///
/// `variances` chooses the pooled form (`df = n1 + n2 - 2`) or the Welch form (`df` is a float
/// that is not a whole number in general). The estimate is `mean(x) - mean(y)`.
/// # Errors
///
/// `InvalidInput` for `x` or `y` (fewer than 2 values, not finite) and `confidence`;
/// `NoValue` when both samples are constant.
///
/// # See also
///
/// [`t_test_two_sample_from_summary`], [`cohen_d`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::{t_test_two_sample, Variances};
/// let r = t_test_two_sample(&[1.0_f64, 2.0, 3.0], &[4.0, 6.0, 8.0], Variances::Welch, 0.95)?;
/// assert!(r.statistic < 0.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#t_test_two_sample`.
pub fn t_test_two_sample<T: Float>(
    x: &[T],
    y: &[T],
    variances: Variances,
    confidence: T,
) -> Result<TTestResult<T>, Error> {
    let n1 = check_data("x", x, 2)?;
    let n2 = check_data("y", y, 2)?;
    check_confidence(confidence)?;
    let (m1, v1) = mean_var(x.iter().copied(), n1);
    let (m2, v2) = mean_var(y.iter().copied(), n2);
    two_core((m1, v1, n1), (m2, v2, n2), variances, confidence)
}

/// Two-sample t test from the mean, standard deviation (divisor `n - 1`) and count of each group. Use it when a paper gives only the summary numbers of each group.
///
/// # Errors
///
/// `InvalidInput` for a mean, a standard deviation (not finite or negative), a count
/// below 2, and `confidence`; `NoValue` when both standard deviations are 0.
///
/// # See also
///
/// [`t_test_two_sample`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::{t_test_two_sample_from_summary, Variances};
/// let r = t_test_two_sample_from_summary(
///     20.14458_f64, 6.41470, 249, 30.48101, 6.10771, 79, Variances::Pooled, 0.95)?;
/// assert!((r.statistic + 12.620585).abs() < 1e-5);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#t_test_two_sample_from_summary`.
pub fn t_test_two_sample_from_summary<T: Float>(
    mean1: T,
    sd1: T,
    n1: usize,
    mean2: T,
    sd2: T,
    n2: usize,
    variances: Variances,
    confidence: T,
) -> Result<TTestResult<T>, Error> {
    check_finite("mean1", mean1)?;
    check_sd("sd1", sd1)?;
    let a = check_count("n1", n1)?;
    check_finite("mean2", mean2)?;
    check_sd("sd2", sd2)?;
    let b = check_count("n2", n2)?;
    check_confidence(confidence)?;
    two_core(
        (mean1, sd1 * sd1, a),
        (mean2, sd2 * sd2, b),
        variances,
        confidence,
    )
}

/// The pooled standard deviation and the difference of means of two samples.
fn pooled_parts<T: Float>(x: &[T], y: &[T]) -> Result<(T, T, T, T), Error> {
    let n1 = check_data("x", x, 2)?;
    let n2 = check_data("y", y, 2)?;
    let (m1, v1) = mean_var(x.iter().copied(), n1);
    let (m2, v2) = mean_var(y.iter().copied(), n2);
    let sp2 = ((n1 - T::ONE) * v1 + (n2 - T::ONE) * v2) / (n1 + n2 - T::TWO);
    if sp2 <= T::ZERO {
        return Err(no_value("the pooled standard deviation is zero"));
    }
    Ok((value(m1 - m2)?, value(sp2.sqrt())?, n1, n2))
}

/// Cohen's d: `(mean(x) - mean(y)) / sp` with the pooled standard deviation `sp`. Use it to report how large a difference of two groups is.
///
/// A definition in common use, not read from a source. Dimensionless.
///
/// # Errors
///
/// `InvalidInput`
/// for `x` or `y` (fewer than 2 values, not finite); `NoValue` when both samples are constant.
///
/// # See also
///
/// [`hedges_g`], [`t_test_two_sample`]; reading: [Effect size](https://en.wikipedia.org/wiki/Effect_size).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::cohen_d;
/// let d = cohen_d(&[1.0_f64, 2.0, 3.0], &[2.0, 3.0, 4.0])?;
/// assert!((d + 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#cohen_d`.
pub fn cohen_d<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    let (diff, sp, _, _) = pooled_parts(x, y)?;
    value(diff / sp)
}

/// Hedges' g: `cohen_d * (1 - 3 / (4 (n1 + n2) - 9))`. Use it instead of `cohen_d` for small groups.
///
/// A definition in common use, not read from a source. Dimensionless.
///
/// # Errors
///
/// As [`cohen_d`].
///
/// # See also
///
/// [`cohen_d`]; reading: [Effect size](https://en.wikipedia.org/wiki/Effect_size).
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::hedges_g;
/// let g = hedges_g(&[1.0_f64, 2.0, 3.0], &[2.0, 3.0, 4.0])?;
/// assert!(g > -1.0 && g < 0.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # References
///
/// Method: `docs/methods/t_tests.md#hedges_g`.
pub fn hedges_g<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    let (diff, sp, n1, n2) = pooled_parts(x, y)?;
    let four = T::from_f64(4.0);
    let nine = T::from_f64(9.0);
    let three = T::from_f64(3.0);
    value(diff / sp * (T::ONE - three / (four * (n1 + n2) - nine)))
}

#[rustfmt::skip]
#[path = "generated/t_tests.rs"]
mod forms;
pub use forms::*;
