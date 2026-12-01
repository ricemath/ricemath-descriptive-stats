//! Sample quantiles of the nine types of Hyndman and Fan, and the interquartile range.
//!
//! Status: planned. Row `QUANTILES` writes this module and its test file
//! `tests/quantile.rs`, and sets `status: implemented` in `spec/quantile.yaml`. Nothing else
//! is in this file yet.
//!
//! Functions to write (keep each signature exactly):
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
