# Histograms, density estimates and autocorrelation (Rust): signatures for the later language tasks

Modules `ricemath_descriptive_stats::histogram` (`src/histogram.rs`) and
`ricemath_descriptive_stats::autocorr` (`src/autocorr.rs`). Not re-exported at the crate root.
Float types `f32` and `f64` (`T: Float`), `no_std`, no allocation: the caller gives the output and
work slices. Error type `Error`. Sums, bin positions and exponentials run in `f64` and round once
to `T`. Counts are exact `usize` values. `capi/` and the other language folders are not changed.

## Bin rule

Bin `i` of the edges `e_0 < ... < e_m` is `[e_i, e_(i+1))`; the last bin is closed, `[e_(m-1), e_m]`.
A value on an inner edge goes to the bin on its right. A value outside `[e_0, e_m]` is not counted.
For equal bins the edges are `lo + (hi - lo) i / bins`, and the last edge is exactly `hi`.

## Signatures

```rust
// histogram
pub fn histogram_counts<T: Float>(data: &[T], edges: &[T], counts: &mut [usize]) -> Result<usize, Error>
pub fn histogram_density<T: Float>(data: &[T], edges: &[T], counts: &mut [usize], density: &mut [T]) -> Result<(), Error>
pub fn histogram_equal_counts<T: Float>(data: &[T], lo: T, hi: T, bins: usize, counts: &mut [usize]) -> Result<usize, Error>
pub fn histogram_equal_density<T: Float>(data: &[T], lo: T, hi: T, bins: usize, counts: &mut [usize], density: &mut [T]) -> Result<(), Error>
pub fn histogram_weighted<T: Float>(data: &[T], weights: &[T], edges: &[T], sums: &mut [T]) -> Result<T, Error>
pub fn histogram_weighted_density<T: Float>(data: &[T], weights: &[T], edges: &[T], density: &mut [T]) -> Result<(), Error>
pub fn bin_width_sturges<T: Float>(data: &[T]) -> Result<T, Error>
pub fn bin_width_scott<T: Float>(data: &[T]) -> Result<T, Error>
pub fn bin_width_freedman_diaconis<T: Float>(data: &mut [T]) -> Result<T, Error>   // sorts data in place
pub fn bandwidth_scott<T: Float>(data: &[T]) -> Result<T, Error>
pub fn bandwidth_silverman<T: Float>(data: &[T]) -> Result<T, Error>
pub fn kde_gaussian<T: Float>(data: &[T], bandwidth: T, at: T) -> Result<T, Error>
pub fn kde_gaussian_cdf<T: Float>(data: &[T], bandwidth: T, at: T) -> Result<T, Error>
// autocorr: out[k] for k = 0..=max_lag, out has at least max_lag + 1 elements
pub fn autocovariance_biased<T: Float>(data: &[T], max_lag: usize, out: &mut [T]) -> Result<(), Error>
pub fn autocovariance_unbiased<T: Float>(data: &[T], max_lag: usize, out: &mut [T]) -> Result<(), Error>
pub fn autocorrelation_biased<T: Float>(data: &[T], max_lag: usize, out: &mut [T]) -> Result<(), Error>
pub fn autocorrelation_unbiased<T: Float>(data: &[T], max_lag: usize, out: &mut [T]) -> Result<(), Error>
pub fn ljung_box<T: Float>(data: &[T], max_lag: usize) -> Result<T, Error>
```

`counts` and `sums` are work slices of at least one element per bin; the function overwrites them.
The count functions return the number of values inside the edges; the weighted sum function returns the
total weight inside the edges.

## Rules and constants (derived, none stored)

- Sturges: `(max - min) / (ceil(log2 n) + 1)`.
- Scott width: `(24 sqrt(pi))^(1/3) s n^(-1/3)`, from the integrated squared error of a normal density.
- Freedman-Diaconis width: `2 IQR n^(-1/3)`, IQR of type 7.
- Scott bandwidth: `s n^(-1/5)`. Silverman bandwidth: `(4/3)^(1/5) s n^(-1/5)`, the normal-reference rule.
  The constants come from `libm` calls on the derived expressions. `s` has the divisor `n - 1`.
- Autocovariance divisor `n` (biased) or `n - k` (unbiased); `r_k = c_k / c_0` with the same form;
  `Q = n (n + 2) sum_(k=1)^h r_k^2 / (n - k)` with the biased `r_k`.

## Errors

`InvalidInput { name }` with `name` one of `data`, `weights`, `edges`, `counts`, `sums`, `density`, `lo`,
`hi`, `bins`, `bandwidth`, `at`, `max_lag`, `out`. `NoValue` for a density when nothing lies inside the
edges (or the weight is 0), for constant data in the width, bandwidth and autocorrelation functions, for a
width of 0 (IQR 0), and for a result that is not finite. An empty `data` is `InvalidInput`. A far tail of
the kernel density underflows to 0 and is a value.

## Measured accuracy

The oracle (`tools/oracle/gen_histogram.py`, exact rationals and mpmath at 60 digits, no crate code) writes
`tests/data/histogram.tsv` (142 rows) and `tests/data/autocorr.tsv` (42 rows). The tests replay them in
`f64` within a relative error of `1e-12` (floor 1) and in `f32` within `2e-6`; they also check exact counts,
a density integral of 1, the kernel cumulative form against the integral of the kernel density, and one
invalid input for each limited argument.

## Languages

C has every function above (`rm_stats_histogram_counts` and the others, `double` and `_f32`; the
`capi/include` header lists them). C#, Java, Python, Perl, MATLAB and Octave, R, Fortran, COBOL and
the Excel XLL do not have them yet.

## Left out, with the reason

- Versions with uncertainties (`_u`): the crate has no `_u` function, so the new functions have none.
- A p-value for `ljung_box`: it needs the chi-square tail (regularised incomplete gamma), which the crate
  does not have yet. Later task.
- Other kernels, boundary corrections, a multi-point kernel evaluation, partial autocorrelation: not in the
  task.
- Silverman's `0.9 min(s, IQR / 1.34)` form: it holds a fitted constant, so the exact normal-reference rule
  is used.

## Languages

- Rust: all functions above.
- Go: all functions above (go/regression.go, go/histogram.go, go/autocorr.go; see docs/go.md).
- Ada, WebAssembly and Excel: not yet.
