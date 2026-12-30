# Release notes

## Unreleased
<!-- parts -->
- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), their links in every Languages line, and one gate step for each.
- C library: the shared library no longer carries the build folder. On Linux it is named `libricemath_descriptive_stats_capi.so`, on macOS `@rpath/lib...dylib`, so a program linked with it starts on another machine. The release workflow checks the names and runs the library from a new folder.
- Release wheels: each step of `.github/workflows/wheels.yml` that runs `maturin build` copies LICENSE-MIT, LICENSE-APACHE and NOTICE into python/ first (`tools/python/stage_licences.sh`, which stops when one is missing in the root), and each wheel job checks its wheels before the upload (`tools/python/check_wheel_licences.py FOLDER`: every `*.dist-info/licenses/` file equals the root file). The gate runs the same script on its wheel. `tests/wheel_licences.rs` refuses a workflow with a build step that does not stage, or a wheel job that does not check.
- Licences: NOTICE has a last section with the licence texts of each crate that a compiled package contains (`tools/third_party_notices.py --write`; the gate runs `--check`). The wheel, the npm package and the C archive carry NOTICE with LICENSE-MIT and LICENSE-APACHE, and the gate compares the wheel's copies with the root files. NOTICE now gives libm as MIT only.
- CI: the native and musl jobs of `release-ci.yml` run all tests of the C package (`cargo test -p ricemath-descriptive-stats-capi`), not a named list of nine files; the emulated job runs the C package tests through cross, except `page_examples` (listed as an exception with its reason). `tests/capi_jobs_cover_tests.rs` fails when a file of `capi/tests/` is in no job and not an exception.

