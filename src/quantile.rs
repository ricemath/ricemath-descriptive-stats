//! Sample quantiles of the nine types of Hyndman and Fan, and the interquartile range.
//!
//! Row: `QUANTILES`. Spec: `spec/quantile.yaml`. Test file: `tests/quantile.rs`.
//!
//! Functions:
//!
//! ```text
//! pub fn quantile<T: Float>(data: &mut [T], p: T, kind: QuantileType) -> Result<T, Error>
//! pub fn quantile_sorted<T: Float>(sorted: &[T], p: T, kind: QuantileType) -> Result<T, Error>
//! pub fn iqr<T: Float>(data: &mut [T], kind: QuantileType) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1` = `p`, `a2` = the type number; `iqr`: `a1` = the type number; convert a type
//! number with `common::quantile_type`).
//!
//! Inputs, in this order: `data` (`crate::error::check_data("data", data, 1)`; for
//! `quantile_sorted` also `crate::error::check_sorted("data", sorted)`), then `p`
//! (`crate::error::check_probability("p", p)`). `quantile` and `iqr` then sort `data` in
//! place with `crate::order::sort_values` (say so in the doc) and call the sorted form.
//!
//! Method (the definitions are in the doc of `crate::QuantileType`). With `n` sorted values
//! `x(1) .. x(n)` (`x(k)` is `sorted[k - 1]`; `x(0) = x(1)`, `x(n + 1) = x(n)`):
//! `h = n p + m`, `j = floor(h)`, `g = h - j`, result `(1 - gamma) x(j) + gamma x(j + 1)`.
//!
//! - Types 1, 2, 3 jump at exact points, so `j` and "`g = 0`" must be exact for the binary
//!   value of `p` (design point C7 of `PLAN.md`): take `(j0, hi, lo) =
//!   crate::support::floor_product(n, p)` (`n` from `check_data`); `n p = j0 + hi + lo`
//!   exactly, and the fraction is 0 exactly when `hi` and `lo` are both 0. Type 3
//!   (`m = -1/2`): the fraction of `n p - 1/2` is 0 exactly when `hi = 1/2` and `lo = 0`;
//!   `j = j0` when `hi > 1/2`, or `hi = 1/2` and `lo >= 0`; else `j = j0 - 1` (do not
//!   compare the rounded sum `hi + lo`). Example: `p = 0.1` (binary value above 1/10),
//!   `n = 10`, type 1 gives `x(2)`; `p = 0.3` (below 3/10) gives `x(3)`.
//! - Types 4 to 9 are continuous in `h`: compute `h` in `T` (type 4 `n p`, 5 `n p + 1/2`,
//!   6 `(n + 1) p`, 7 `(n - 1) p + 1`, 8 `(n + 1/3) p + 1/3`, 9 `(n + 1/4) p + 3/8`),
//!   `j = h.floor()`, `g = h - j`; clamp `j` to `[0, n]` before the index.
//! - Interpolate as `x(j) + gamma (x(j + 1) - x(j))`; when that difference is not finite
//!   (data near the largest value), use `(1 - gamma) x(j) + gamma x(j + 1)`. `gamma = 0` or
//!   `1` returns the order statistic itself (no rounding).
//! - `iqr`: `Q(3/4) - Q(1/4)` of the same type (one sort). A result that is not finite:
//!   `crate::error::value` (`NoValue`).
//!
//! The `x` column is numpy `quantile(method=...)` (numpy names: type 1 `inverted_cdf`, 2
//! `averaged_inverted_cdf`, 3 `closest_observation`, 4 `interpolated_inverted_cdf`, 5
//! `hazen`, 6 `weibull`, 7 `linear`, 8 `median_unbiased`, 9 `normal_unbiased`). numpy forms
//! `n p` in float64, so it differs from the exact rule at the jump points; the generator
//! dropped those `x` values (fixture header).

use crate::error::{Error, check_data, check_probability, check_sorted, invalid, value};
use crate::float::Float;
use crate::order::sort_values;
use crate::support::{Sum, count_of, floor_product};
use crate::types::QuantileType;

