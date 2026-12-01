//! The Wilcoxon signed-rank test of one sample of differences.
//!
//! Status: planned. Row `WILCOXON-SIGNED-RANK` writes this module and its test file
//! `tests/wilcoxon.rs`, and sets `status: implemented` in `spec/wilcoxon.yaml`. Nothing else
//! is in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn wilcoxon<T: Float>(data: &[T], zero: ZeroMethod, alternative: Alternative, method: Method, continuity: bool, scratch: &mut [T]) -> Result<TestResult<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `wilcoxon`
//! (`a1` zero rule, `a2` alternative, `a3` method, `a4` continuity: `common::zero`,
//! `common::alternative`, `common::method`, `common::flag`; fields `statistic` and
//! `p_value`).
//!
//! `data` holds the differences (for paired samples the caller forms `x_i - y_i`).
//! Inputs, in this order: `crate::error::check_data("data", data, 1)`, the scratch length
//! (`crate::error::check_len("scratch", ..)`: `n`; `Method::Exact`: also
//! `floor(r (r + 1) / 4) + 1` with `r` the count of ranked values below), then the rules of
//! the exact method (`InvalidInput "method"`): no zero among the ranked values, no tie among
//! the nonzero `|d|`, and `r < MANTISSA_DIGITS` (so every count is below `2^r`, exact).
//!
//! Method:
//! - Zero rule: `Wilcox` drops the zeros (`r` = the count of nonzero values; `r = 0`:
//!   `NoValue`); `Pratt` and `Zsplit` rank all `r = n` values.
//! - Ranks: copy the `|d|` of the ranked values into `scratch[..r]`, sort, and take each
//!   tie-averaged rank with `crate::support::sorted_rank`. Statistic `T+` = the sum of the
//!   ranks of the positive differences; `Zsplit` adds half of the ranks of the zeros. (scipy
//!   reports `min(T+, T-)` for the two-sided test; this crate reports `T+` always.)
//! - Exact (`r` values, no zero, no tie): the frequencies of `T+` for `t = 0 ..=
//!   floor(r (r + 1) / 4)` in `scratch` (reuse it after `T+`): start `c = [1, 0, ..]`; for
//!   `i = 1 ..= r`, descending `k`: `c[k] += c[k - i]` (the product of `(1 + q^i)`). The
//!   total is `2^r`; use the symmetry `P(T >= t) = P(T <= r (r + 1) / 2 - t)`. Less:
//!   `P(T <= t)`; greater: `P(T >= t)`; two-sided `min(1, 2 min(..))`. `continuity` has no
//!   effect.
//! - Asymptotic: `Wilcox` and `Zsplit`: `mu = r (r + 1) / 4`, `sigma^2 = r (r + 1) (2 r + 1)
//!   / 24 - T / 48` with `T = crate::support::tie_sum` of the sorted `|d|` (zeros included
//!   for `Zsplit`). `Pratt` (`n0` zeros): `mu = (n (n + 1) - n0 (n0 + 1)) / 4`,
//!   `sigma^2 = (n (n + 1) (2 n + 1) - n0 (n0 + 1) (2 n0 + 1)) / 24 - T / 48` with `T` the
//!   tie sum of the nonzero `|d|` only. `sigma = 0`: `NoValue`. Then `z` and `p` as in the
//!   module doc of `crate::mann_whitney` (`c = 1/2` when `continuity`).
//! - `TestResult { statistic: T+, p_value }`.
//!
//! The `x` column is scipy `wilcoxon` (`zero_method`, `correction`, `alternative`,
//! `method`); its statistic only for the one-sided tests.
