//! Stable, compensated moments and biased weighted variance.
//! Inputs are read without sorting or scratch storage. All sums use Neumaier compensation.

use crate::error::{Error, check_data, invalid, no_value, value};
use crate::float::Float;
use crate::support::Sum;
use crate::types::Bias;

/// Arithmetic mean: `m0 = sum x / n`, corrected by `sum (x - m0) / n`.
/// Data must be finite and nonempty, with an exactly representable length.
/// Does not sort or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid data and `NoValue` for a nonfinite result.
/// # Example
/// ```
/// assert_eq!(ricemath_descriptive_stats::moments::mean(&[1.0_f64, 3.0]), Ok(2.0));
/// ```
pub fn mean<T: Float>(data: &[T]) -> Result<T, Error> {
    let n = check_data("data", data, 1)?;
    value(center(data, n))
}

fn center<T: Float>(data: &[T], n: T) -> T {
    let mut sum = Sum::new();
    for &x in data {
        sum.add(x);
    }
    let m0 = sum.value() / n;
    let mut correction = Sum::new();
    for &x in data {
        correction.add(x - m0);
    }
    m0 + correction.value() / n
}

fn constant<T: Float>(data: &[T]) -> bool {
    data.first()
        .is_some_and(|first| data.iter().all(|x| x == first))
}

/// Variance: `(sum d² - (sum d)² / n) / denominator`, with `d = x - mean`.
/// The denominator is `n` (biased) or `n - 1` (corrected).
/// Requires finite data, an exact length, and at least one value (corrected: two).
/// Does not sort or require scratch storage. Constant data gives exactly zero.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid data and `NoValue` for a nonfinite result.
/// # Example
/// ```
/// use ricemath_descriptive_stats::{Bias, moments::variance};
/// assert_eq!(variance(&[1.0_f64, 3.0], Bias::Biased), Ok(1.0));
/// ```
pub fn variance<T: Float>(data: &[T], bias: Bias) -> Result<T, Error> {
    let n = check_data("data", data, if bias == Bias::Corrected { 2 } else { 1 })?;
    if constant(data) {
        return value(T::ZERO);
    }
    let m = center(data, n);
    let (mut squares, mut residual) = (Sum::new(), Sum::new());
    for &x in data {
        let d = x - m;
        squares.add(d * d);
        residual.add(d);
    }
    let r = residual.value();
    let denominator = if bias == Bias::Corrected {
        n - T::ONE
    } else {
        n
    };
    value((squares.value() - r * (r / n)) / denominator)
}

fn scaled_moments<T: Float>(data: &[T], n: T) -> Result<(T, T, T), Error> {
    if constant(data) {
        return Err(no_value("zero variance"));
    }
    let m = center(data, n);
    let scale = data.iter().fold(T::ZERO, |s, &x| s.max((x - m).abs()));
    let (mut second, mut third, mut fourth) = (Sum::new(), Sum::new(), Sum::new());
    for &x in data {
        let u = (x - m) / scale;
        let square = u * u;
        second.add(square);
        third.add(square * u);
        fourth.add(square * square);
    }
    Ok((second.value() / n, third.value() / n, fourth.value() / n))
}

/// Skewness `g1 = m3 / m2^(3/2)` from deviations scaled by their maximum magnitude.
/// Corrected: `g1 sqrt(n (n - 1)) / (n - 2)`.
/// Requires finite data, an exact length, and one value (corrected: three).
/// Does not sort or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid data; `NoValue` for zero spread or a nonfinite result.
/// # Example
/// ```
/// use ricemath_descriptive_stats::{Bias, moments::skewness};
/// assert_eq!(skewness(&[1.0_f64, 2.0, 3.0], Bias::Biased), Ok(0.0));
/// ```
pub fn skewness<T: Float>(data: &[T], bias: Bias) -> Result<T, Error> {
    let n = check_data("data", data, if bias == Bias::Corrected { 3 } else { 1 })?;
    let (m2, m3, _) = scaled_moments(data, n)?;
    let g1 = m3 / (m2 * m2.sqrt());
    value(if bias == Bias::Corrected {
        g1 * (n * (n - T::ONE)).sqrt() / (n - T::TWO)
    } else {
        g1
    })
}

/// Excess kurtosis `g2 = m4 / m2² - 3`, using scaled deviations.
/// Corrected: `((n + 1) g2 + 6) (n - 1) / ((n - 2) (n - 3))`.
/// Requires finite data, an exact length, and one value (corrected: four).
/// Does not sort or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid data; `NoValue` for zero spread or a nonfinite result.
/// # Example
/// ```
/// use ricemath_descriptive_stats::{Bias, moments::kurtosis};
/// assert_eq!(kurtosis(&[1.0_f64, 3.0], Bias::Biased), Ok(-2.0));
/// ```
pub fn kurtosis<T: Float>(data: &[T], bias: Bias) -> Result<T, Error> {
    let n = check_data("data", data, if bias == Bias::Corrected { 4 } else { 1 })?;
    let (m2, _, m4) = scaled_moments(data, n)?;
    let three = T::TWO + T::ONE;
    let g2 = (m4 / m2) / m2 - three;
    value(if bias == Bias::Corrected {
        ((n + T::ONE) * g2 + three * T::TWO) * (n - T::ONE) / ((n - T::TWO) * (n - three))
    } else {
        g2
    })
}