/// Finds a value at a chosen fraction of the sample. Use it for percentiles when data need sorting.
/// The sample quantile `Q(p)` of the type `kind`; sorts `data` ascending in place.
///
/// `Q(p) = (1 - gamma) x(j) + gamma x(j + 1)` with `j = floor(n p + m)`, `g = n p + m - j`
/// and `x(k)` the `k`-th smallest of the `n` values; `m` and `gamma` are those of the type
/// (see [`QuantileType`]). Types 1 to 3 use the exact product `n p` of the binary value of
/// `p`. `data` needs at least 1 finite value and `p` is in `[0, 1]`. No scratch slice is
/// needed (scratch length 0). When an input is invalid, `data` is not changed.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for an empty slice, a value that is NaN or infinite, or
/// a length that is not exact in the type; `"p"` when `p` is not finite or not in `[0, 1]`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::QuantileType;
/// let mut v = [4.0_f64, 1.0, 3.0, 2.0];
/// let q = ricemath_descriptive_stats::quantile::quantile(&mut v, 0.5, QuantileType::Type7);
/// assert_eq!(q, Ok(2.5));
/// assert_eq!(v, [1.0, 2.0, 3.0, 4.0]);
/// ```
///
/// # See also
/// [`crate::quantile_sorted()`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
///
/// # References
///
/// Method: `docs/methods/quantile.md#quantile`.
/// - Hyndman, R. J. (1996), Sample Quantiles in Statistical Packages; locator: missing; not read.
pub fn quantile<T: Float>(data: &mut [T], p: T, kind: QuantileType) -> Result<T, Error> {
    check_data("data", data, 1)?;
    check_probability("p", p)?;
    sort_values(data)?;
    quantile_sorted(data, p, kind)
}

/// Finds a value at a chosen fraction of ordered data. Use it for repeated percentile queries after sorting once.
/// The sample quantile `Q(p)` of the type `kind` of data that are already sorted.
///
/// `Q(p) = (1 - gamma) x(j) + gamma x(j + 1)` as for [`quantile`]. `sorted` needs at least
/// 1 finite value in ascending order and `p` is in `[0, 1]`. The slice is not changed. No
/// scratch slice is needed (scratch length 0).
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for an empty slice, a value that is NaN or infinite, a
/// length that is not exact in the type, or values that are not sorted ascending; `"p"` when
/// `p` is not finite or not in `[0, 1]`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::QuantileType;
/// let v = [10.0_f64, 20.0, 30.0];
/// let q = ricemath_descriptive_stats::quantile::quantile_sorted(&v, 0.5, QuantileType::Type1);
/// assert_eq!(q, Ok(20.0));
/// ```
///
/// # See also
/// [`crate::sort_values()`]; reading: [Quantile](https://en.wikipedia.org/wiki/Quantile).
///
/// # References
///
/// Method: `docs/methods/quantile.md#quantile_sorted`.
/// - Hyndman, R. J. (1996), Sample Quantiles in Statistical Packages; locator: missing; not read.
pub fn quantile_sorted<T: Float>(sorted: &[T], p: T, kind: QuantileType) -> Result<T, Error> {
    let n = check_data("data", sorted, 1)?;
    check_sorted("data", sorted)?;
    check_probability("p", p)?;
    let (j, gamma) = position(n, p, kind);
    // `index_of` clamps `j` to `[0, n]`; `x(0) = x(1)` and `x(n + 1) = x(n)`.
    let j = index_of(j, sorted.len());
    let at = |i: usize| sorted.get(i).copied().unwrap_or(T::NAN);
    let lower = at(j.saturating_sub(1));
    let upper = at(j.min(sorted.len().saturating_sub(1)));
    Ok(interpolate(lower, upper, gamma))
}

/// Measures the gap between the upper and lower quartiles. Use it to describe the spread of the middle half of the data.
/// The interquartile range `Q(3/4) - Q(1/4)` of the type `kind`; sorts `data` ascending in
/// place (once).
///
/// `Q` is the quantile of [`quantile`]. `data` needs at least 1 finite value. No scratch
/// slice is needed (scratch length 0).
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for an empty slice, a value that is NaN or infinite, or
/// a length that is not exact in the type; [`Error::NoValue`] when the range is above the
/// largest value of the type.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::QuantileType;
/// let mut v = [5.0_f64, 1.0, 4.0, 2.0, 3.0];
/// let r = ricemath_descriptive_stats::quantile::iqr(&mut v, QuantileType::Type7);
/// assert_eq!(r, Ok(2.0));
/// ```
///
/// # See also
/// [`crate::mad()`]; reading: [Interquartile range](https://en.wikipedia.org/wiki/Interquartile_range).
///
/// # References
///
/// Method: `docs/methods/quantile.md#iqr`.
/// - Hyndman, R. J. (1996), Sample Quantiles in Statistical Packages; locator: missing; not read.
pub fn iqr<T: Float>(data: &mut [T], kind: QuantileType) -> Result<T, Error> {
    check_data("data", data, 1)?;
    sort_values(data)?;
    let quarter = T::HALF * T::HALF;
    let upper = quantile_sorted(data, T::ONE - quarter, kind)?;
    let lower = quantile_sorted(data, quarter, kind)?;
    value(upper - lower)
}

