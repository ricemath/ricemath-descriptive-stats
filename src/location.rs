//! Robust location: the trimmed mean, the winsorized mean and the Hodges-Lehmann estimator.
//! (The median is in `crate::order`.)
//!
//! Row `ROBUST-LOCATION`; replay and property tests are in `tests/location.rs`.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn trimmed_mean<T: Float>(data: &mut [T], proportion: T) -> Result<T, Error>
//! pub fn winsorized_mean<T: Float>(data: &mut [T], proportion: T) -> Result<T, Error>
//! pub fn hodges_lehmann<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1` = `proportion`; `hodges_lehmann`: give a scratch of the needed length).
//!
//! Inputs, in this order: `crate::error::check_data("data", data, 1)`, then `proportion`
//! (`crate::error::check_proportion("proportion", proportion)`: in `[0, 1/2)`), or the scratch
//! length (`crate::error::check_len("scratch", scratch.len(), n (n + 1) / 2)`; when
//! `n (n + 1) / 2` overflows `usize`, `InvalidInput "data"`).
//!
//! Method:
//! - Trimmed and winsorized: sort `data` in place (`crate::order::sort_values`; say so in the
//!   doc). `k = floor(n proportion)`, exact for the binary value of `proportion`: the `j` of
//!   `crate::support::floor_product(n, proportion)` (design point C7; `p = 0.3`, `n = 10`
//!   gives `k = 2`). Trimmed: the mean of `x(k + 1) .. x(n - k)` (`n - 2 k >= 1` always).
//!   Winsorized: the `k` smallest values count as `x(k + 1)` and the `k` largest as
//!   `x(n - k)`; the mean of the `n` values. Sums through `crate::support::Sum`; the counts
//!   as floats. Result through `crate::error::value`.
//! - Hodges-Lehmann: the median of the `n (n + 1) / 2` Walsh averages `(x_i + x_j) / 2`,
//!   `i <= j`. Write each average into `scratch` with `crate::support::midpoint` (no
//!   overflow), then take the median of `scratch[..n (n + 1) / 2]` with `crate::order::median`
//!   (it sorts the scratch). `data` is not changed.
//!
//! The `x` column: scipy `trim_mean` and `mstats.winsorize(...).mean()` (their cut count is
//! formed in float64, so they differ from the exact `k` at some proportions; the generator
//! dropped those values), numpy median of the Walsh averages.

use crate::error::{Error, check_data, check_len, check_proportion, invalid, no_value, value};
use crate::float::Float;
use crate::order::{median, sort_values};
use crate::support::{Sum, floor_product, midpoint};

/// Averages the values left after removing both ends of the ordered sample. Use it to reduce the influence of extreme observations.
/// The mean after removing `k = floor(n * proportion)` observations from each end.
/// The product is exact for the binary value of `proportion`.
///
/// Sorts the caller's `data` slice ascending in place. Requires nonempty finite data
/// with a length exactly countable in `T`, and finite `0 <= proportion < 1/2`.
/// No scratch is needed.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"data"` for invalid data, then `"proportion"` for an
/// invalid cut proportion. [`Error::NoValue`] indicates a nonfinite result.
///
/// # Example
///
/// ```
/// let mut data = [100.0_f64, 1.0, 3.0, 2.0];
/// let result = ricemath_descriptive_stats::location::trimmed_mean(&mut data, 0.25).unwrap();
/// assert!((result - 2.5).abs() < 1e-14);
/// ```
///
/// # See also
/// [`crate::winsorized_mean()`]; reading: [Truncated mean](https://en.wikipedia.org/wiki/Truncated_mean).
///
/// # References
///
/// Method: `docs/methods/location.md#trimmed_mean`.
pub fn trimmed_mean<T: Float>(data: &mut [T], proportion: T) -> Result<T, Error> {
    let n = check_data("data", data, 1)?;
    check_proportion("proportion", proportion)?;
    sort_values(data)?;
    let (k, _, _) = floor_product(n, proportion);
    let cut = cut_index(k);
    let inner = data.get(cut..data.len() - cut).unwrap_or_default();
    value(location_mean(inner.iter().copied(), n - T::TWO * k))
}