fn weight_sum<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error> {
    check_data("data", data, 1)?;
    if weights.len() != data.len() {
        return Err(invalid("weights", "must have the same length as data"));
    }
    let mut sum = Sum::new();
    for &w in weights {
        if !w.is_finite() || w < T::ZERO {
            return Err(invalid("weights", "must be finite and nonnegative"));
        }
        sum.add(w);
    }
    let total = sum.value();
    if total <= T::ZERO {
        return Err(invalid("weights", "must have a positive sum"));
    }
    Ok(total)
}

fn weighted_center<T: Float>(data: &[T], weights: &[T], total: T) -> T {
    let mut sum = Sum::new();
    for (&x, &w) in data.iter().zip(weights) {
        sum.add(w * x);
    }
    let m0 = sum.value() / total;
    let mut correction = Sum::new();
    for (&x, &w) in data.iter().zip(weights) {
        correction.add(w * (x - m0));
    }
    m0 + correction.value() / total
}

/// Weighted mean `sum w x / sum w`, with a second pass correcting the center.
/// Requires nonempty finite data with an exact length; weights must have the same length,
/// be finite and nonnegative, and have a positive sum. Zero weights are permitted.
/// Does not sort or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for data first, then weights; `NoValue` for a nonfinite result.
/// # Example
/// ```
/// assert_eq!(ricemath_descriptive_stats::moments::weighted_mean(&[1.0_f64, 3.0], &[1.0, 3.0]), Ok(2.5));
/// ```
pub fn weighted_mean<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error> {
    let total = weight_sum(data, weights)?;
    value(weighted_center(data, weights, total))
}

/// Biased weighted variance `sum w (x - mean)² / sum w`.
/// Requires nonempty finite data with an exact length; weights must have the same length,
/// be finite and nonnegative, and have a positive sum. Zero weights are permitted.
/// Does not sort or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for data first, then weights; `NoValue` for a nonfinite result.
/// # Example
/// ```
/// assert_eq!(ricemath_descriptive_stats::moments::weighted_variance(&[1.0_f64, 3.0], &[1.0, 1.0]), Ok(1.0));
/// ```
pub fn weighted_variance<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error> {
    let total = weight_sum(data, weights)?;
    if constant(data) {
        return value(T::ZERO);
    }
    let m = weighted_center(data, weights, total);
    let mut sum = Sum::new();
    for (&x, &w) in data.iter().zip(weights) {
        let d = x - m;
        sum.add(w * d * d);
    }
    value(sum.value() / total)
}

/// Frequency-weight corrected variance `sum w (x - mean)² / (sum w - 1)`.
/// Requires nonempty finite data with an exact length; weights must have the same length,
/// be finite and nonnegative, and have a positive sum. Real weights are permitted.
/// Does not sort or require scratch storage. Constant data gives exactly zero when defined.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for data first, then weights; `NoValue` if the weight sum is
/// at most one or the result is nonfinite.
/// # Example
/// ```
/// use ricemath_descriptive_stats::moments::weighted_variance_frequency;
/// assert_eq!(weighted_variance_frequency(&[1.0_f64, 3.0], &[1.0, 1.0]), Ok(2.0));
/// ```
pub fn weighted_variance_frequency<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error> {
    let total = weight_sum(data, weights)?;
    corrected_weighted_variance(data, weights, total, total - T::ONE)
}

/// Reliability-weight corrected variance `sum w (x - mean)² / (W - sum w² / W)`.
/// Here `W = sum w`. Requires nonempty finite data with an exact length; weights must
/// have the same length, be finite and nonnegative, and have a positive sum.
/// Does not sort or require scratch storage. Constant data gives exactly zero when defined.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for data first, then weights; `NoValue` if the denominator is
/// nonpositive (including a single nonzero weight) or the result is nonfinite.
/// # Example
/// ```
/// use ricemath_descriptive_stats::moments::weighted_variance_reliability;
/// assert_eq!(weighted_variance_reliability(&[1.0_f64, 3.0], &[1.0, 3.0]), Ok(2.0));
/// ```
pub fn weighted_variance_reliability<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error> {
    let total = weight_sum(data, weights)?;
    let mut squares = Sum::new();
    for &w in weights {
        squares.add(w * w);
    }
    corrected_weighted_variance(data, weights, total, total - squares.value() / total)
}

fn corrected_weighted_variance<T: Float>(
    data: &[T],
    weights: &[T],
    total: T,
    denominator: T,
) -> Result<T, Error> {
    if denominator <= T::ZERO || !denominator.is_finite() {
        return Err(no_value(
            "the corrected weight denominator must be positive and finite",
        ));
    }
    if constant(data) {
        return value(T::ZERO);
    }
    let m = weighted_center(data, weights, total);
    let mut sum = Sum::new();
    for (&x, &w) in data.iter().zip(weights) {
        let d = x - m;
        sum.add(w * d * d);
    }
    value(sum.value() / denominator)
}
