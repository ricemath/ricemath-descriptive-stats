//! Whole-task records: describe one sample, compare two groups, compare pairs, each in one call.
//!
//! Functions: `describe_sample`, `compare_two_groups`, `compare_paired`.
//! The functions call the public functions of this crate and write no formula a second time,
//! except the large-sample interval of an effect size (`docs/methods/whole_task.md`).
//!
//! This library has no `Measured` type. The spread of the values is the uncertainty here: each
//! record gives the standard error and the confidence intervals. The functions are generic over
//! `f32` and `f64`.

use crate::error::{Error, check_data, check_len, invalid, no_value};
use crate::float::Float;
use crate::moments::{kurtosis, mean, skewness, variance};
use crate::order::sort_values;
use crate::quantile::quantile_sorted;
use crate::regression::normal_quantile;
use crate::support::count_of;
use crate::t_tests::{
    Variances, check_confidence, cohen_d, hedges_g, t_test_one_sample, t_test_paired,
    t_test_two_sample,
};
use crate::types::{Bias, QuantileType};

/// The description of one sample. Units: the unit of the data, except `count`, `skewness` and
/// `kurtosis` (dimensionless).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleSummary<T> {
    /// Number of values.
    pub count: usize,
    /// Arithmetic mean.
    pub mean: T,
    /// Sample variance (divisor `n - 1`), in the square of the unit.
    pub variance: T,
    /// Sample standard deviation (divisor `n - 1`).
    pub std_dev: T,
    /// Standard error of the mean.
    pub std_error: T,
    /// Lower limit of the t interval of the mean.
    pub mean_low: T,
    /// Upper limit of the t interval of the mean.
    pub mean_high: T,
    /// Smallest value.
    pub smallest: T,
    /// First quartile (type 7).
    pub q1: T,
    /// Median (type 7).
    pub median: T,
    /// Third quartile (type 7).
    pub q3: T,
    /// Largest value.
    pub largest: T,
    /// Interquartile range `q3 - q1` (type 7).
    pub iqr: T,
    /// Corrected skewness; `None` below 3 values or when all values are equal.
    pub skewness: Option<T>,
    /// Corrected excess kurtosis; `None` below 4 values or when all values are equal.
    pub kurtosis: Option<T>,
}

/// The comparison of two independent groups (Welch test, effect size `g`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupComparison<T> {
    /// Values in `x`.
    pub count_x: usize,
    /// Values in `y`.
    pub count_y: usize,
    /// Mean of `x`.
    pub mean_x: T,
    /// Mean of `y`.
    pub mean_y: T,
    /// `mean_x - mean_y`.
    pub difference: T,
    /// Welch t statistic.
    pub t: T,
    /// Welch degrees of freedom.
    pub df: T,
    /// Two-sided p-value.
    pub p_two_sided: T,
    /// Lower limit of the interval of the difference.
    pub difference_low: T,
    /// Upper limit of the interval of the difference.
    pub difference_high: T,
    /// Cohen's d (dimensionless).
    pub cohen_d: T,
    /// Hedges' g (dimensionless).
    pub hedges_g: T,
    /// Lower limit of the approximate interval of `g`.
    pub g_low: T,
    /// Upper limit of the approximate interval of `g`.
    pub g_high: T,
}

/// The comparison of paired values (`after - before`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairedComparison<T> {
    /// Number of pairs.
    pub count: usize,
    /// Mean of `after - before`.
    pub mean_difference: T,
    /// Standard deviation of the differences (divisor `n - 1`).
    pub sd_difference: T,
    /// The t statistic.
    pub t: T,
    /// Degrees of freedom `n - 1`.
    pub df: T,
    /// Two-sided p-value.
    pub p_two_sided: T,
    /// Lower limit of the interval of the mean difference.
    pub difference_low: T,
    /// Upper limit of the interval of the mean difference.
    pub difference_high: T,
    /// `mean_difference / sd_difference` (dimensionless).
    pub effect_dz: T,
    /// Lower limit of the approximate interval of `dz`.
    pub dz_low: T,
    /// Upper limit of the approximate interval of `dz`.
    pub dz_high: T,
}

fn from_count<T: Float>(n: usize) -> Result<T, Error> {
    count_of(n).ok_or_else(|| invalid("data", "has too many values for this type"))
}