/// Averages values after replacing both extremes with nearer values. Use it to limit outlier influence while keeping every observation.
/// The mean with the `k = floor(n * proportion)` values at each end replaced by the
/// nearest retained value. The cut count uses the exact binary product.
///
/// Sorts the caller's `data` slice ascending in place. Requires nonempty finite data
/// with a length exactly countable in `T`, and finite `0 <= proportion < 1/2`.
/// No scratch is needed.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"data"` for invalid data, then `"proportion"` for an
/// invalid cut proportion. [`Error::NoValue`] indicates a nonfinite result.
///
/// # Example
///
/// ```
/// let mut data = [100.0_f64, 1.0, 3.0, 2.0];
/// let result = ricemath_descriptive_stats::location::winsorized_mean(&mut data, 0.25).unwrap();
/// assert!((result - 2.5).abs() < 1e-14);
/// ```
///
/// # See also
/// [`crate::trimmed_mean()`]; reading: [Winsorized mean](https://en.wikipedia.org/wiki/Winsorized_mean).
///
/// # References
///
/// Method: `docs/methods/location.md#winsorized_mean`.
pub fn winsorized_mean<T: Float>(data: &mut [T], proportion: T) -> Result<T, Error> {
    let n = check_data("data", data, 1)?;
    check_proportion("proportion", proportion)?;
    sort_values(data)?;
    let (k, _, _) = floor_product(n, proportion);
    let cut = cut_index(k);
    let inner = data.get(cut..data.len() - cut).unwrap_or_default();
    let lower = inner.first().copied().unwrap_or(T::NAN);
    let upper = inner.last().copied().unwrap_or(T::NAN);
    let values = core::iter::repeat_n(lower, cut)
        .chain(inner.iter().copied())
        .chain(core::iter::repeat_n(upper, cut));
    value(location_mean(values, n))
}

/// Finds a typical value from the middle of pairwise averages. Use it for a centre estimate that resists outliers.
/// The median of the `n * (n + 1) / 2` Walsh averages `(data[i] + data[j]) / 2`,
/// for `i <= j`, using midpoints that avoid overflow.
///
/// Requires nonempty finite data whose length is exactly countable in `T`.
/// Writes and sorts the first `n * (n + 1) / 2` elements of caller `scratch`;
/// any surplus scratch and the input data remain unchanged.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"data"` for invalid data or an overflowing Walsh
/// count, then `"scratch"` if the scratch slice is too short. The Walsh count must
/// also be exactly countable in `T` for the median.
///
/// # Example
///
/// ```
/// let mut scratch = [0.0_f64; 6];
/// let result = ricemath_descriptive_stats::location::hodges_lehmann(&[1.0, 2.0, 3.0], &mut scratch);
/// assert_eq!(result.unwrap(), 2.0);
/// ```
///
/// # See also
/// [`crate::median()`]; reading: [Hodges–Lehmann estimator](https://en.wikipedia.org/wiki/Hodges%E2%80%93Lehmann_estimator).
///
/// # References
///
/// Method: `docs/methods/location.md#hodges_lehmann`.
/// - Hodges, J. L. (1963), Estimates of Location Based on Rank Tests; locator: missing; not read.
pub fn hodges_lehmann<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error> {
    check_data("data", data, 1)?;
    let n = data.len();
    // Divide the even factor first so a representable triangular count is accepted.
    let next = n
        .checked_add(1)
        .ok_or_else(|| invalid("data", "Walsh count overflows"))?;
    let need = if n % 2 == 0 {
        (n / 2).checked_mul(next)
    } else {
        n.checked_mul(next / 2)
    }
    .ok_or_else(|| invalid("data", "Walsh count overflows"))?;
    check_len("scratch", scratch.len(), need)?;
    let work = scratch.get_mut(..need).unwrap_or_default();
    let mut output = work.iter_mut();
    for (i, &x) in data.iter().enumerate() {
        for &y in data.iter().skip(i) {
            if let Some(slot) = output.next() {
                *slot = midpoint(x, y);
            }
        }
    }
    median(work)
}

