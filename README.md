# ricemath-descriptive-stats

Rust statistics for engineers and scientists: compute Hyndman-Fan sample quantiles, moments, robust location and scale, Mann-Whitney U, Wilcoxon signed-rank and Fisher exact tests, and Pearson, Spearman and Kendall correlations.

A pure Go port of every function is in `go/` (package `stats`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## Status: 0.1 complete, not published

All 36 functions of release 0.1 are written and checked against the oracle fixtures (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

## What you can compute

- [Sort samples, find medians and rank ties](docs/guide/sort-median-and-rank-ties.md).
- [Compute percentiles and interquartile ranges with Hyndman-Fan quantiles](docs/guide/hyndman-fan-quantiles.md).
- [Compute means, variances, skewness and excess kurtosis](docs/guide/mean-variance-and-moments.md), including weighted means and variances.
- [Estimate robust location with trimmed means, winsorized means and Hodges-Lehmann](docs/guide/robust-location-estimators.md).
- [Estimate robust scale with MAD and Rousseeuw-Croux Sn and Qn](docs/guide/median-absolute-deviation-sn-qn.md).
- [Compare samples with Mann-Whitney U and Wilcoxon signed-rank tests](docs/guide/mann-whitney-and-wilcoxon-tests.md).
- [Test contingency tables with Fisher's exact test](docs/guide/fisher-exact-test.md).
- [Compute Pearson, Spearman and Kendall tau-b correlations](docs/guide/pearson-spearman-kendall-correlations.md).

See the [guide index](docs/guide/index.md) to find the page for a question. For current API details, see the function index below and the [specifications](spec/).

## Install and compute sample statistics

The package is `ricemath-descriptive-stats`, imported as `ricemath_descriptive_stats`. The current version is `0.1.0`; it is unpublished and publishing is disabled. Until a registry release exists, add a local dependency in your application's `Cargo.toml`, adjusting the path to your checkout:

```toml
[dependencies]
ricemath-descriptive-stats = { path = "../ricemath-descriptive-stats" }
```

Compute a mean, sample variance, median and upper quartile. The example returns `Result<(), ricemath_descriptive_stats::Error>`; the `?` operator propagates input errors. Median and quantile sort the caller's slice in place.

```rust
use ricemath_descriptive_stats::{Bias, QuantileType, mean, median, quantile, variance};
let mut data = [4.0_f64, 1.0, 3.0, 2.0];
let average = mean(&data)?;
let sample_variance = variance(&data, Bias::Corrected)?;
let center = median(&mut data)?;
let upper_quartile = quantile(&mut data, 0.75, QuantileType::Type7)?;
assert_eq!(average, 2.5);
assert_eq!(center, 2.5);
assert!(sample_variance > 0.0 && upper_quartile >= center);
Ok(())
```

The block runs as `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs).

## Validated ranges and errors

Largest error is in units of `eps * scale` (`docs/validation-report.json`), f64 / f32.

| Function | Gives | Stated range | Largest error f64 / f32 |
|---|---|---|---|
| `sort_values` | sorts the slice in place in IEEE total order | finite values; NaN or infinity: InvalidInput | 0 / 0 |
| `median` | median (sorts in place) | 1 or more finite values | 0 / 0 |
| `rank` | ranks with 5 tie rules (average, min, max, dense, ordinal) | finite values; order and out at least n long | 0 / 0 |
| `quantile` | sample quantile, Hyndman-Fan types 1 to 9, on unsorted data | 1 or more finite values; p in [0, 1] | 0.671 / 0.517 |
| `quantile_sorted` | the same quantile on sorted data | sorted ascending; p in [0, 1] | 0.429 / 0.363 |
| `iqr` | interquartile range of any type | 1 or more finite values | 0.336 / 0.216 |
| `mean` | corrected two-pass mean | 1 or more finite values | 0.0659 / 0.109 |
| `variance` | variance, biased or corrected | 2 or more values when corrected; result in type range | 0.283 / 0.145 |
| `skewness` | skewness, biased or corrected | 3 or more values when corrected; constant data: NoValue | 0.295 / 0.844 |
| `kurtosis` | excess kurtosis, biased or corrected | 4 or more values when corrected; constant data: NoValue | 1.12 / 0.563 |
| `weighted_mean` | weighted mean | same length weights, finite, >= 0, positive sum | 0 / 0.12 |
| `weighted_variance` | weighted variance (biased form) | same length weights, finite, >= 0, positive sum | 0 / 0.0749 |
| `trimmed_mean` | trimmed mean | 1 or more values; proportion in [0, 1/2); scratch n (n + 1) / 2 | 0.4 / 0.475 |
| `winsorized_mean` | winsorized mean | 1 or more values; proportion in [0, 1/2); scratch n (n + 1) / 2 | 0.4 / 0.475 |
| `hodges_lehmann` | Hodges-Lehmann location estimator | 1 or more values; scratch n (n + 1) / 2 | 0 / 0 |
| `mad` | median absolute deviation (raw) | 1 or more values; scratch n | 0.336 / 0.0812 |
| `mad_normal` | MAD scaled to the normal standard deviation | 1 or more values; scratch n | 0.336 / 0.254 |
| `sn` | Sn robust scale (asymptotic constant, no small-sample factor) | 2 or more values; scratch 2 n | 0.419 / 0.149 |
| `qn` | Qn robust scale (asymptotic constant, no small-sample factor) | 2 or more values; scratch n (n - 1) / 2 | 0.0923 / 0.106 |
| `mann_whitney` | Mann-Whitney U and p-value, exact or normal approximation | 1 or more values per sample; exact: no ties, C(N, m) <= 2^(digits - 2) | 0.985 / 0.609 |
| `wilcoxon` | Wilcoxon signed-rank T+ and p-value, exact or normal; zero rules | 1 or more values; exact: no ties or ranked zeros, r < digits | 0.736 / 0.83 |
| `fisher_exact` | Fisher exact test of a 2x2 table: odds ratio and p-value | u64 counts, total below 2^digits | 0.00985 / 0.375 |
| `pearson` | Pearson correlation | 2 or more pairs; constant input: NoValue; in [-1, 1] | 1 / 0.184 |
| `spearman` | Spearman correlation | 2 or more pairs; scratch 3 n; in [-1, 1] | 0 / 0.784 |
| `kendall_tau_b` | Kendall tau-b | 2 or more pairs; pair count exact in the type; in [-1, 1] | 0.588 / 0.206 |

## Function index

All functions below are re-exported at the [crate root](src/lib.rs). The crate is unit-neutral: `U` below means the physical unit of your data, such as seconds; `U²` means its square. Ranks, probabilities, proportions, weights and correlations are dimensionless. `n` is the sample length. All functions return `Result<_, Error>`; `()` means no returned quantity.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `sort_values` | `()`; sorted data (U) | mutable data (U) | IEEE total order; empty input is allowed. |
| `median` | Median (U) | mutable data (U) | Sorts in place; midpoint for an even length. |
| `rank` | `()`; writes ranks (dimensionless) | data (U), tie rule, index buffer, rank buffer | Average, min, max, dense or ordinal ties; each buffer needs n elements. |
| `quantile` | Sample quantile (U) | mutable data (U), p (dimensionless), type | Hyndman-Fan types 1–9; sorts in place. |
| `quantile_sorted` | Sample quantile (U) | ascending data (U), p (dimensionless), type | Checks the sorted input; does not sort. |
| `iqr` | Interquartile range (U) | mutable data (U), quantile type | Q(3/4) − Q(1/4); sorts in place. |
| `mean` | Arithmetic mean (U) | data (U) | Corrected two-pass mean with compensated sums. |
| `variance` | Variance (U²) | data (U), bias rule | Denominator n for Biased, n − 1 for Corrected. |
| `skewness` | Skewness (dimensionless) | data (U), bias rule | Biased g1 or corrected G1; zero spread gives NoValue. |
| `kurtosis` | Excess kurtosis (dimensionless) | data (U), bias rule | Biased g2 or corrected G2; normal reference is zero. |
| `weighted_mean` | Weighted mean (U) | data (U), weights (dimensionless) | Nonnegative weights with positive sum. |
| `weighted_variance` | Weighted variance (U²) | data (U), weights (dimensionless) | Biased form, divided by the sum of weights. |
| `trimmed_mean` | Trimmed mean (U) | mutable data (U), cut proportion (dimensionless) | Removes floor(n × proportion) values per tail; sorts in place. |
| `winsorized_mean` | Winsorized mean (U) | mutable data (U), cut proportion (dimensionless) | Replaces tail values for the calculation; sorts input in place. |
| `hodges_lehmann` | Hodges-Lehmann location (U) | data (U), scratch (U) | Median of Walsh averages; scratch needs n(n + 1)/2 elements. |
| `mad` | Raw median absolute deviation (U) | mutable data (U), scratch (U) | Sorts data; scratch needs n elements. |
| `mad_normal` | Normal-consistent MAD (U) | mutable data (U), scratch (U) | MAD × MAD_NORMAL; sorts data; scratch needs n elements. |
| `sn` | Rousseeuw-Croux Sn scale (U) | data (U), scratch (U) | Asymptotic normal constant; scratch needs 2n elements. |
| `qn` | Rousseeuw-Croux Qn scale (U) | data (U), scratch (U) | Asymptotic normal constant; scratch needs n(n − 1)/2 elements. |
| `mann_whitney` | TestResult: U of first sample, p-value (both dimensionless) | x, y (same U), alternative, method, continuity, scratch (U) | Independent samples; exact or tie-corrected normal approximation. |
| `wilcoxon` | TestResult: T+, p-value (both dimensionless) | differences (U), zero rule, alternative, method, continuity, scratch (U) | Paired differences; Wilcox, Pratt or Zsplit zeros; T+ for every alternative. |
| `fisher_exact` | TestResult: sample odds ratio, p-value (both dimensionless) | 2×2 u64 counts (dimensionless), alternative | Fixed margins; zero cells can give an infinite or NaN odds ratio. |
| `pearson` | Pearson r (dimensionless) | paired x, y (each in its own U) | Coefficient only; see `pearson_test` for a p-value. |
| `spearman` | Spearman rho (dimensionless) | paired x, y (each in its own U), scratch | Pearson of tie-averaged ranks; scratch needs 3n elements. |
| `kendall_tau_b` | Kendall tau-b (dimensionless) | paired x, y (each in its own U) | Tie-adjusted coefficient; quadratic pair counting; no scratch. |
| `kendall_tau_b_merge` | Kendall tau-b (dimensionless) | paired x, y (each in its own U), scratch | Same coefficient in O(n log n); scratch needs 3n elements. |
| `pearson_test` | TestResult: Pearson r, p-value (both dimensionless) | paired x, y (each in its own U), alternative | Student-t p-value with n − 2 degrees of freedom; n ≥ 3. |
| `spearman_test` | TestResult: Spearman rho, p-value (both dimensionless) | paired x, y (each in its own U), alternative, scratch | Asymptotic Student-t p-value; scratch needs 3n elements. |
| `fisher_conditional_odds_ratio` | Conditional maximum-likelihood odds ratio (dimensionless) | 2×2 u64 counts (dimensionless) | Zero or infinity at the support ends; NaN for a zero margin. |
| `fisher_odds_ratio_interval` | (lower, upper) odds-ratio bounds (dimensionless) | 2×2 u64 counts, confidence (dimensionless), alternative | Exact conditional interval; one-sided bounds for Less or Greater. |
| `hodges_lehmann_shift` | Two-sample Hodges-Lehmann shift (U) | x, y (same U), scratch (U) | Median of all x[i] − y[j]; scratch needs mn elements. |
| `weighted_variance_frequency` | Weighted variance (U²) | data (U), frequency weights (dimensionless) | Divides by the sum of weights minus one. |
| `weighted_variance_reliability` | Weighted variance (U²) | data (U), reliability weights (dimensionless) | Divides by W − Σw²/W. |
| `weighted_quantile` | Weighted quantile (U) | mutable data (U), mutable weights, p (dimensionless) | Inverted weighted CDF; sorts both slices in place. |
| `weighted_quantile_sorted` | Weighted quantile (U) | ascending data (U), weights, p (dimensionless) | Checks the sorted input; does not sort. |
| `weighted_median` | Weighted median (U) | mutable data (U), mutable weights | Weighted quantile at p = 1/2; sorts both slices in place. |

The root also exports `Float`, `Error`, the option enums `QuantileType`, `Bias`, `TieMethod`, `Alternative`, `Method`, `ZeroMethod`, and `TestResult<T> { statistic, p_value }`. `QuantileType::from_number` converts numbers 1–9 to an option; `number` returns the type number. `MAD_NORMAL`, `SN_NORMAL`, `QN_NORMAL` are generated consistency constants; `VERSION` is the package version. See [src/types.rs](src/types.rs).

## Handle errors and choose a float type

`Error` is a non-exhaustive enum implementing Display and core::error::Error. `InvalidInput { name, reason }` identifies the bad argument; `NoValue { reason }` means valid inputs have no finite result. Inputs are checked in signature order; callers should handle an additional enum variant in a wildcard match.

- Every data value must be finite. NaN and infinity give InvalidInput named data, x, y or weights. Lengths must be exactly countable in the float type. Most functions need nonempty data; sort_values permits empty input.
- Corrected variance, skewness and kurtosis need at least 2, 3 and 4 values respectively. Sn, Qn and correlations need at least 2. Correlation pairs and data/weights must have matching lengths.
- Quantile p must be finite in [0, 1]; cut proportions must be finite in [0, 1/2). Quantile_sorted requires ascending input. Weights must be finite, nonnegative and have positive sum.
- Short scratch, order or out slices give InvalidInput with that buffer's name. No function allocates. Exact Mann-Whitney needs max(m + n, floor(mn/2) + 1) scratch elements. Exact Wilcoxon needs max(n, floor(r(r + 1)/4) + 1), where r excludes zeros only for Wilcox; normal approximations need m + n and n respectively.
- Exact Mann-Whitney rejects pooled ties and counts C(m + n, m) above 2^(MANTISSA_DIGITS − 2). Exact Wilcoxon rejects ranked zeros, tied magnitudes and r >= MANTISSA_DIGITS. These return InvalidInput named method; there is no automatic method selection. Fisher rejects overflowing totals or totals >= 2^MANTISSA_DIGITS, named table.
- Zero spread gives NoValue for skewness, kurtosis and correlations; zero normal-approximation variance or Wilcox discarding all values also gives NoValue. A computed result outside the finite type range gives NoValue. Fisher's odds ratio is an explicit exception: it can be infinite or NaN while its p-value is defined.

Use f32 or f64 literals to select the sealed Float implementation, as the quick start selects f64. The same APIs support f32 with different count and precision limits. Disable default features with `default-features = false` in the dependency to build with no_std. The crate uses libm for transcendental math and caller-owned buffers for storage.

Hyndman-Fan types 1–3 and trimmed/winsorized cut counts use the exact product of the binary p and n; results can differ from numpy/scipy at jumps. Sn and Qn use asymptotic normal constants without small-sample corrections. See [PLAN.md](PLAN.md) for these method choices.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) records 2,670 f32 and 2,849 f64 value rows; all 396 f32 and 228 f64 expected-error rows matched.
Route O uses exact rationals or mpmath at 60 digits, checked against an independent route S; route X supplies 2,598 f32 and 2,715 f64 comparison rows from numpy/scipy float64 values.
Sn and Qn have no route X reference; incompatible jump comparisons are omitted. Route P checks properties such as permutation, shift, scale and test symmetries in Rust tests.
The largest recorded |result − oracle|/(epsilon × scale) is 0.844 for f32 and 1.12 for f64; scale and tolerance are fixture-specific, so these are measured fixture agreements, not universal error bounds.
The gate replays fixtures, compares the report, and runs tests with default features and with no_std on the host; see [PLAN.md](PLAN.md) for route definitions.

## C library

The unpublished `capi/` library exposes 36 statistical functions in both `double` and `float` precision (72 statistical entry points and 3 helpers, 75 exported functions). Build and link instructions, error details and a runnable example are in [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The unpublished `wasm/` module and its JavaScript wrapper call the same 36 functions from Node or a browser, in `f64` and `f32`. Nothing is published to npm. Build steps, rules and a checked example are in [docs/wasm.md](docs/wasm.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
## Python

The `python/pyrmathstats` package uses standard-library `ctypes` to call all 36 functions of the C library in both precisions. Its PyPI package is `pyrmathstats` (platform wheels with the C library inside; not published yet). Setup, API details, threads and a checked example are in [docs/python.md](docs/python.md).
The Perl binding uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions through a MEX gateway; see [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record the following sources. Each paper has `read: none` and `locator: missing`; formulas were written from mathematical definitions, without reading these source texts.

- Hyndman and Fan (1996), *Sample quantiles in statistical packages*.
- Rousseeuw and Croux (1993), *Alternatives to the median absolute deviation*.
- Hodges and Lehmann (1963), *Estimates of location based on rank tests*.
- Mann and Whitney (1947), *On a test of whether one of two random variables is stochastically larger than the other*.
- Wilcoxon (1945), *Individual comparisons by ranking methods*; Pratt (1959), *Remarks on zeros and ties in the Wilcoxon signed rank procedures*.
- Fisher (1922), *On the interpretation of chi-squared from contingency tables, and the calculation of P*.
- Kendall (1945), *The treatment of ties in ranking problems*.

mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 supplied reference values only; their source code was not read. Specs record numpy/scipy citations as `read: none`, with locator `route X values only; source not read`. See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).

Licence: `MIT OR Apache-2.0`, as stated in Cargo.toml; see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