/// `(j, gamma)` for `n` values at `p`.
fn position<T: Float>(n: T, p: T, kind: QuantileType) -> (T, T) {
    let three = T::from_f64(3.0);
    let h = match kind {
        QuantileType::Type1 | QuantileType::Type2 | QuantileType::Type3 => {
            return jump_position(n, p, kind);
        }
        QuantileType::Type4 => n * p,
        QuantileType::Type5 => n * p + T::HALF,
        QuantileType::Type6 => (n + T::ONE) * p,
        QuantileType::Type7 => (n - T::ONE) * p + T::ONE,
        QuantileType::Type8 => (n + T::ONE / three) * p + T::ONE / three,
        QuantileType::Type9 => (n + T::from_f64(0.25)) * p + T::from_f64(0.375),
    };
    let j = h.floor();
    (j, h - j)
}

/// `(j, gamma)` of the types 1 to 3, from the exact product `n p`.
fn jump_position<T: Float>(n: T, p: T, kind: QuantileType) -> (T, T) {
    let (j0, hi, lo) = floor_product(n, p);
    let whole = hi == T::ZERO && lo == T::ZERO;
    match kind {
        QuantileType::Type1 => (j0, if whole { T::ZERO } else { T::ONE }),
        QuantileType::Type2 => (j0, if whole { T::HALF } else { T::ONE }),
        _ => {
            let at_half = hi == T::HALF;
            let j = if hi > T::HALF || (at_half && lo >= T::ZERO) {
                j0
            } else {
                j0 - T::ONE
            };
            let even = (j * T::HALF).floor() == j * T::HALF;
            let stay = at_half && lo == T::ZERO && even;
            (j, if stay { T::ZERO } else { T::ONE })
        }
    }
}