/// The half width `z s` of the large-sample interval; `z` is the normal quantile at `(1 + confidence) / 2`
/// (`normal_quantile` takes the two-sided level `confidence`).
fn half_width<T: Float>(confidence: T, s2: T) -> T {
    normal_quantile(confidence) * s2.sqrt()
}

/// Use to describe one sample in one record: moments, t interval of the mean, quartiles and shape.
///
/// Units: the unit of the data for the location and spread fields; `skewness` and `kurtosis` have
/// no unit. `data` needs 2 or more finite values; `confidence` is in (0, 1), a fraction such as
/// 0.95; `work` has the length of `data` or more (copy and sort area; `data` is not changed).
/// Number type: computes in the caller's type `T`. This library has no `Measured` type: the spread
/// of the values is the uncertainty, and the record gives the standard error and the interval.
///
/// # Errors
///
/// `InvalidInput` for `data`, `confidence` and `work` (too short).
///
/// # Example
/// ```
/// use ricemath_descriptive_stats::whole_task::describe_sample;
/// let mut work = [0.0_f64; 8];
/// let s = describe_sample(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0], 0.95, &mut work)?;
/// assert!((s.mean - 5.0).abs() < 1e-12);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
///
/// [`t_test_one_sample`], [`compare_two_groups`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # References
///
/// Method: `docs/methods/whole_task.md#describe_sample`.
pub fn describe_sample<T: Float>(
    data: &[T],
    confidence: T,
    work: &mut [T],
) -> Result<SampleSummary<T>, Error> {
    check_data("data", data, 2)?;
    check_confidence(confidence)?;
    check_len("work", work.len(), data.len())?;
    let work = work
        .get_mut(..data.len())
        .ok_or_else(|| invalid("work", "is too short"))?;
    work.copy_from_slice(data);
    sort_values(work)?;
    let var = variance(data, Bias::Corrected)?;
    let (mean, std_error, mean_low, mean_high) = if var > T::ZERO {
        let r = t_test_one_sample(data, T::ZERO, confidence)?;
        (r.estimate, r.standard_error, r.ci_low, r.ci_high)
    } else {
        let m = mean(data)?;
        (m, T::ZERO, m, m)
    };
    let q = |p: f64| quantile_sorted(work, T::from_f64(p), QuantileType::Type7);
    let (smallest, largest) = (q(0.0)?, q(1.0)?);
    let (q1, median, q3) = (q(0.25)?, q(0.5)?, q(0.75)?);
    let shape = |r: Result<T, Error>| match r {
        Ok(v) => Ok(Some(v)),
        Err(Error::NoValue { .. }) => Ok(None),
        Err(e) => Err(e),
    };
    let skew = if data.len() >= 3 {
        shape(skewness(data, Bias::Corrected))?
    } else {
        None
    };
    let kurt = if data.len() >= 4 {
        shape(kurtosis(data, Bias::Corrected))?
    } else {
        None
    };
    Ok(SampleSummary {
        count: data.len(),
        mean,
        variance: var,
        std_dev: var.sqrt(),
        std_error,
        mean_low,
        mean_high,
        smallest,
        q1,
        median,
        q3,
        largest,
        iqr: q3 - q1,
        skewness: skew,
        kurtosis: kurt,
    })
}

