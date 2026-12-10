# ricemath-descriptive-stats

This crate calculates descriptive statistics for engineers and scientists who write Rust.
It gives Hyndman-Fan sample quantiles, moments, robust location and robust scale.
It also gives Mann-Whitney U, Wilcoxon signed-rank and Fisher exact tests, and Pearson, Spearman and Kendall correlations.
The formulas come from the mathematical definitions, and exact or high-precision reference values check them.

- `no_std`: the crate works without the standard library when you disable the `std` feature.
- No allocation: you give the scratch buffers.
- No unsafe code (`#![forbid(unsafe_code)]`).
- `f32` and `f64`: each function accepts the two float types.
- Same bits on every platform: all transcendental math goes through `libm`.
- One dependency: `libm`.

## Install

```sh
cargo add ricemath-descriptive-stats
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-descriptive-stats = "0.1"
```

For `no_std`, use `ricemath-descriptive-stats = { version = "0.1", default-features = false }`.
The import name is `ricemath_descriptive_stats`.

## Example

This example calculates a mean, a sample variance, a median and an upper quartile.
It returns `Result<(), ricemath_descriptive_stats::Error>`, and the `?` operator passes input errors to the caller.
`median` and `quantile` sort the slice of the caller in place.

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

The test `readme_quick_start_block_1` in [tests/doc_examples.rs](tests/doc_examples.rs) runs this block.

## What you can calculate

