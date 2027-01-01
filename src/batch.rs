//! Batch functions: many samples in one call, slices in and slices out.
//!
//! A batch call takes one slice that holds `out.len()` rows of `row_len` values each. Lane `i`
//! is the scalar function applied to row `i`. Each lane has the same bits, or the same
//! [`Error`], as that scalar call. The call allocates nothing: it works in chunks of at most
//! 64 lanes on the stack. A wrong slice length gives a [`BatchError`] and writes nothing.

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;
use crate::{correlation, moments};

pub use kernel::{batch_kernel, force_scalar_kernel};

/// Why a batch call did not run: a slice length does not fit `row_len` and the lane count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// `row_len` is zero.
    ZeroRowLength,
    /// The named slice does not hold `row_len` times `out.len()` values.
    LengthMismatch {
        /// The argument name (`"data"`, `"x"`, `"y"` or `"weights"`).
        name: &'static str,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroRowLength => write!(f, "row_len must be at least 1"),
            Self::LengthMismatch { name } => {
                write!(f, "{name} must hold row_len values for each output lane")
            }
        }
    }
}

impl core::error::Error for BatchError {}

fn check<T>(
    row_len: usize,
    out: &[Result<T, Error>],
    inputs: &[(&'static str, usize)],
) -> Result<(), BatchError> {
    if row_len == 0 {
        return Err(BatchError::ZeroRowLength);
    }
    let need = row_len.checked_mul(out.len());
    for &(name, len) in inputs {
        if need != Some(len) {
            return Err(BatchError::LengthMismatch { name });
        }
    }
    Ok(())
}

/// Finds the average of each row of measurements. Use it to summarise many samples in one call.
/// [`moments::mean`] of each row of `data`.
///
/// Lane `i` of `out` is the mean of `data[i * row_len..(i + 1) * row_len]`.
/// Number type: computes in the caller's type `T`.
/// # Errors
/// Returns [`BatchError`] when `row_len` is zero or `data.len() != row_len * out.len()`;
/// `out` is then not written. A bad row gives the scalar error in its own lane only.
/// # Example
/// ```
/// use ricemath_descriptive_stats::batch::mean_batch;
/// let mut out = [Ok(0.0_f64); 2];
/// mean_batch(&[1.0, 3.0, 2.0, 6.0], 2, &mut out)?;
/// assert_eq!(out, [Ok(2.0), Ok(4.0)]);
/// # Ok::<(), ricemath_descriptive_stats::batch::BatchError>(())
/// ```
///
/// # See also
/// [`crate::moments::mean()`]; reading: [Arithmetic mean](https://en.wikipedia.org/wiki/Arithmetic_mean).
///
/// # References
///
/// Method: `docs/methods/batch.md#mean_batch`.
pub fn mean_batch<T: Float>(
    data: &[T],
    row_len: usize,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check(row_len, out, &[("data", data.len())])?;
    #[cfg(feature = "simd")]
    if crate::simd::mean(data, row_len, out) {
        return Ok(());
    }
    kernel::run(data.chunks_exact(row_len), out, moments::mean);
    Ok(())
}

/// Finds a weighted average for each row. Use it when many samples have matching rows of observation weights.
/// [`moments::weighted_mean`] of each row of `data` with the same row of `weights`.
///
/// Number type: computes in the caller's type `T`.
/// # Errors
/// Returns [`BatchError`] when `row_len` is zero or `data` or `weights` does not hold
/// `row_len * out.len()` values; `out` is then not written. A bad row gives the scalar error
/// in its own lane only.
/// # Example
/// ```
/// use ricemath_descriptive_stats::batch::weighted_mean_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// weighted_mean_batch(&[1.0, 3.0], &[1.0, 3.0], 2, &mut out)?;
/// assert_eq!(out, [Ok(2.5)]);
/// # Ok::<(), ricemath_descriptive_stats::batch::BatchError>(())
/// ```
///
/// # See also
/// [`crate::moments::weighted_mean()`]; reading: [Weighted arithmetic mean](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean).
///
/// # References
///
/// Method: `docs/methods/batch.md#weighted_mean_batch`.
pub fn weighted_mean_batch<T: Float>(
    data: &[T],
    weights: &[T],
    row_len: usize,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check(
        row_len,
        out,
        &[("data", data.len()), ("weights", weights.len())],
    )?;
    #[cfg(feature = "simd")]
    if crate::simd::weighted_mean(data, weights, row_len, out) {
        return Ok(());
    }
    let rows = data
        .chunks_exact(row_len)
        .zip(weights.chunks_exact(row_len));
    kernel::run(rows, out, |(d, w)| moments::weighted_mean(d, w));
    Ok(())
}

/// Finds straight-line correlation for each pair of rows. Use it to compare many paired samples in one call.
/// [`correlation::pearson`] of each row of `x` with the same row of `y`.
///
/// Number type: computes in the caller's type `T`.
/// # Errors
/// Returns [`BatchError`] when `row_len` is zero or `x` or `y` does not hold
/// `row_len * out.len()` values; `out` is then not written. A bad row gives the scalar error
/// in its own lane only.
/// # Example
/// ```
/// use ricemath_descriptive_stats::batch::pearson_batch;
/// let mut out = [Ok(0.0_f64); 1];
/// pearson_batch(&[1.0, 2.0], &[3.0, 5.0], 2, &mut out)?;
/// assert!(out[0].is_ok());
/// # Ok::<(), ricemath_descriptive_stats::batch::BatchError>(())
/// ```
///
/// # See also
/// [`crate::correlation::pearson()`]; reading: [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/batch.md#pearson_batch`.
pub fn pearson_batch<T: Float>(
    x: &[T],
    y: &[T],
    row_len: usize,
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check(row_len, out, &[("x", x.len()), ("y", y.len())])?;
    #[cfg(feature = "simd")]
    if crate::simd::pearson(x, y, row_len, out) {
        return Ok(());
    }
    let rows = x.chunks_exact(row_len).zip(y.chunks_exact(row_len));
    kernel::run(rows, out, |(a, b)| correlation::pearson(a, b));
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