/// Finds the middle of all differences between two samples. Use it to estimate how far one group's values shift from the other's.
/// The median of all pairwise differences `x[i] - y[j]`.
///
/// Requires nonempty finite samples with exactly countable lengths. Writes and sorts the
/// first `x.len() * y.len()` elements of caller `scratch`; the samples remain unchanged.
/// The sign is positive when values in `x` lie above values in `y`.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"` or `"y"` for invalid samples or count, then
/// `"scratch"` when scratch is too short. [`Error::NoValue`] indicates an overflowing
/// difference or nonfinite median.
///
/// # Example
///
/// ```
/// let mut scratch = [0.0_f64; 3];
/// // The differences are 3, 4 and 5; their median is 4.
/// let shift = ricemath_descriptive_stats::location::hodges_lehmann_shift(&[4.0, 5.0, 6.0], &[1.0], &mut scratch);
/// assert_eq!(shift, Ok(4.0));
/// ```
///
/// # See also
/// [`crate::mann_whitney()`]; reading: [Hodges–Lehmann estimator](https://en.wikipedia.org/wiki/Hodges%E2%80%93Lehmann_estimator).
///
/// # References
///
/// Method: `docs/methods/location.md#hodges_lehmann_shift`.
/// - Hodges, J. L. (1963), Estimates of Location Based on Rank Tests; locator: missing; not read.
pub fn hodges_lehmann_shift<T: Float>(x: &[T], y: &[T], scratch: &mut [T]) -> Result<T, Error> {
    check_data("x", x, 1)?;
    check_data("y", y, 1)?;
    let need = x
        .len()
        .checked_mul(y.len())
        .ok_or_else(|| invalid("x", "difference count overflows"))?;
    if crate::support::count_of::<T>(need).is_none() {
        return Err(invalid("x", "difference count is not exact in this type"));
    }
    check_len("scratch", scratch.len(), need)?;
    let work = scratch.get_mut(..need).unwrap_or_default();
    let mut output = work.iter_mut();
    for &a in x {
        for &b in y {
            if let Some(slot) = output.next() {
                let difference = a - b;
                if !difference.is_finite() {
                    return Err(no_value("difference above the type range"));
                }
                *slot = difference;
            }
        }
    }
    median(work)
}

/// Converts an exact floating cut count to an index without a numeric cast.
fn cut_index<T: Float>(k: T) -> usize {
    let mut count = T::ZERO;
    let mut index = 0;
    while count < k {
        count = count + T::ONE;
        index += 1;
    }
    index
}

/// A corrected two-pass mean in units of the largest magnitude, avoiding overflow
/// in both partial sums and deviations of opposite-sign finite inputs.
fn location_mean<T: Float>(values: impl Iterator<Item = T> + Clone, n: T) -> T {
    let scale = values.clone().fold(T::ZERO, |s, x| s.max(x.abs()));
    if scale <= T::ZERO {
        return T::ZERO;
    }
    let mut total = Sum::new();
    for x in values.clone() {
        total.add(x / scale);
    }
    let mean = total.value() / n;
    let mut correction = Sum::new();
    for x in values {
        correction.add(x / scale - mean);
    }
    (mean + correction.value() / n) * scale
}

