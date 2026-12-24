# Linear regression (Rust): signatures for the later language tasks

Module `ricemath_descriptive_stats::regression` (`src/regression.rs`). Not re-exported at the crate
root. Float types `f32` and `f64` (`T: Float`), `no_std`, no allocation: the caller gives the work
memory. Error type `Error`. Units: `y` units for intercepts, bands and the residual standard
deviation; `y` per `x` for a slope; no unit for `r_squared`, `t_slope`, `p_slope`.

## Result types (all `Clone, Copy, Debug, PartialEq`, public fields)

- `LineFit<T> { slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df }`
- `OriginFit<T> { slope, slope_se, r_squared, residual_sd, t_slope, p_slope, df }`
- `Band<T> { estimate, conf_lower, conf_upper, pred_lower, pred_upper }`
- `FitSummary<T> { r_squared, residual_sd, df }`
- `TheilSen<T> { slope, intercept, slope_lower, slope_upper }`

## Signatures

```rust
pub fn linear_fit<T: Float>(x: &[T], y: &[T]) -> Result<LineFit<T>, Error>
pub fn linear_fit_weighted<T: Float>(x: &[T], y: &[T], weights: &[T]) -> Result<LineFit<T>, Error>
pub fn linear_fit_origin<T: Float>(x: &[T], y: &[T]) -> Result<OriginFit<T>, Error>
pub fn linear_band<T: Float>(x: &[T], y: &[T], at: T, level: T) -> Result<Band<T>, Error>
pub fn fit_work_len(n: usize, p: usize) -> usize                  // n p + n + 3 p
pub fn poly_fit<T: Float>(x: &[T], y: &[T], degree: usize, center: T,
    work: &mut [T], coef: &mut [T], se: &mut [T]) -> Result<FitSummary<T>, Error>
pub fn multi_fit<T: Float>(design: &[T], columns: usize, y: &[T],
    work: &mut [T], coef: &mut [T], se: &mut [T]) -> Result<FitSummary<T>, Error>
pub fn theil_sen_work_len(n: usize) -> usize                      // max(n (n - 1) / 2, n)
pub fn theil_sen<T: Float>(x: &[T], y: &[T], level: T, work: &mut [T]) -> Result<TheilSen<T>, Error>
```

`design` is row-major (`n` rows, `columns` columns). Polynomial coefficients are in ascending powers
of `x - center`. `theil_sen` slope range: sorted pair slopes at 0-based positions `lo` and `N - 1 - lo`,
`lo = floor((N - C) / 2)` (at least 0), `C = z sqrt(n (n - 1) (2 n + 5) / 18)`.

## Errors

`InvalidInput { name }` with `name` one of `x`, `y`, `weights`, `at`, `level`, `center`, `design`,
`work`, `coef`, `se`; `NoValue` for a constant `y` (no `r_squared`), a rank-deficient design or a
result that is not finite. Fewer than 3 points (2 for the origin line and Theil-Sen), or fewer than
`degree + 2` points, is `InvalidInput`. An exact fit gives `t_slope = inf` and `p_slope = 0`.

## Measured accuracy

Replay of `tests/data/regression.tsv` (exact rational least squares; mpmath at 60 digits for t tails
and the normal quantile; generator `tools/oracle/gen_regression.py`) passes in `f64` and `f32` with
`|y - o| <= k eps scale`, `k` 4 to 128 per quantity, `scale = |o| K` where `K = 1 + |y| / |residual|`
(times the condition number of the column-normalised design for QR rows). Cases: years as `x`
(2000 to 2019, 1990 to 2014), a nearly collinear design (third column within 2/4096 of the second),
zero weights, level 0.5 to 0.99, points below, inside and above the `x` range, tied `x` for Theil-Sen.
The Student t tail uses the incomplete beta continued fraction; its relative error grows with
`df ln df` (checked to `df` 198).

## Languages

C has every function above as `rm_stats_linear_fit`, `rm_stats_linear_fit_weighted`,
`rm_stats_linear_fit_origin`, `rm_stats_linear_band`, `rm_stats_poly_fit`, `rm_stats_multi_fit` and
`rm_stats_theil_sen` (`double` and `_f32`), with `rm_stats_fit_work_len` and
`rm_stats_theil_sen_work_len` for the work buffers. The other languages do not have them yet.

## Left out, with the reason

- Uncertainty versions (`_u`): this crate has no `_u` function, so there is no convention to follow.
  A first-order rule exists for `linear_fit` (propagate `sigma_y` through `Sxy / Sxx`); it is a later task.
- Weighted bands, weighted polynomial and multiple fits: not in the work list; `weights` can be applied
  by scaling rows of `design` and `y` by `sqrt(w)` with `multi_fit`.
- Theil-Sen tie correction of the variance of Kendall's S: the range uses the no-ties formula.
- Route X (scipy) values: the exact rational oracle is the reference; scipy was not needed.
- `capi/`, `wasm/` and other language folders: the next tasks.

## Languages

- Rust: all functions above.
- Go: all functions above (go/regression.go, go/histogram.go, go/autocorr.go; see docs/go.md).
- Ada, WebAssembly and Excel: not yet.
