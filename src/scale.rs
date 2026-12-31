//! Robust scale: the median absolute deviation (raw and normal-consistent), and the
//! estimators `Sn` and `Qn` of Rousseeuw and Croux by their plain definitions.
//! (The interquartile range is in `crate::quantile`.)
//!
//! Row `ROBUST-SCALE`. Spec: `spec/scale.yaml`; tests: `tests/scale.rs`.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn mad<T: Float>(data: &mut [T], scratch: &mut [T]) -> Result<T, Error>
//! pub fn mad_normal<T: Float>(data: &mut [T], scratch: &mut [T]) -> Result<T, Error>
//! pub fn sn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>
//! pub fn qn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (give a scratch of the needed length).
//!
//! Inputs, in this order: `crate::error::check_data("data", data, need)` (`need` 1 for the
//! MAD, 2 for `Sn` and `Qn`), then `crate::error::check_len("scratch", scratch.len(), len)`
//! with `len` = `n` (MAD), `2 n` (`Sn`), `n (n - 1) / 2` (`Qn`; when it overflows `usize`,
//! `InvalidInput "data"`).
//!
//! Method (order statistics count from 1; `lomed` of `m` values is the
//! `floor((m + 1) / 2)`-th smallest, `himed` the `floor(m / 2) + 1`-th smallest):
//! - `mad`: `med = crate::order::median(data)` (sorts `data` in place; say so in the doc);
//!   `scratch[i] = |x_i - med|`; the result is `crate::order::median` of `scratch[..n]`.
//! - `mad_normal`: `mad` times `crate::MAD_NORMAL` (the generated constant
//!   `1 / Phi^-1(3/4)`; never type it), multiplied in `f64` and rounded once to `T`
//!   (decision D45; `sn` and `qn` apply their constants the same way).
//! - `sn`: for each `i`, `m_i = himed_j |x_i - x_j|` over all `j` (`j = i` included; use
//!   `scratch[..n]` and `select_nth_unstable_by` of `core`); `m_i` into `scratch[n + i]`;
//!   `Sn = SN_NORMAL lomed_i m_i`. `data` is not changed.
//! - `qn`: the `k`-th smallest of the `n (n - 1) / 2` distances `|x_i - x_j|`, `i < j`, with
//!   `h = floor(n / 2) + 1` and `k = h (h - 1) / 2`; `Qn = QN_NORMAL` times it.
//! - The constants are the asymptotic normal consistency constants (`crate::SN_NORMAL`,
//!   `crate::QN_NORMAL`, generated). 0.1 has no small-sample correction factors (they come
//!   from simulations in the paper, which was not read).
//! - Results through `crate::error::value`.
//!
//! The `x` column: scipy `median_abs_deviation` (`scale=1.0` and `scale='normal'`). `Sn` and
//! `Qn` have no installed reference: their rows hold route O (sorts) checked by route S
//! (selection) of the generator only.

use crate::error::{Error, check_data, check_len, invalid, value};
use crate::float::Float;
use crate::order::median;

/// Finds the typical absolute distance from the median. Use it to measure spread with less influence from outliers.
/// The median absolute deviation: `median |x_i - median(x)|`.
///
/// Sorts `data` in place. Requires at least one finite value, a length exactly
/// countable in `T`, and at least `data.len()` elements in `scratch`.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `"data"` or short `"scratch"`,
/// checked in that order. Returns [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::scale::mad;
/// assert_eq!(mad(&mut [1.0_f64, 3.0, 5.0], &mut [0.0; 3]).unwrap(), 2.0);
/// ```
///
/// # See also
/// [`crate::mad_normal()`]; reading: [Median absolute deviation](https://en.wikipedia.org/wiki/Median_absolute_deviation).
///
/// # References
///
/// Method: `docs/methods/scale.md#mad`.
pub fn mad<T: Float>(data: &mut [T], scratch: &mut [T]) -> Result<T, Error> {
    check_data("data", data, 1)?;
    let n = data.len();
    check_len("scratch", scratch.len(), n)?;
    let center = median(data)?;
    let deviations = scratch.get_mut(..n).unwrap_or_default();
    for (slot, &x) in deviations.iter_mut().zip(data.iter()) {
        // More than half the deviations from a median are at most MAX.
        // Saturating larger distances preserves both middle order statistics
        // and lets median validate the scratch as finite data.
        *slot = (x - center).abs().min(T::MAX);
    }
    value(median(deviations)?)
}

/// Scales the median absolute deviation to match normal-distribution spread. Use it to compare robust spread with standard deviation.
/// The normal-consistent MAD: [`mad`] times [`crate::MAD_NORMAL`].
///
/// Sorts `data` in place. Requires at least one finite value, a length exactly
/// countable in `T`, and at least `data.len()` elements in `scratch`.
///
/// Number type: computes in `f64` and rounds once to `T` (decision D45): the
/// MAD is multiplied by the `f64` constant in `f64`, then converted to `T`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `"data"` or short `"scratch"`,
/// checked in that order. Returns [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::scale::mad_normal;
/// let result = mad_normal(&mut [1.0_f64, 3.0, 5.0], &mut [0.0; 3]).unwrap();
/// assert!((result - 2.0 * ricemath_descriptive_stats::MAD_NORMAL).abs() <= f64::EPSILON);
/// ```
///
/// # See also
/// [`crate::mad()`]; reading: [Median absolute deviation](https://en.wikipedia.org/wiki/Median_absolute_deviation).
///
/// # References
///
/// Method: `docs/methods/scale.md#mad_normal`.
pub fn mad_normal<T: Float>(data: &mut [T], scratch: &mut [T]) -> Result<T, Error> {
    let raw = mad(data, scratch)?;
    value(T::from_f64(raw.to_f64() * crate::MAD_NORMAL))
}

