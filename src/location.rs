//! Robust location: the trimmed mean, the winsorized mean and the Hodges-Lehmann estimator.
//! (The median is in `crate::order`.)
//!
//! Status: planned. Row `ROBUST-LOCATION` writes this module and its test file
//! `tests/location.rs`, and sets `status: implemented` in `spec/location.yaml`. Nothing else
//! is in this file yet.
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
