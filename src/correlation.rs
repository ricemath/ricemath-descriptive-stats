//! Correlation coefficients: Pearson's r, Spearman's rho and Kendall's tau-b (coefficients
//! only; the p-values need the t distribution and come in 0.2).
//!
//! Status: planned. Row `CORRELATION` writes this module and its test file
//! `tests/correlation.rs`, and sets `status: implemented` in `spec/correlation.yaml`.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn pearson<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
//! pub fn spearman<T: Float>(x: &[T], y: &[T], scratch: &mut [T]) -> Result<T, Error>
//! pub fn kendall_tau_b<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (the two slices of the row; give `spearman` a scratch of `3 n`).
//!
//! Inputs, in this order: `crate::error::check_data("x", x, 2)`; `y.len() == x.len()`, else
//! `InvalidInput "y"`; `check_data("y", y, 2)`; `spearman`:
//! `crate::error::check_len("scratch", scratch.len(), 3 n)`; `kendall_tau_b`: the pair count
//! `n (n - 1) / 2` exact (`crate::support::count_of`), else `InvalidInput "x"`.
//!
//! Method:
//! - `pearson`: the corrected two-pass means (as `crate::moments`; sums through
//!   `crate::support::Sum`), `sxy = sum dx dy`, `sxx = sum dx^2`, `syy = sum dy^2`;
//!   `sxx = 0` or `syy = 0`: `NoValue`. `r = sxy / (sqrt(sxx) sqrt(syy))` (no product
//!   `sxx syy`, which can overflow), clamped to `[-1, 1]`.
//! - `spearman`: Pearson's r of the tie-averaged ranks. Sorted copy of `x` in
//!   `scratch[..n]`, its ranks (`crate::support::sorted_rank`) into `scratch[n..2 n]`; the
//!   same for `y` into `scratch[2 n..3 n]` (reuse `scratch[..n]` for the sorted copy); then
//!   the Pearson sums of the two rank slices.
//! - `kendall_tau_b`: over all pairs `i < j` (`O(n^2)`, no scratch; a merge-sort form is 0.2
//!   work): `nc` (concordant), `nd` (discordant), `n1` pairs tied in `x`, `n2` pairs tied in
//!   `y`, `n0 = n (n - 1) / 2`; `tau_b = (nc - nd) / sqrt((n0 - n1) (n0 - n2))`, with the two
//!   factors as separate square roots; a zero factor: `NoValue`. Counts as floats.
//! - Results through `crate::error::value`.
//!
//! The `x` column: scipy `pearsonr`, `spearmanr`, `kendalltau` (`variant='b'`).
