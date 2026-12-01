//! Robust scale: the median absolute deviation (raw and normal-consistent), and the
//! estimators `Sn` and `Qn` of Rousseeuw and Croux by their plain definitions.
//! (The interquartile range is in `crate::quantile`.)
//!
//! Status: planned. Row `ROBUST-SCALE` writes this module and its test file
//! `tests/scale.rs`, and sets `status: implemented` in `spec/scale.yaml`. Nothing else is in
//! this file yet.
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
//! - `mad_normal`: `mad` times `T::from_f64(crate::MAD_NORMAL)` (the generated constant
//!   `1 / Phi^-1(3/4)`; never type it).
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