/// Estimates spread from typical distances between observations. Use it for a robust measure when outliers may distort variance.
/// `Sn = SN_NORMAL * lomed_i himed_j |x_i - x_j|`, including `j = i`.
///
/// The lower median selects the lower middle value for even lengths; the higher
/// median selects the upper. Uses the asymptotic constant, without small-sample
/// correction. Leaves `data` unchanged. Requires at least two finite values,
/// a length exactly countable in `T`, and `2 * data.len()` scratch elements.
///
/// Number type: computes in `f64` and rounds once to `T` (decision D45): the
/// selected distance is multiplied by the `f64` constant in `f64`, then
/// converted to `T`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `"data"` (including scratch-size
/// overflow) or short `"scratch"`, checked in that order.
/// Returns [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::scale::sn;
/// assert_eq!(sn(&[3.0_f64, 3.0], &mut [0.0; 4]).unwrap(), 0.0);
/// ```
///
/// # See also
/// [`crate::qn()`]; reading: [Robust measures of scale](https://en.wikipedia.org/wiki/Robust_measures_of_scale).
///
/// # References
///
/// Method: `docs/methods/scale.md#sn`.
/// - Rousseeuw, P. J. (1993), Alternatives to the Median Absolute Deviation; locator: missing; not read.
pub fn sn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error> {
    check_data("data", data, 2)?;
    let n = data.len();
    let need = n
        .checked_mul(2)
        .ok_or_else(|| invalid("data", "scratch length overflows"))?;
    check_len("scratch", scratch.len(), need)?;
    let (distances, medians) = scratch.get_mut(..need).unwrap_or_default().split_at_mut(n);
    for (&x, slot) in data.iter().zip(medians.iter_mut()) {
        for (distance, &y) in distances.iter_mut().zip(data) {
            *distance = (x - y).abs();
        }
        *slot = *distances.select_nth_unstable_by(n / 2, Float::total_cmp).1;
    }
    let selected = *medians
        .select_nth_unstable_by((n - 1) / 2, Float::total_cmp)
        .1;
    value(T::from_f64(selected.to_f64() * crate::SN_NORMAL))
}

/// Estimates spread from a lower portion of pairwise distances. Use it for a robust alternative to median absolute deviation.
/// `Qn = QN_NORMAL` times the `k`-th smallest pairwise distance `|x_i - x_j|`
/// for `i < j`, where `h = floor(n / 2) + 1` and `k = h * (h - 1) / 2`.
///
/// Uses the asymptotic constant, without small-sample correction. Leaves `data`
/// unchanged. Requires at least two finite values, a length exactly countable
/// in `T`, and `n * (n - 1) / 2` scratch elements.
///
/// Number type: computes in `f64` and rounds once to `T` (decision D45): the
/// selected distance is multiplied by the `f64` constant in `f64`, then
/// converted to `T`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `"data"` (including scratch-size
/// overflow) or short `"scratch"`, checked in that order.
/// Returns [`Error::NoValue`] for a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::scale::qn;
/// assert_eq!(qn(&[3.0_f64, 3.0], &mut [0.0; 1]).unwrap(), 0.0);
/// ```
///
/// # See also
/// [`crate::sn()`]; reading: [Robust measures of scale](https://en.wikipedia.org/wiki/Robust_measures_of_scale).
///
/// # References
///
/// Method: `docs/methods/scale.md#qn`.
/// - Rousseeuw, P. J. (1993), Alternatives to the Median Absolute Deviation; locator: missing; not read.
pub fn qn<T: Float>(data: &[T], scratch: &mut [T]) -> Result<T, Error> {
    check_data("data", data, 2)?;
    let n = data.len();
    let need = pair_count(n)?;
    check_len("scratch", scratch.len(), need)?;
    let distances = scratch.get_mut(..need).unwrap_or_default();
    let mut slots = distances.iter_mut();
    for (i, &x) in data.iter().enumerate() {
        for &y in data.get(i + 1..).unwrap_or_default() {
            if let Some(slot) = slots.next() {
                *slot = (x - y).abs();
            }
        }
    }
    let k = pair_count(n / 2 + 1)?;
    let selected = *distances.select_nth_unstable_by(k - 1, Float::total_cmp).1;
    value(T::from_f64(selected.to_f64() * crate::QN_NORMAL))
}

/// Counts unordered pairs, dividing before multiplication to avoid false overflow.
fn pair_count(n: usize) -> Result<usize, Error> {
    let (a, b) = if n % 2 == 0 {
        (n / 2, n - 1)
    } else {
        (n, (n - 1) / 2)
    };
    a.checked_mul(b)
        .ok_or_else(|| invalid("data", "pair count overflows"))
}

#[rustfmt::skip]
#[path = "generated/scale.rs"]
mod forms;
pub use forms::*;
