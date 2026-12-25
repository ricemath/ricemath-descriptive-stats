# Expansion note: categorical tests (Rust, module `categorical`)

Sources: the NIST/SEMATECH e-Handbook, section 1.3.5.15 "Chi-Square Goodness-of-Fit Test",
https://www.itl.nist.gov/div898/handbook/eda/section3/eda35f.htm, `read: via` the task text
`STATS-CATEGORICAL-TESTS-RS` (read on 2026-12-24 as quoted there; locator as quoted). It gives
`df = k - c`, with `c` the number of estimated parameters plus 1. The generator also confirms the
t, chi-square and F tail identities against handbook values quoted in the task text (t 0.975 with
326 df = 1.9673; chi-square 0.95 with 9 df = 16.919; F 0.95 with (9, 90) df = 1.9855 and with
(2, 12) df = 3.89; F upper tail at 9.59 with (2, 12) df = 0.00325), `read: via` the task text. The
handbook prints 1.9855 where the value is 1.98559...; the check allows the last printed digit.

Marked "not read from a source" (definitions in common use; no text was read for them): the Pearson
statistic for a table, the Yates correction, G, Cramer's V, phi and McNemar (both forms). The
chi-square tail by the incomplete gamma function, and the binomial tail by the incomplete beta
function, are derived from their definitions; the generator uses mpmath for the reference values.

## New signatures (later tasks for other languages read these)

All are generic over `T: Float` (`f32`, `f64`). Tables are row-major `&[u64]`. Statistics, `df` and
p-values have no unit.

```text
pub struct CategoricalTest<T> { statistic: T, df: T, p_value: T, min_expected: T }
pub fn chi_square_gof<T: Float>(observed: &[u64], expected: &[T], estimated_parameters: usize) -> Result<CategoricalTest<T>, Error>
pub fn chi_square_gof_uniform<T: Float>(observed: &[u64]) -> Result<CategoricalTest<T>, Error>
pub fn chi_square_independence<T: Float>(table: &[u64], rows: usize, cols: usize, yates: bool) -> Result<CategoricalTest<T>, Error>
pub fn expected_counts<T: Float>(table: &[u64], rows: usize, cols: usize, out: &mut [T]) -> Result<(), Error>
pub fn g_test_gof<T: Float>(observed: &[u64], expected: &[T], estimated_parameters: usize) -> Result<CategoricalTest<T>, Error>
pub fn g_test_independence<T: Float>(table: &[u64], rows: usize, cols: usize) -> Result<CategoricalTest<T>, Error>
pub fn cramers_v<T: Float>(table: &[u64], rows: usize, cols: usize) -> Result<T, Error>
pub fn phi_coefficient<T: Float>(a: u64, b: u64, c: u64, d: u64) -> Result<T, Error>
pub fn mcnemar<T: Float>(b: u64, c: u64, exact: bool) -> Result<TestResult<T>, Error>
```

`CategoricalTest` is an addition to the task list: it carries the four values of the task.
`mcnemar` returns `TestResult`: the statistic is `(b - c)^2 / (b + c)`, or `min(b, c)` when `exact`.
Counts are `u64`, as in `fisher_exact`; a negative count cannot be given. No work memory is needed
except `out` of `expected_counts` (`rows * cols` values). All nine are re-exported at the crate root.

## Method notes

- `O - E` is formed from exact integers: `d = O N - r c` in `u128`, so `O - E = d / N`. An
  independent table gives `chi2 = 0` and `p = 1` exactly.
- G is summed as `O (ln(1 + x) - x) + (O - E)^2 / E`, `x = (O - E) / E`, with a series for small
  `x`; for `chi_square_gof`-style input the sum of `O - E` is added back.
- McNemar exact: `p = min(1, 2 P(X <= min(b, c)))`. For `b + c <= 1000` the binomial coefficients
  are summed in a 1088-bit integer on the stack and converted once; beyond that
  `I_(1/2)(n - m, m + 1)` from the incomplete beta function of `regression` (now `pub(crate)`; its
  results are unchanged).

## Measured accuracy

`tests/categorical.rs` against `tests/fixtures/categorical.tsv` (generator
`tools/oracle/gen_categorical.py`, 184 rows: tables 2 x 2 to 6 x 8, a zero cell, counts near 1e9,
exact independence, goodness of fit with 0 and 1 estimated parameter, McNemar up to
`b + c = 1500`): statistics within 1e-12 relative, p-values within 1e-10 relative. Properties:
transpose symmetry, McNemar exact `(0, n)` gives `2^(1 - n)`, G and chi-square within 5 % for large
`E`.

## Left out

- No `_u` (uncertainty) form: a count test has no first-order rule that data uncertainty can feed.
- No separate `_f32` function: every function is generic, so `T = f32` is the single-precision form
  (a smoke test checks it).
- No Go, C or other language port: later tasks. `go/wilcoxon_test.go` lists its Rust modules and
  does not list `categorical`, so no `rustOnlyForNow` entry was needed.
- No Student t, F or other tail function is public: the task asks only for the chi-square and
  binomial tails, which are crate-private.

## Language bindings (note of the C-bindings task)

These functions, and `p_adjust` and `reject` of `p-value-adjustments-rs.md`, are now in the C library (`capi/`, `double` and `float`), in Python (ctypes, `python/pyrmathstats/_counts.py`), in C# (`csharp/src/Counts.g.cs`), in Java (`Stats.java`) and in Perl (`Math::RiceMath::Stats::Counts`). Every other language folder lists them under "Not in this language". A later task binds them one language at a time.

Go (`go/categorical.go`, `go/p_adjust.go`) and Ada (`Categorical` and `P_Adjust` packages) have the same functions now. JavaScript (`wasm/`, numbers 79 to 89 of the module) has them too. The Excel add-in does not have them yet.
