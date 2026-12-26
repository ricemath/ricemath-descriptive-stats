# Expansion note: t tests (Rust, module `t_tests`)

Sources: the NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.3 "Two-Sample t-Test for
Equal Means", https://www.itl.nist.gov/div898/handbook/eda/section3/eda353.htm. Its equations (Welch and
pooled) and the example AUTO83B come from the task text, which read them on 2026-12-24 (`read: via`, the
task as the way). The one-sample form, Cohen's d and Hedges' g are definitions in common use. They are
derived or not read from a source: say so when you cite them. The identities that link the Student t,
chi-square and F tails to the regularized incomplete beta and gamma functions are derived and were not read;
`tools/oracle/gen_t_tests.py` checks them first against the handbook values (t 0.975 with 326 df = 1.9673;
chi-square 0.95 with 9 df = 16.919; F 0.95 with (9, 90) df = 1.9855 and with (2, 12) df = 3.89; the upper
tail of F = 9.59 with (2, 12) df = 0.00325). No source code of another library was read.

## New signatures (later tasks for other languages read these)

All are generic over `T: Float` (`f32`, `f64`). Nothing is allocated.

```text
pub enum Variances { Pooled, Welch }
pub struct TTestResult<T> { statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high }
pub fn t_test_one_sample<T: Float>(x: &[T], mu0: T, confidence: T) -> Result<TTestResult<T>, Error>
pub fn t_test_two_sample<T: Float>(x: &[T], y: &[T], variances: Variances, confidence: T) -> Result<TTestResult<T>, Error>
pub fn t_test_paired<T: Float>(x: &[T], y: &[T], confidence: T) -> Result<TTestResult<T>, Error>
pub fn t_test_one_sample_from_summary<T: Float>(mean: T, sd: T, n: usize, mu0: T, confidence: T) -> Result<TTestResult<T>, Error>
pub fn t_test_two_sample_from_summary<T: Float>(mean1: T, sd1: T, n1: usize, mean2: T, sd2: T, n2: usize, variances: Variances, confidence: T) -> Result<TTestResult<T>, Error>
pub fn cohen_d<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
pub fn hedges_g<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
```

`Variances` and `TTestResult` are types in `crate::t_tests`, re-exported at the crate root with the
functions. `TTestResult` is generic, so it has no `Default`; `df` is a float. The estimate is the mean, or
`mean(x) - mean(y)`. Errors: `InvalidInput` named `x`, `y`, `mean`, `sd`, `n`, `mu0`, `mean1`, `sd1`, `n1`,
`mean2`, `sd2`, `n2` or `confidence`; `NoValue` when every group has zero variance.

## Drafts in `docs/sverif/`

`docs/sverif/expansion.md` names `t_test_welch(x, y)` and `t_test_one(x, mu)` (candidate 16). They stand for
`t_test_two_sample(x, y, Variances::Welch, confidence)` and `t_test_one_sample(x, mu0, confidence)`. There is
no draft spec of them in `docs/sverif/proposed/` and the crate has a `spec/` folder, so no draft moved. The
names of this task are used.

## Tail probabilities

The Student t tail is the private function of `src/regression.rs` (regularized incomplete beta by a
continued fraction), reused for non-integer degrees of freedom; its quantile function was made
crate-visible (no change of result). `p_greater = F_t(-t)`: for `t > 0` the tail is computed directly with no
subtraction from 1; for `t < 0` the other side is the complement of the direct tail.

## Measured accuracy

`tests/t_tests.rs` replays 258 oracle rows (`tests/data/t_tests.tsv`; mpmath at 50 digits, sizes 2 to 200,
equal and unequal, differences of 0 to about 40 standard errors, Welch df near 1 and large, confidence
0.5 to 0.99): statistic and df within 1e-12 relative, p-values within 1e-10 relative (the smallest p is far
below 1e-50), interval ends within 1e-10 of `|estimate| + half width`. NIST AUTO83B from the summary
numbers: pooled sp = 6.3426, T = -12.62059 to 1e-5 relative (the inputs are rounded), df = 326, critical
value 1.9673; computed from the same numbers: pooled T = -12.62058500, Welch T = -12.946267565658848 with
df = 136.8749900936937, both to 1e-9.

## Left out, with the reason

- No `_u` or `_propagate` forms: the result holds the standard error and the interval already.
- No `_f32` twin: the functions are generic over `f32` and `f64`, as the other tests of the crate.
- No route X (scipy) rows: the oracle is mpmath and exact fractions only.
- No one-sided confidence bounds and no `alternative` argument: the three p-values are in the result.
- C, Go, Python, R, WebAssembly and the other languages: later tasks (the pages list the names under
  `Not in this language:`).

## Languages that have these functions now

Go, JavaScript and TypeScript, the Excel add-in (Office add-in only), Ada, C (`rm_stats_*`), Python, C#, Java and R have all of them. MATLAB and Octave have the t tests and effect sizes. The pages of Perl, Fortran, COBOL still list the names under `Not in this language:`; a later task adds them.
