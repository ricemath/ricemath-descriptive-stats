# Expansion note: data with limits (Rust, module `censored`)

Source: none read. The equations come from the definitions in the task text; the methods
(product-limit estimate, Greenwood variance, log-rank test, Gehan test, generalized Kendall
statistic) are cited by name with `read: none` and `locator: missing`. No fitted constant is
typed. The one number that is not a definition, the normal quantile in
`kaplan_meier_interval`, is found by bisection on the normal tail (`erfc` of `libm`).

All functions assume that the censoring does not depend on the true value (module doc).
Data are values plus a flag slice `detected` (`true` measured, `false` limit); `Censoring::Right`
means lower limits, `Censoring::Left` upper limits; `Left` is the reflection of `Right`.

## New signatures (later tasks for other languages read these)

All are generic over `T: Float` (`f32`, `f64`). Re-exported at the crate root with the two enums.

```text
pub enum Censoring { Right, Left }
pub enum CensoredWeight { Logrank, Gehan }
pub struct KaplanMeier<T> { steps: usize, below_first: T, below_first_variance: T }
pub struct KaplanMeierMean<T> { mean: T, variance: T, restricted: bool }
pub struct CensoredInterval<T> { low: T, high: T }
pub struct LogrankResult<T> { score: T, variance: T, statistic: T, p_value: T }
pub struct CensoredKendall<T> { tau: T, score: T, variance: T, statistic: T, p_value: T }

pub fn kaplan_meier<T: Float>(values: &[T], detected: &[bool], censoring: Censoring, order: &mut [usize], out_values: &mut [T], out_cdf: &mut [T], out_variance: &mut [T]) -> Result<KaplanMeier<T>, Error>
pub fn kaplan_meier_at<T: Float>(t: T, steps_values: &[T], steps_cdf: &[T], below_first: T) -> Result<T, Error>
pub fn kaplan_meier_quantile<T: Float>(p: T, steps_values: &[T], steps_cdf: &[T], below_first: T) -> Result<T, Error>
pub fn kaplan_meier_mean<T: Float>(values: &[T], detected: &[bool], censoring: Censoring, order: &mut [usize]) -> Result<KaplanMeierMean<T>, Error>
pub fn kaplan_meier_interval<T: Float>(cdf: T, variance: T, censoring: Censoring, level: T) -> Result<CensoredInterval<T>, Error>
pub fn logrank_test<T: Float>(x: &[T], x_detected: &[bool], y: &[T], y_detected: &[bool], censoring: Censoring, weight: CensoredWeight, alternative: Alternative, order: &mut [usize]) -> Result<LogrankResult<T>, Error>
pub fn generalized_kendall<T: Float>(x: &[T], x_detected: &[bool], x_censoring: Censoring, y: &[T], y_detected: &[bool], y_censoring: Censoring, alternative: Alternative) -> Result<CensoredKendall<T>, Error>
```

The result structs are additions to the task list (the task names their fields). `order` needs
`values.len()` entries (`logrank_test`: `x.len() + y.len()`); the outputs of `kaplan_meier`
need as many entries as there are distinct measured values.

## Errors

`InvalidInput` names the argument: `values`, `detected`, `order`, `out_values`, `out_cdf`,
`out_variance`, `t`, `steps_values`, `steps_cdf`, `below_first`, `p`, `cdf`, `variance`,
`level`, `x`, `y`, `x_detected`, `y_detected`. `NoValue`: no measured value (a, d, f, g), a
quantile among the limits (c), `P = 0` or `P = 1` (e), `V = 0` (f), `A2 = 0`, `B2 = 0` or a
variance of 0 (g).

## Measured accuracy

`tests/censored.rs` replays `tests/fixtures/censored.tsv` (`tools/oracle/gen_censored.py`,
exact fractions and mpmath; it shares no code with the crate). Tolerance: relative 1e-13 for
the estimate, variances, scores and statistic; 1e-12 for p-values and interval ends. The
variance of the log-rank score is checked against the enumeration of all divisions of each
risk set, and `Var(S)` and the mean of `S` of the Kendall function against all `N!` pairings
(`N = 6`, ties and limits in both variables). The tests also check the reflection rules, the
exchange of samples, the shift of the data, the Gehan score `m n - 2 U` without limits and
`tau = kendall_tau_b` without limits.

## Left out, with the reason

- Versions with uncertainties (`_u`, `_propagate`) and `_f32` twins: the crate has no `_u` or
  `_propagate` function in `src/` today, and `f32` is served by the generic `T`. The variance
  outputs of the estimators are themselves the first-order rule; a propagation of input
  uncertainty through a rank-based estimate has no useful first-order rule. No
  `docs/uncertainty-scope.md` exists in this checkout, so the reason is written here.
- Nothing from the work list is missing.
- `kaplan_meier_mean` forms the tail sums of the variance as `T - (partial sum)`; this loses
  relative accuracy for a variance that is much smaller than the squared mean times epsilon.
- The C library, Go, Python and the other languages: later tasks (the pages list these
  functions in `Not in this language:`).

## Languages

Have the functions for data with limits now: C (`rm_stats_` exports for `double` and an `_f32` twin; a flag array is `uint8_t` with values 0 or 1, another value is an invalid input named by its argument), C#, Java, Python (the ctypes module; the pyo3 module takes the same functions from it) and R (`rm_` functions, `single = TRUE` for the `float` twin) and Perl (`Math::RiceMath::Stats`, `_f32` twin). Fortran (records for the results; the pooled-sample work arrays are passed by the caller) and COBOL (a direct `CALL STATIC` of the export) have all of them too. Not yet in MATLAB and Octave, the Excel XLL: later tasks.

Also: Go (`go/censored.go`) and WebAssembly with JavaScript (`wasm/src/more.rs`, `wasm/js/stats.js`) have all the functions of this note. the Excel add-in (`excel/src/functions.ts`, ids `STATS.*`) has them as well. Ada does not have them yet.

The Excel XLL (`excel-xll/`) has all the functions of this note that `docs/excel.md` lists (`STATS.*`, names and arguments as in the guide). A range of flags must have the length of its values; a flag other than 0 or 1 is `#NUM!`. `STATS.KAPLAN_MEIER` returns a block of three columns: the first row has `steps`, `below_first` and its variance, then one row per step.
