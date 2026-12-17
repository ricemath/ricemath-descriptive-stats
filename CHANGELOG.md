# Release notes

Go, C, Perl, MATLAB and Octave, and Excel integrations are available in this checkout.
They have no package-registry release. Build them from a checkout.
For Go, run `go build ./...` inside `go/`; `go get` does not work yet.
Build instructions are available for [C](docs/c-api.md), [Perl](docs/perl.md),
[MATLAB and Octave](docs/matlab.md), and [Excel](docs/excel.md).

## Rust and Python 0.1.2 — 2026-12-14

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Added a shared guide that explains every Rust function in plain words, with input limits,
  results and failure causes.
- Added language pages for planned packages and a check that keeps user-page text consistent.
- Rust: new module `batch` with `mean_batch`, `weighted_mean_batch` and `pearson_batch`. Each one runs
  its function on many rows of equal length in one call. Each result has the same bits as one call of
  the function. `batch_kernel` tells you which kernel runs.
- Rust: a new feature `simd` is reserved for faster batch kernels. Today it changes nothing.
- No change to the other functions or their results.

## Unreleased

- Added AVX2 kernels for the batch functions, behind the feature `simd` (off by default).
- `batch_kernel()` returns `"avx2"` when the processor has AVX2, else `"scalar"`.
- Added NEON kernels for ARM64 (feature `simd`); `batch_kernel()` returns `"neon"` there. The gate tests them under qemu-aarch64, or prints one SKIPPED line.

## JavaScript 0.1.1 — 2026-12-12

- Released `@ricemath/stats` on npm for JavaScript and TypeScript programs.
- The package gives access to all 36 statistics functions through WebAssembly.
- Functions cover typical values, spread, percentiles, ranks, group comparisons and correlations.

## Python 0.1.1 — 2026-12-10

- Released `pyrmathstats` on PyPI for Python programs.
- The package gives access to all 36 statistics functions with both number precisions.
- Invalid inputs produce errors with details that help you find the input to correct.

## Rust 0.1.1 — 2026-12-08

- Released `ricemath-descriptive-stats` 0.1.1 on crates.io.
- This release provides 36 statistics functions at the crate root and in their modules.
- The API includes weighted percentiles and a weighted median, two corrected weighted variances,
  a two-sample Hodges-Lehmann shift, and correlation tests with p-values.
- It also includes a faster Kendall correlation, a conditional odds ratio and an exact
  confidence interval for the odds ratio.

## Rust 0.1.0 — 2026-12-08

- Released `ricemath-descriptive-stats` 0.1.0 on crates.io.
- Sort values, find a median and assign ranks with five rules for equal values.
- Find percentiles with any of nine quantile rules and measure the middle-half spread.
- Calculate means, variances, skewness and excess kurtosis, with bias choices and weighted forms.
- Estimate typical values with trimmed and winsorized means and the Hodges-Lehmann method.
- Measure spread with median absolute deviation, Sn and Qn, which reduce the effect of extremes.
- Compare groups with Mann-Whitney U, paired changes with Wilcoxon signed-rank, and tables of
  counts with Fisher's exact test.
- Measure association with Pearson, Spearman and Kendall correlations.
- Use `f32` or `f64`, caller-owned work space and typed input errors.
- Build without the Rust standard library by disabling the default `std` feature.
- Use the library under the MIT licence or the Apache Licence 2.0.