/// Use to compare two independent groups in one record: Welch t test, interval of the difference,
/// Cohen's d, Hedges' g and an approximate interval of g.
///
/// Units: the unit of the data for the means, difference and its interval; `t`, `df`, p-value and
/// the effect sizes have no unit. `x` and `y` need 2 or more finite values each; `confidence` is in
/// (0, 1), a fraction such as 0.95. The interval of g is the large-sample normal interval
/// `g -+ z s` with `s^2 = (n1 + n2) / (n1 n2) + g^2 / (2 (n1 + n2))`: it is approximate, and more so
/// below 20 values in a group. Number type: computes in the caller's type `T`. This library has no
/// `Measured` type: the spread of the values is the uncertainty, and the record gives the
/// intervals.
///
/// # Errors
///
/// `InvalidInput` for `x`, `y` and `confidence`; `NoValue` when both groups are constant.
///
/// # Example
/// ```
/// use ricemath_descriptive_stats::whole_task::compare_two_groups;
/// let c = compare_two_groups(&[10.0_f64, 12.0, 14.0], &[11.0, 13.0, 15.0, 17.0], 0.90)?;
/// assert!((c.difference + 2.0).abs() < 1e-12);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
///
/// [`t_test_two_sample`], [`compare_paired`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # References
///
/// Method: `docs/methods/whole_task.md#compare_two_groups`.
pub fn compare_two_groups<T: Float>(
    x: &[T],
    y: &[T],
    confidence: T,
) -> Result<GroupComparison<T>, Error> {
    check_data("x", x, 2)?;
    check_data("y", y, 2)?;
    check_confidence(confidence)?;
    let r = t_test_two_sample(x, y, Variances::Welch, confidence)?;
    let d = cohen_d(x, y)?;
    let g = hedges_g(x, y)?;
    let (n1, n2) = (from_count::<T>(x.len())?, from_count::<T>(y.len())?);
    let tot = n1 + n2;
    let s2 = tot / (n1 * n2) + g * g / (T::TWO * tot);
    let hw = half_width(confidence, s2);
    let mean_x = mean(x)?;
    let mean_y = mean(y)?;
    Ok(GroupComparison {
        count_x: x.len(),
        count_y: y.len(),
        mean_x,
        mean_y,
        difference: r.estimate,
        t: r.statistic,
        df: r.df,
        p_two_sided: r.p_two_sided,
        difference_low: r.ci_low,
        difference_high: r.ci_high,
        cohen_d: d,
        hedges_g: g,
        g_low: g - hw,
        g_high: g + hw,
    })
}

/// Use to compare paired values in one record: t test of `after - before`, its interval, and the effect
/// size `dz` with an approximate interval.
///
/// Units: the unit of the data for the mean difference, its standard deviation and interval; `t`,
/// `df`, p-value and `dz` have no unit. `before` and `after` need 2 or more finite values each and
/// equal length; `confidence` is in (0, 1), a fraction such as 0.95. The interval of dz is the
/// large-sample normal interval `dz -+ z s` with `s^2 = 1 / n + dz^2 / (2 n)`: it is approximate,
/// and more so below 20 pairs. Number type: computes in the caller's type `T`. This library has no
/// `Measured` type: the spread of the values is the uncertainty, and the record gives the
/// intervals.
///
/// # Errors
///
/// `InvalidInput` for `before`, `after` and `confidence`; `NoValue` when all differences are equal.
///
/// # Example
/// ```
/// use ricemath_descriptive_stats::whole_task::compare_paired;
/// let c = compare_paired(&[1.0_f64, 2.0, 3.0, 4.0], &[2.0, 2.0, 5.0, 7.0], 0.90)?;
/// assert!((c.mean_difference - 1.5).abs() < 1e-12);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
///
/// [`t_test_paired`], [`compare_two_groups`]; reading: [Student's t-test](https://en.wikipedia.org/wiki/Student%27s_t-test).
///
/// # References
///
/// Method: `docs/methods/whole_task.md#compare_paired`.
pub fn compare_paired<T: Float>(
    before: &[T],
    after: &[T],
    confidence: T,
) -> Result<PairedComparison<T>, Error> {
    check_data("before", before, 2)?;
    check_data("after", after, 2)?;
    if before.len() != after.len() {
        return Err(invalid("after", "must have the length of before"));
    }
    check_confidence(confidence)?;
    let r = t_test_paired(after, before, confidence)?;
    let n = from_count::<T>(before.len())?;
    let sd = r.standard_error * n.sqrt();
    if sd.is_nan() || sd <= T::ZERO {
        return Err(no_value(
            "the standard deviation of the differences is zero",
        ));
    }
    let dz = r.estimate / sd;
    let s2 = T::ONE / n + dz * dz / (T::TWO * n);
    let hw = half_width(confidence, s2);
    Ok(PairedComparison {
        count: before.len(),
        mean_difference: r.estimate,
        sd_difference: sd,
        t: r.statistic,
        df: r.df,
        p_two_sided: r.p_two_sided,
        difference_low: r.ci_low,
        difference_high: r.ci_high,
        effect_dz: dz,
        dz_low: dz - hw,
        dz_high: dz + hw,
    })
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
