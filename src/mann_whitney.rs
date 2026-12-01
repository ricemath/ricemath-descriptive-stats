//! The Mann-Whitney U test (Wilcoxon rank-sum test) of two independent samples.
//!
//! Status: planned. Row `MANN-WHITNEY` writes this module and its test file
//! `tests/mann_whitney.rs`, and sets `status: implemented` in `spec/mann_whitney.yaml`.
//! Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn mann_whitney<T: Float>(x: &[T], y: &[T], alternative: Alternative, method: Method, continuity: bool, scratch: &mut [T]) -> Result<TestResult<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `mann_whitney` (`a1` alternative, `a2` method, `a3` continuity: `common::alternative`,
//! `common::method`, `common::flag`; fields `statistic` and `p_value`).
//!
//! Inputs, in this order: `crate::error::check_data("x", x, 1)`, `check_data("y", y, 1)`
//! (`m = x.len()`, `n = y.len()`, `N = m + n`, exact counts), the scratch length
//! (`crate::error::check_len("scratch", ..)`: `N`; `Method::Exact`: also
//! `floor(m n / 2) + 1`), then the rules of the exact method (`InvalidInput "method"`): no
//! tie in the pooled data, and `C(N, m) <= 2^(MANTISSA_DIGITS - 2)` (compute `C(n + i, i)`
//! for `i = 1 ..= m` in `u128` with checked arithmetic and stop above the limit).
//!
//! Method:
//! - Statistic: `U = R_x - m (m + 1) / 2`, `R_x` the sum of the tie-averaged ranks of `x` in
//!   the pooled sample. Copy `x` and `y` into `scratch[..N]`, sort it
//!   (`sort_unstable_by(Float::total_cmp)`), and get each rank with
//!   `crate::support::sorted_rank`. `U` is exact (half integers).
//! - Exact (no ties): the frequencies `c[u]` of `U` under the null hypothesis for
//!   `u = 0 ..= floor(m n / 2)` in `scratch` (reuse it after `U`): start `c = [1, 0, ..]`;
//!   for `i = 1 ..= m`: multiply by `(1 - q^(n + i))` (descending `k`:
//!   `c[k] -= c[k - n - i]`), then divide by `(1 - q^i)` (ascending `k`: `c[k] += c[k - i]`).
//!   All values are whole numbers below `2^(MANTISSA_DIGITS - 1)`, so the steps are exact.
//!   `P(U <= u)` is the sum of `c[0 ..= u]` over `C(N, m)`; use the symmetry
//!   `P(U >= u) = P(U <= m n - u)`. Less: `P(U <= u)`; greater: `P(U >= u)`; two-sided:
//!   `min(1, 2 min(P(U <= u), P(U >= u)))`. `continuity` has no effect.
//! - Asymptotic: `mu = m n / 2`, `sigma^2 = m n / 12 (N + 1 - T / (N (N - 1)))` with
//!   `T = crate::support::tie_sum` of the sorted pooled data; `sigma = 0`: `NoValue`.
//!   `c = 1/2` when `continuity`, else 0. Less: `z = (U - mu + c) / sigma`, `p = Phi(z) =
//!   normal_sf(-z)`; greater: `z = (U - mu - c) / sigma`, `p = normal_sf(z)`; two-sided:
//!   `z = (|U - mu| - c) / sigma`, `p = min(1, 2 normal_sf(z))`
//!   (`crate::support::normal_sf`).
//! - `TestResult { statistic: U, p_value }`.
//!
//! The `x` column is scipy `mannwhitneyu` (it reports the `U` of the first sample).
