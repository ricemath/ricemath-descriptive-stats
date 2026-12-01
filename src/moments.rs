//! Moments: the mean, the variance, the skewness and the excess kurtosis (biased and
//! bias-corrected), and the weighted mean and variance.
//!
//! Status: planned. Row `MOMENTS` writes this module and its test file `tests/moments.rs`,
//! and sets `status: implemented` in `spec/moments.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn mean<T: Float>(data: &[T]) -> Result<T, Error>
//! pub fn variance<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>
//! pub fn skewness<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>
//! pub fn kurtosis<T: Float>(data: &[T], bias: Bias) -> Result<T, Error>
//! pub fn weighted_mean<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error>
//! pub fn weighted_variance<T: Float>(data: &[T], weights: &[T]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (`a1` = the bias code, `common::bias`; the weighted functions: the second slice of
//! the row is `weights`).
//!
//! Inputs: `crate::error::check_data("data", data, need)` with `need` 1, except
//! `Bias::Corrected`: 2 (variance), 3 (skewness), 4 (kurtosis). Weights, in this order:
//! the same length as `data`, each weight finite and at least 0, the sum greater than 0;
//! else `InvalidInput "weights"`.
//!
//! Method (design point C6 of `PLAN.md`; every sum through `crate::support::Sum`):
//! 1. Mean, corrected two-pass: `m0 = sum x / n`, `m = m0 + sum (x - m0) / n`.
//! 2. When every value equals the first: variance 0, skewness and kurtosis `NoValue`
//!    ("zero variance"). Test this first: a rounded mean must not make a false spread.
//! 3. Variance: `d = x - m`, `ss = sum d^2 - (sum d)^2 / n`; `ss / n` (Biased) or
//!    `ss / (n - 1)` (Corrected). The one-pass form `sum x^2 - n m^2` fails the fixture rows
//!    of the sample `offset` (values near 1e8).
//! 4. Skewness and kurtosis: divide each `d` by `s = max |d|` first (`u = d / s`), so that
//!    `d^3` and `d^4` cannot overflow or underflow (samples `big` near 1e200 and `tiny` near
//!    1e-200 have finite values); `m_k = sum u^k / n`. Biased: `g1 = m3 / m2^(3/2)`,
//!    `g2 = m4 / m2^2 - 3`. Corrected: `G1 = g1 sqrt(n (n - 1)) / (n - 2)`,
//!    `G2 = ((n + 1) g2 + 6) (n - 1) / ((n - 2) (n - 3))` (scipy `bias=False`).
//! 5. Weighted: `W = sum w`, `m0 = sum w x / W`, `m = m0 + sum w (x - m0) / W`; variance
//!    `sum w (x - m)^2 / W` (the biased form; it does not depend on the meaning of the
//!    weights). Zero weights are permitted.
//! 6. Each result through `crate::error::value` (a variance above the largest value of the
//!    type is `NoValue`).
//!
//! Counts are carried as floats (`n` from `check_data`; no `as` cast).