- [Sort samples, find medians and rank ties](docs/guide/sort-median-and-rank-ties.md).
- [Calculate percentiles and interquartile ranges with Hyndman-Fan quantiles](docs/guide/hyndman-fan-quantiles.md).
- [Calculate means, variances, skewness and excess kurtosis](docs/guide/mean-variance-and-moments.md), also weighted means and variances.
- [Estimate robust location with trimmed means, winsorized means and Hodges-Lehmann](docs/guide/robust-location-estimators.md).
- [Estimate robust scale with MAD and Rousseeuw-Croux Sn and Qn](docs/guide/median-absolute-deviation-sn-qn.md).
- [Compare samples with Mann-Whitney U and Wilcoxon signed-rank tests](docs/guide/mann-whitney-and-wilcoxon-tests.md).
- [Test contingency tables with Fisher's exact test](docs/guide/fisher-exact-test.md).
- [Calculate Pearson, Spearman and Kendall tau-b correlations](docs/guide/pearson-spearman-kendall-correlations.md).

The [guide index](docs/guide/index.md) shows the page for each question.
For API details, see the function index below and the [specifications](spec/).

## Validated ranges and errors

The largest error is in units of `eps * scale` (`docs/validation-report.json`), f64 / f32.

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

The [crate root](src/lib.rs) re-exports all the functions below.
The crate has no units: `U` is the physical unit of your data, for example seconds, and `U²` is its square.
Ranks, probabilities, proportions, weights and correlations have no dimension. `n` is the sample length.
All functions return `Result<_, Error>`. `()` means that the function returns no quantity.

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

The root also exports `Float`, `Error`, the option enums `QuantileType`, `Bias`, `TieMethod`, `Alternative`, `Method`, `ZeroMethod`, and `TestResult<T> { statistic, p_value }`.
`QuantileType::from_number` changes a number 1–9 to an option, and `number` gives the type number.
`MAD_NORMAL`, `SN_NORMAL` and `QN_NORMAL` are generated consistency constants. `VERSION` is the package version. See [src/types.rs](src/types.rs).

## Handle errors and choose a float type

`Error` is a non-exhaustive enum. It implements Display and core::error::Error.
`InvalidInput { name, reason }` names the bad argument. `NoValue { reason }` means that valid inputs have no finite result.
The functions check the inputs in signature order. Add a wildcard match arm for new enum variants.

- Each data value must be finite. NaN and infinity give InvalidInput named data, x, y or weights. Lengths must be exactly countable in the float type. Most functions need nonempty data; sort_values accepts empty input.
- Corrected variance, skewness and kurtosis need at least 2, 3 and 4 values. Sn, Qn and correlations need at least 2. Correlation pairs and data/weights must have the same lengths.
- Quantile p must be finite in [0, 1]. Cut proportions must be finite in [0, 1/2). Quantile_sorted needs ascending input. Weights must be finite and nonnegative, with a positive sum.
- A short scratch, order or out slice gives InvalidInput with the name of that buffer. No function allocates. Exact Mann-Whitney needs max(m + n, floor(mn/2) + 1) scratch elements. Exact Wilcoxon needs max(n, floor(r(r + 1)/4) + 1); r excludes zeros only for Wilcox. The normal approximations need m + n and n.
- Exact Mann-Whitney rejects pooled ties and counts C(m + n, m) above 2^(MANTISSA_DIGITS − 2). Exact Wilcoxon rejects ranked zeros, tied magnitudes and r >= MANTISSA_DIGITS. These errors are InvalidInput named method. The crate does not select a method automatically. Fisher rejects totals that overflow or are >= 2^MANTISSA_DIGITS, named table.
- Zero spread gives NoValue for skewness, kurtosis and correlations. A zero normal-approximation variance gives NoValue. Wilcox gives NoValue when it discards all values. A result outside the finite type range gives NoValue. Exception: the Fisher odds ratio can be infinite or NaN, but its p-value is defined.

Use f32 or f64 literals to select the sealed Float implementation. The example above selects f64.
The same API supports f32, with different count and precision limits.
For no_std, set `default-features = false` in the dependency. The crate uses libm for transcendental math and buffers of the caller for storage.

Hyndman-Fan types 1–3 and the trimmed/winsorized cut counts use the exact product of the binary p and n. Thus results can be different from numpy/scipy at jumps.
Sn and Qn use asymptotic normal constants without small-sample corrections. [PLAN.md](PLAN.md) explains these method choices.

## Accuracy and validation

[docs/validation-report.json](docs/validation-report.json) records 2,670 f32 and 2,849 f64 value rows. All 396 f32 and 228 f64 expected-error rows matched.
Route O uses exact rationals or mpmath at 60 digits. An independent route S checks route O.
Route X gives 2,598 f32 and 2,715 f64 comparison rows from numpy/scipy float64 values. Sn and Qn have no route X reference, and the reports omit incompatible jump comparisons.
Route P checks properties in Rust tests, for example permutation, shift, scale and test symmetries.
The largest recorded |result − oracle|/(epsilon × scale) is 0.844 for f32 and 1.12 for f64.
Scale and tolerance are specific to each fixture. Thus these numbers are measured fixture agreements, not universal error bounds.
The gate replays the fixtures, compares the report, and runs the tests with default features and with no_std on the host. [PLAN.md](PLAN.md) defines the routes.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathstats`). It uses standard-library `ctypes` to call all 36 functions of the C library in both precisions. Its PyPI package is `pyrmathstats` (platform wheels with the C library inside). Status: complete, not yet published. Setup, API details, threads and a checked example are in [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C: 36 functions in `double` and `float` (75 exported functions). Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript, in `f64` and `f32`. Status: complete. See [docs/wasm.md](docs/wasm.md).

The npm package for JavaScript is `@ricemath/stats`. To install it from npm, use this command:

```sh
npm install @ricemath/stats
```

### Go

The repository of this crate also contains a complete port for Go (package `stats`, standard library only, `float32` and `float64`). Status: complete. Install with `go get ricemath.com/descriptive-stats@latest`. See https://pkg.go.dev/ricemath.com/descriptive-stats and [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (Math::RiceMath::Stats, with FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel as an Office.js add-in. Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in (64-bit Excel for Windows desktop). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record the sources below. Each paper has `read: none` and `locator: missing`.
The formulas come from the mathematical definitions. Nobody read these source texts to write them.

- Hyndman and Fan (1996), *Sample quantiles in statistical packages*.
- Rousseeuw and Croux (1993), *Alternatives to the median absolute deviation*.
- Hodges and Lehmann (1963), *Estimates of location based on rank tests*.
- Mann and Whitney (1947), *On a test of whether one of two random variables is stochastically larger than the other*.
- Wilcoxon (1945), *Individual comparisons by ranking methods*; Pratt (1959), *Remarks on zeros and ties in the Wilcoxon signed rank procedures*.
- Fisher (1922), *On the interpretation of chi-squared from contingency tables, and the calculation of P*.
- Kendall (1945), *The treatment of ties in ranking problems*.

mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 gave reference values only. Nobody read their source code.
The specs record the numpy/scipy citations as `read: none`, with locator `route X values only; source not read`. See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).

Licence: `MIT OR Apache-2.0`, as Cargo.toml states. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