- Perl: the tests of the unpacked CPAN package pass with no C library. Without the library a call dies with one line naming the missing file, `RICEMATH_STATS_LIB` and the archive location, and the tests that need it skip with the reason `C library not present`. The gate builds the package with `make dist`, unpacks it outside the repository and runs `make test` twice: with no library, and with the library of `target/release`.
- Added the module `whole_task` (Rust only): `describe_sample`, `compare_two_groups` and `compare_paired` give a whole answer in one record (moments, interval, quartiles, Welch test, effect sizes with approximate intervals). They are not re-exported at the crate root.
- Ada: the gate puts `$HOME/.local/opt/gnatcheck/gate-bin` at the front of PATH when it exists, so gnatcheck runs there (SKIPPED stays only where the tool is missing); the rules file uses the form `+RMetrics_Cyclomatic_Complexity:20`, the rules path is absolute, and the 6 findings are repaired (Erfc without recursion; Wilcoxon and Mann_Whitney split into private helpers, same calculations).
- Anderson-Darling tail: the integration step of `anderson_darling_sf_at` depends on the distance `c` to the pole at 0 (it was only the distance to 1), the function returns `InvalidInput "c"` for `c < 0.001`, for `c > 0.5` with 10 or more copies and when the rounding error is above 1e-9, and never returns a value outside 0 to 1; `anderson_darling_sf` picks `c` by the same estimate (for 24 copies at `x = 30` the p-value was 0.06461, now 0.0645944). The measured error is in `docs/methods/ecdf_tests.md`.
- Package: the gate and the platform run (`release-ci.yml`) test the core crate from the unpacked `.crate` package; tests of the repository itself (documents, lint, notebook, language folders) are left out of the package and still run in the gate.
- Ada: the gate now finds `aunit.gpr` (it adds `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` to `GPR_PROJECT_PATH`), fails with the tool name when gprbuild or AUnit is missing, and runs the AUnit tests; the `Version` constant of the Ada library was wrong (0.1.1) and is now 0.1.2, and the test runner compiles.
- CI: the `gate` workflow runs on pushes only to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are no longer gated on GitHub, and runs of the same ref are cancelled when a newer push arrives.
- MATLAB, COBOL, Excel XLL and Perl: the ratio of two sample means over the C library (raw samples, summary numbers and paired samples, with `_f32` forms where the language has them). A limit that does not exist is NaN in MATLAB and COBOL (with a kind or status field), the `#N/A` error in the XLL and `undef` in Perl. Each language replays the oracle rows of `tests/data/ratio.tsv`.
- Excel XLL and R page: the XLL has the 18 worksheet functions for the two-sample tests and the statistics for data with upper limits (`STATS.KS_TWO_SAMPLE`, `STATS.KAPLAN_MEIER`, `STATS.LOGRANK_TEST` and the others of `docs/excel.md`); the R page `r/README.md` has a section for each of these R functions.
- t tests, one-way ANOVA, Kruskal-Wallis and variance tests in the C library, Python, C#, Java and R (15 functions, `double` and `float`).
- Fortran and MATLAB: running histogram and quantile sketch over the C library (`rm_histogram_*` and `rm_sketch_*` with `_f32` twins in Fortran; `ricemath.stats.running_histogram` and `ricemath.stats.quantile_sketch`, double precision, in MATLAB), with merge, the skip form `push_array_skipping` and one call for a whole array.
- Fortran and COBOL: the two-sample tests (Kolmogorov-Smirnov, Kuiper, Anderson-Darling) and the statistics for data with upper limits (product-limit estimate, log-rank test, generalized Kendall test).
- R, Java and C#: running histogram and quantile sketch over the C library (`rm_running_histogram`, `rm_quantile_sketch` in R; `RunningHistogram`, `QuantileSketch` and `F32` twins in Java and C#), with merge, the skip form `push_array_skipping` and one call for a whole array.
- C library and Python (ctypes): running histogram and quantile sketch (`rm_stats_running_histogram_*`, `rm_stats_running_sketch_*`, with `_f32` twins and skip forms; `RunningHistogram` and `QuantileSketch` in Python). One call adds a whole array. The compiled Python form does not have them yet.
- The gate's gnatcheck step now prints each finding (file, line, column and rule text) from `gnatcheck.out` when it fails, and deletes an old `gnatcheck.out` before it runs.
- Added `ratio`: `ratio_of_means`, `ratio_of_means_from_summary` and `ratio_of_means_paired` give honest limits for the ratio of two sample means (Fieller's method). The result says if the limits are an interval, two half-lines, one half-line or no limit at all. See the [guide](docs/guide/ratio-of-means.md).
- Go, Ada, JavaScript and Excel: `RatioOfMeans`, `RatioOfMeansFromSummary`, `RatioOfMeansPaired` (Go) and `Ratio_Of_Means`, `Ratio_Of_Means_From_Summary`, `Ratio_Of_Means_Paired` (Ada), `ratioOfMeans`, `ratioOfMeansFromSummary`, `ratioOfMeansPaired` (JavaScript) and `STATS.RATIO_OF_MEANS`, `STATS.RATIO_OF_MEANS_FROM_SUMMARY`, `STATS.RATIO_OF_MEANS_PAIRED` (Excel). A limit that does not exist is NaN in Go, has no component in Ada, is `null` in JavaScript and is `#N/A` in an Excel cell; the kind names the shape. All replay `tests/data/ratio.tsv`.
- Added to Ada: `Weighted_Quantile`, `Weighted_Quantile_Sorted`, `Weighted_Median`, `Histogram_Counts`, `Histogram_Density`, `Histogram_Equal_Counts`, `Histogram_Equal_Density`, `Histogram_Weighted`, `Histogram_Weighted_Density`, `Kde_Gaussian` and `Kde_Gaussian_Cdf`, each with a replay test.
- Added to Ada: `Fisher_Conditional_Odds_Ratio`, `Fisher_Odds_Ratio_Interval`, `Mann_Whitney`, the package `Censored` with `Kaplan_Meier`, `Kaplan_Meier_At`, `Kaplan_Meier_Quantile`, `Kaplan_Meier_Mean`, `Kaplan_Meier_Interval`, `Logrank_Test` and `Generalized_Kendall`, each with a replay test. These were the last of the 21 functions that the Ada page listed as missing.
- Added to Ada: the package `Ecdf` with `Kolmogorov_Sf`, `Kuiper_Sf`, `Kolmogorov_Exact_Sf`, `Ks_One_Sample`, `Ks_Two_Sample`, `Kuiper_One_Sample` and `Kuiper_Two_Sample` (the four Anderson-Darling functions are open). Added to COBOL: the copybook `RMSTATS-REGRESSION` and a replay test for `linear_fit`, `linear_fit_weighted`, `linear_fit_origin`, `linear_band`, `poly_fit`, `multi_fit` and `theil_sen`. A new test, `tests/language_coverage.rs`, compares the C header with both folders.
- Go, Ada and JavaScript: running statistics for values that arrive one at a time (`RunningMoments`, `RunningWeighted`, `RunningCovariance`, `ExponentialMoments`); the Excel add-in does not have them.
- P-value adjustments: `p_adjust` and `reject` for Bonferroni, Sidak, Holm, Holm-Sidak, Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli (Rust).
- Go and Ada: the chi-square, G and McNemar count tests, `cramers_v`, `phi_coefficient`, `expected_counts`, `p_adjust` and `reject` (JavaScript and the Excel add-in follow in a later change).
- C library, Python, C#, Java and Perl: exports and wrapper functions for the chi-square, G and McNemar count tests, `cramers_v`, `phi_coefficient`, `expected_counts`, `p_adjust` and `reject`. MATLAB and Octave, R, Fortran, COBOL and the Excel XLL do not have them yet; each language page names them under "Not in this language".

Go, C, Perl, MATLAB and Octave, and Excel integrations are available in this checkout.
They have no package-registry release. Build them from a checkout.
For Go, run `go build ./...` inside `go/`; `go get` does not work yet.
Build instructions are available for [C](docs/c-api.md), [Perl](docs/perl.md),
[MATLAB and Octave](docs/matlab.md), and [Excel](docs/excel.md).

- Added to C, C#, Java, Python, Perl and R: the Kolmogorov-Smirnov, Kuiper and Anderson-Darling tests, and the statistics for data with upper limits (product-limit estimate, log-rank and Gehan tests, generalized Kendall test).
- Added to WebAssembly, JavaScript and the Excel add-in: the 18 functions of `ecdf_tests` and `censored` (Kolmogorov-Smirnov, Kuiper and Anderson-Darling tests; Kaplan-Meier, log-rank and generalized Kendall for data with limits). Ada not yet.
- Added to Go: `KaplanMeier`, `KaplanMeierAt`, `KaplanMeierQuantile`, `KaplanMeierMean`, `KaplanMeierInterval`, `LogrankTest` and `GeneralizedKendall` for data with upper or lower limits, and the 12 Kolmogorov-Smirnov, Kuiper and Anderson-Darling functions (`KSTwoSample`, `AndersonDarlingKSample` and others). Ada, WebAssembly and Excel do not have these functions yet.
- Added to the C library and to C#, Java, Python, Perl, MATLAB and Octave, R, Fortran and COBOL: the running statistics of `streaming` (state struct owned by the caller; `init`, `push`, `push_array`, `merge`, getters). Not in Excel: a cell holds no state.
- Added to Rust: module `streaming` with `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments` (running mean, variance, skewness, kurtosis, covariance; merge of parts).
- Added to Go and JavaScript: running percentiles and histograms (`RunningHistogram` and `QuantileSketch`, with skip forms `PushSliceSkipping` and `pushSliceSkipping`, merge and a user-page example). The other languages do not have them yet.
- Added to Rust: `RunningHistogram` (fixed bins in your memory, merge, density, the bin of a quantile) and `QuantileSketch` (percentiles of data too large for memory with a stated relative error, a mark when the range is beyond the memory, merge), and `push_slice_skipping` on each running type. See "Data that does not fit in memory" in `docs/pages/functions.md`.
- Python: a source package that builds with no prebuilt C library, and wheels for free-threaded Python 3.14t, both built by `wheels.yml` as `extra-` artifacts (not on PyPI).
- Added `t_tests`: t tests for one sample, two samples (pooled or Welch) and pairs, from data or summary numbers, with confidence intervals, Cohen's d and Hedges' g (Rust only so far).
- Added `categorical`: chi-square and G tests for counts and tables, Cramer's V, phi and the McNemar test (Rust only so far).
- Added to Fortran and COBOL: the autocorrelation, histogram, kernel and regression functions, tests of both folders in the gate, and a user page for each language.
- C release: archives for Windows on ARM64, and for x86-64-v3 and x86-64-v4 on Linux and Windows (built with `-fma` off and replayed against the baseline results).
- Added to Ada: `weighted_mean`, three weighted variances, `skewness`, `kurtosis`, three bin-width rules and two kernel bandwidths. Ada still lacks histograms, kernel density, regression fits, `mann_whitney` and the Fisher odds-ratio functions.
- Exact numbers of `ecdf_tests` and `censored` are fractions, not rounded decimal text; the gate checks it with `tools/check_exact_numbers.py`.
- Added to the C library: histograms, density estimates, bin widths, kernel bandwidths, autocorrelation and the Ljung-Box statistic, each for `double` and `float`.
- Added to the C library: the Kolmogorov-Smirnov, Kuiper and Anderson-Darling tests and the functions for data with limits (product-limit estimate, mean, interval, log-rank and Gehan test, generalized Kendall), each for `double` and `float`.
- Added `anova`: one-way analysis of variance (raw groups or summaries) and the Kruskal-Wallis test (Rust only so far).
- Added `ecdf_tests`: Kolmogorov-Smirnov, Kuiper and Anderson-Darling tests (Rust only so far).
- Added `variance_tests`: F test of two variances, Levene, Brown-Forsythe and Bartlett tests (Rust only so far).
- Added `censored`: Kaplan-Meier estimate, mean and interval, log-rank and Gehan test, and generalized Kendall association for data with limits (Rust only so far).
- Added `regression`: linear, weighted, origin, band, polynomial, multiple (QR) and Theil-Sen fits (Rust, C and Go; Ada, WebAssembly and Excel not yet).
- Added to the Excel XLL the 25 histogram, kernel density, autocorrelation, Ljung-Box and regression functions of the C library. The Excel add-in does not have them: its WebAssembly module has no export for them, and `wasm/` is outside this row. The gate now runs the Node tests of `excel/`.
- Added to Python and Perl the 25 histogram, kernel density, autocorrelation, Ljung-Box and regression functions of the C library, each with an `_f32` twin.
- Added to the WebAssembly module and the JavaScript package 12 functions of the C library: `binWidthSturges`, `binWidthScott`, `binWidthFreedmanDiaconis`, `bandwidthScott`, `bandwidthSilverman`, `kdeGaussian`, `kdeGaussianCdf`, the four autocovariance and autocorrelation forms and `ljungBox`. The 13 functions with caller buffers (six histogram forms, `linearFit`, `linearFitWeighted`, `linearFitOrigin`, `linearBand`, `polyFit`, `multiFit` and `theilSen`) are now in JavaScript too, and in MATLAB and Octave (`autocovariance_*`, `autocorrelation_*`, the six `histogram_*` functions, `poly_fit`, `multi_fit`, `theil_sen`).

## Rust and Python 0.1.2 — 2026-12-14

- Added a shared guide that explains every Rust function in plain words, with input limits,
  results and failure causes.
- Added language pages for planned packages and a check that keeps user-page text consistent.

## Unreleased

- Added AVX2 kernels for the batch functions, behind the feature `simd` (off by default).
- `batch_kernel()` returns `"avx2"` when the processor has AVX2, else `"scalar"`.
- Added NEON kernels for ARM64 (feature `simd`); `batch_kernel()` returns `"neon"` there. The gate tests them under qemu-aarch64, or prints one SKIPPED line.
- Fixed `wasm/build-npm.sh`, which copied the wasm module under its old file name; the npm package build now finds the file that cargo makes. The gate checks that the file exists after the wasm build.
- The npm workflow and its package test now name the renamed crate `ricemath-descriptive-stats-wasm` (they named `ricemath-stats-wasm`). The npm description names `ricemath-descriptive-stats`. The gate checks that each crate after `-p` in a cargo command of `.github/workflows/` is a workspace package.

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
- Added `histogram` and `autocorr`: histograms, bin-width rules, Gaussian kernel density, autocovariance, autocorrelation and Ljung-Box (Rust and Go; Ada, WebAssembly and Excel not yet).
- t tests, one-way ANOVA, Kruskal-Wallis and variance tests in Go, JavaScript, the Excel add-in (Office add-in) and Ada (Ada: no Kruskal-Wallis, Levene or Brown-Forsythe yet).