/// Propagates independent measurement errors through [`trimmed_mean`]. Use it to carry input measurement error into the result.
/// `proportion` is exact. Uses the first `data.len()` entries of caller `work`.
///
/// Precision: analytic first-order derivatives in `f64`, rounded once to `T`.
/// The value is the plain result bit for bit. At a tie with unequal derivatives,
/// an uncertain observation has no single slope and returns an error.
///
/// # Errors
/// Plain input errors, short work, nonfinite uncertainty, or an unresolved slope at a tie.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let data = [1.0_f64, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
/// let r = ricemath_descriptive_stats::location::trimmed_mean_u(&data, 0.25, &mut [0.0; 4]).unwrap();
/// assert_eq!(r.value, 3.0);
/// ```
///
/// # See also
/// [`trimmed_mean`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/location.md#trimmed_mean_u`.
///
/// # References
///
/// Method: `docs/methods/location.md#trimmed_mean_u`.
pub fn trimmed_mean_u<T: Float + num_core::measured::MeasuredFloat>(
    data: &[num_core::measured::Measured<T>],
    proportion: T,
    work: &mut [T],
) -> Result<num_core::measured::Uncertain<T>, Error> {
    measured_mean(data, proportion, work, false)
}

/// Propagates independent measurement errors through [`winsorized_mean`]. Use it to carry input measurement error into the result.
/// `proportion` is exact. Uses the first `data.len()` entries of caller `work`.
///
/// Precision: analytic first-order derivatives in `f64`, rounded once to `T`.
/// The value is the plain result bit for bit. At a tie with unequal derivatives,
/// an uncertain observation has no single slope and returns an error.
///
/// # Errors
/// Plain input errors, short work, nonfinite uncertainty, or an unresolved slope at a tie.
///
/// # Example
/// ```
/// use num_core::measured::Measured;
/// let data = [1.0_f64, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
/// let r = ricemath_descriptive_stats::location::winsorized_mean_u(&data, 0.25, &mut [0.0; 4]).unwrap();
/// assert_eq!(r.value, 3.0);
/// ```
///
/// # See also
/// [`trimmed_mean`]; reading: [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// Method: `docs/methods/location.md#winsorized_mean_u`.
///
/// # References
///
/// Method: `docs/methods/location.md#winsorized_mean_u`.
pub fn winsorized_mean_u<T: Float + num_core::measured::MeasuredFloat>(
    data: &[num_core::measured::Measured<T>],
    proportion: T,
    work: &mut [T],
) -> Result<num_core::measured::Uncertain<T>, Error> {
    measured_mean(data, proportion, work, true)
}

fn measured_mean<T: Float + num_core::measured::MeasuredFloat>(
    data: &[num_core::measured::Measured<T>],
    proportion: T,
    work: &mut [T],
    winsor: bool,
) -> Result<num_core::measured::Uncertain<T>, Error> {
    check_len("work", work.len(), data.len())?;
    let sorted = work.get_mut(..data.len()).unwrap_or_default();
    for (out, input) in sorted.iter_mut().zip(data) {
        *out = input.value();
    }
    let result = if winsor {
        winsorized_mean(sorted, proportion)?
    } else {
        trimmed_mean(sorted, proportion)?
    };
    let n = check_data("data", sorted, 1)?;
    let (k, _, _) = floor_product(n, proportion);
    let cut = cut_index(k);
    let end = data.len() - cut - 1;
    let weight = |i: usize| {
        if i < cut || i > end {
            0.0
        } else if !winsor {
            1.0 / (n - T::TWO * k).to_f64()
        } else if cut == end {
            1.0
        } else if i == cut || i == end {
            (k + T::ONE).to_f64() / n.to_f64()
        } else {
            1.0 / n.to_f64()
        }
    };
    let mut std_dev = 0.0;
    for input in data {
        if input.std_dev() == T::ZERO {
            continue;
        }
        let first = sorted.partition_point(|v| *v < input.value());
        let last = sorted.partition_point(|v| *v <= input.value()) - 1;
        let derivative = weight(first);
        // A tied block can cross both boundaries, even when its endpoint weights agree.
        if (first..=last).any(|i| weight(i).to_bits() != derivative.to_bits()) {
            return Err(no_value("no single finite slope at a selection tie"));
        }
        std_dev = libm::hypot(std_dev, derivative * input.std_dev().to_f64());
    }
    let std_dev = T::from_f64(std_dev);
    if !std_dev.is_finite() {
        return Err(no_value("standard deviation is not finite"));
    }
    Ok(num_core::measured::Uncertain {
        value: result,
        std_dev,
        warning: None,
    })
}
