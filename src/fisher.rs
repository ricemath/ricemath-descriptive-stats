//! Fisher's exact test of a 2x2 contingency table.
//!
//! Status: planned. Row `FISHER-EXACT` writes this module and its test file
//! `tests/fisher.rs`, and sets `status: implemented` in `spec/fisher.yaml`. Nothing else is
//! in this file yet.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn fisher_exact<T: Float>(table: [[u64; 2]; 2], alternative: Alternative) -> Result<TestResult<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `fisher_exact` (`a1 .. a4` = `a, b, c, d` of the table `[[a, b], [c, d]]`, convert each
//! with `common::count`; `a5` the alternative, `common::alternative`; fields `statistic` and
//! `p_value`).
//!
//! Input: the total `N = a + b + c + d` (checked `u64` addition) must be below
//! `2^MANTISSA_DIGITS` (`crate::support::count_of`), else `InvalidInput "table"`.
//!
//! Method:
//! - Margins `r1 = a + b`, `r2 = c + d`, `c1 = a + c`. Under the null hypothesis the top
//!   left cell `A` is hypergeometric: `P(A = t) = C(r1, t) C(r2, c1 - t) / C(N, c1)` for
//!   `t` from `max(0, c1 - r2)` to `min(r1, c1)`.
//! - Less: `P(A <= a)`; greater: `P(A >= a)`; two-sided: the sum of `P(A = t)` over the
//!   tables with `P(A = t) <= P(A = a) (1 + 1e-7)` (the relative tolerance 1e-7 keeps tables
//!   of equal probability together when rounding separates them; it is the documented rule
//!   of this crate). Cap the result at 1.
//! - Suggested evaluation: the ratios `P(t + 1) / P(t) = (r1 - t) (c1 - t) / ((t + 1)
//!   (r2 - c1 + t + 1))` from the mode outward, with weights relative to the mode and the
//!   sum of all weights as the normalizer; a weight below the smallest normal value may
//!   stop the walk. `ln_gamma` sums are also correct within the bound. Each fixture
//!   `p_value` row has `scale = p (1 + sum of |ln Gamma|)` of the nine factorials (the
//!   condition of that product), `k = 64`; a p-value below the smallest normal value is not
//!   in the fixtures.
//! - Statistic: the sample odds ratio `(a d) / (b c)` in `T`: infinite when `b c = 0` and
//!   `a d > 0`; NaN when both products are 0 (as scipy). The fixtures hold only finite odds
//!   ratios; a route P test checks the infinite and the NaN case.
//! - An all-zero margin gives `p = 1`.
//!
//! The `x` column is scipy `fisher_exact`.