/// The largest index in `[0, n]` whose count is at most `j` (0 when `j` is below 0).
fn index_of<T: Float>(j: T, n: usize) -> usize {
    let (mut low, mut high) = (0, n);
    while low < high {
        let mid = high - (high - low) / 2;
        if count_of::<T>(mid).is_some_and(|c| c <= j) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

/// `(1 - gamma) a + gamma b`; `gamma` 0 or 1 gives `a` or `b` itself.
fn interpolate<T: Float>(a: T, b: T, gamma: T) -> T {
    if gamma == T::ZERO {
        return a;
    }
    if gamma == T::ONE {
        return b;
    }
    let step = b - a;
    if step.is_finite() {
        a + gamma * step
    } else {
        (T::ONE - gamma) * a + gamma * b
    }
}

/// Finds a cutoff using each observation's weight. Use it when observations contribute unequally and need sorting.
/// The inverted weighted CDF quantile; sorts `data` and matching `weights` in place.
///
/// Returns the first positive-weight value with cumulative weight at least `p W`.
/// The product comparison uses a fused residual; cumulative and total weights use
/// compensated sums. Zero weights are never selected, including at `p = 0` or `1`.
/// Sorting uses the IEEE total order, takes `O(n log n)` time and needs no scratch.
/// Invalid inputs leave both slices unchanged. See [`weighted_quantile_sorted`].
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"data"` for empty or nonfinite data or an inexact length;
/// `"weights"` for unequal lengths, negative or nonfinite weights, or a sum that is
/// nonpositive or nonfinite; `"p"` for a nonfinite probability or one outside `[0, 1]`.
///
/// # Example
///
/// ```
/// let (mut data, mut weights) = ([3.0_f64, 1.0, 2.0], [1.0, 1.0, 2.0]);
/// // Sorted weights 1, 2, 1: the cumulative weight 3 is the first at least 0.5 * 4.
/// let q = ricemath_descriptive_stats::quantile::weighted_quantile(&mut data, &mut weights, 0.5);
/// assert_eq!(q, Ok(2.0));
/// assert_eq!((data, weights), ([1.0, 2.0, 3.0], [1.0, 2.0, 1.0]));
/// ```
///
/// # See also
/// [`crate::weighted_quantile_sorted()`]; reading: [Weighted median](https://en.wikipedia.org/wiki/Weighted_median).
///
/// # References
///
/// Method: `docs/methods/quantile.md#weighted_quantile`.
pub fn weighted_quantile<T: Float>(data: &mut [T], weights: &mut [T], p: T) -> Result<T, Error> {
    check_data("data", data, 1)?;
    check_weights(data, weights)?;
    check_probability("p", p)?;
    for root in (0..data.len() / 2).rev() {
        sift_pairs(data, weights, root, data.len());
    }
    for end in (1..data.len()).rev() {
        data.swap(0, end);
        weights.swap(0, end);
        sift_pairs(data, weights, 0, end);
    }
    weighted_quantile_sorted(data, weights, p)
}

/// Finds a weighted cutoff in ordered data. Use it for repeated cutoff queries without sorting again.
/// The inverted weighted CDF quantile of ascending data, without changing the slices.
///
/// With total weight `W`, selects the smallest index `k` with positive weight and
/// cumulative weight `C_k >= p W`. The comparison uses `hi = p W` and the fused
/// residual `lo = fma(p, W, -hi)`: `C_k > hi` or `C_k == hi && lo <= 0`.
/// It is exact when the cumulative sum, total and product residual are exact in `T`.
/// Arbitrary real weights can round cumulative sums near a jump.
/// Takes linear time, allocates nothing and needs no scratch slice.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// Same as [`weighted_quantile`], with `"data"` also for data not sorted ascending.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::quantile::weighted_quantile_sorted;
/// // The cumulative weight 1 equals 0.5 * 2 exactly, so the first value is selected.
/// assert_eq!(weighted_quantile_sorted(&[1.0_f64, 2.0, 3.0], &[1.0, 0.0, 1.0], 0.5), Ok(1.0));
/// // A zero weight is never selected, also at `p = 1`.
/// assert_eq!(weighted_quantile_sorted(&[1.0_f64, 2.0, 3.0], &[1.0, 1.0, 0.0], 1.0), Ok(2.0));
/// ```
///
/// # See also
/// [`crate::weighted_quantile()`]; reading: [Weighted median](https://en.wikipedia.org/wiki/Weighted_median).
///
/// # References
///
/// Method: `docs/methods/quantile.md#weighted_quantile_sorted`.
pub fn weighted_quantile_sorted<T: Float>(sorted: &[T], weights: &[T], p: T) -> Result<T, Error> {
    check_data("data", sorted, 1)?;
    check_sorted("data", sorted)?;
    let total = check_weights(sorted, weights)?;
    check_probability("p", p)?;
    let hi = p * total;
    let lo = p.mul_add(total, -hi);
    let mut cumulative = Sum::new();
    let mut last = T::NAN;
    for (&x, &w) in sorted.iter().zip(weights) {
        cumulative.add(w);
        if w > T::ZERO {
            last = x;
            let c = cumulative.value();
            if c > hi || (c == hi && lo <= T::ZERO) {
                return Ok(x);
            }
        }
    }
    Ok(last)
}

/// Finds the middle value by cumulative weight. Use it for a typical value when observations contribute unequally.
/// The weighted median by the inverted CDF (`p = 1/2`); sorts both slices in place.
///
/// Uses [`weighted_quantile`], including its zero-weight rule, without averaging.
/// Needs no scratch slice and allocates nothing.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// Same data and weight errors as [`weighted_quantile`].
///
/// # Example
///
/// ```
/// let (mut data, mut weights) = ([3.0_f64, 1.0, 2.0], [1.0, 1.0, 2.0]);
/// let m = ricemath_descriptive_stats::quantile::weighted_median(&mut data, &mut weights);
/// assert_eq!(m, Ok(2.0));
/// ```
///
/// # See also
/// [`crate::weighted_quantile()`]; reading: [Weighted median](https://en.wikipedia.org/wiki/Weighted_median).
///
/// # References
///
/// Method: `docs/methods/quantile.md#weighted_median`.
pub fn weighted_median<T: Float>(data: &mut [T], weights: &mut [T]) -> Result<T, Error> {
    weighted_quantile(data, weights, T::HALF)
}

/// Validate the matching weights and their positive finite compensated total.
fn check_weights<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error> {
    if weights.len() != data.len() || weights.iter().any(|w| !w.is_finite() || *w < T::ZERO) {
        return Err(invalid(
            "weights",
            "must match data and be finite and nonnegative",
        ));
    }
    let mut sum = Sum::new();
    for &w in weights {
        sum.add(w);
    }
    let total = sum.value();
    if !total.is_finite() || total <= T::ZERO {
        return Err(invalid("weights", "sum must be positive and finite"));
    }
    Ok(total)
}

/// Restore a max heap over paired slices below `end`.
fn sift_pairs<T: Float>(data: &mut [T], weights: &mut [T], mut root: usize, end: usize) {
    let at = |values: &[T], i| values.get(i).copied().unwrap_or(T::NAN);
    while root < end / 2 {
        let mut child = 2 * root + 1;
        if child + 1 < end && at(data, child).total_cmp(&at(data, child + 1)).is_lt() {
            child += 1;
        }
        if !at(data, root).total_cmp(&at(data, child)).is_lt() {
            break;
        }
        data.swap(root, child);
        weights.swap(root, child);
        root = child;
    }
}

#[rustfmt::skip]
#[path = "generated/quantile.rs"]
mod forms;
pub use forms::*;
