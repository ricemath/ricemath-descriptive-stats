# PHP descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This package lets a PHP program find typical values, spread, ranks, correlations and test probabilities of sets of numbers.
It calls the C library of this project with the FFI extension of PHP.
The namespace is `RiceMath\DescriptiveStats`. Each C function has one static method of the class `Stats`.

## Install

Use PHP 8.2 or later with the extension `ffi`. The package has no other PHP dependency.
The package is not on Packagist. Install it from the source:

1. Copy the `php/` folder of this repository into your project.
2. Build the C library with cargo, in a copy of this repository:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
```

3. Put the built file `target/release/libricemath_descriptive_stats_capi.so` (`.dylib` on macOS, `.dll` on Windows) in `php/lib/`, or set the variable `RICEMATH_DESCRIPTIVE_STATS_LIB` to its full path.
4. Use a Composer path repository in the `composer.json` of your project:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/descriptive-stats": "*@dev"}
}
```

Without Composer, load the package with `require 'php/src/autoload.php';`.

The loader tries these places in this order: the variable `RICEMATH_DESCRIPTIVE_STATS_LIB`, the folder `php/lib/`, then the system search of the operating system.
When no place has the library, the exception names each place that it tried.

### The setting ffi.enable

The PHP setting `ffi.enable` has the default value `preload`. With this value, FFI works in a command-line program, but not in a web server.
Use one of these two ways for a web server:

- Set `ffi.enable=1` in `php.ini`. All scripts can then use FFI.
- Keep `ffi.enable=preload` and preload the package with `opcache.preload`. The preload file must only load `php/src/autoload.php` and call `RiceMath\DescriptiveStats\Library::ffi()`.

For a command-line program you can also use `php -d ffi.enable=1 script.php`.

## Complete example

Save this as `example.php` in the root of your project. The example uses the `php/` folder of this repository:

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\DescriptiveStats\Stats;
use RiceMath\DescriptiveStats\StatsException;

$data = [4.0, 1.0, 3.0, 2.0];
echo 'mean: ', Stats::mean($data), "\n";
echo 'quantile: ', Stats::quantile($data, 0.75, 6), "\n";
$result = Stats::pearsonTest([1.0, 2.0, 3.0, 4.0], [2.0, 4.0, 5.0, 9.0], 0);
echo 'correlation: ', round($result->statistic, 4), "\n";
try {
    Stats::mean([]);
} catch (StatsException $error) {
    echo $error->kind->label(), ': ', $error->field, ': ', $error->reason, "\n";
}
```

Run it with the library path set:

```sh
RICEMATH_DESCRIPTIVE_STATS_LIB=/absolute/path/to/libricemath_descriptive_stats_capi.so php -d ffi.enable=1 example.php
```

Output:

```text
mean: 2.5
quantile: 3.25
correlation: 0.9648
INVALID_INPUT: data: has too few values
```

## Errors

A failed call throws `StatsException`. It has these fields:

- `kind`: an `ErrorKind` value: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotLoaded`. Use `$error->kind->label()` for a name such as `INVALID_INPUT`.
- `field`: the name of the argument that the library rejected.
- `reason`: the cause, in words.
- `detailCode`: the code of the C library.
- `set`: bits 1, 2, 4, 8 and 16 show which of `expected`, `found`, `index`, `expectedValue` and `foundValue` hold a value. The other fields are zero.

A method that has no valid result for the input throws with the kind `NoValue`.
A failed call does not change your arrays.

## Arrays and results

- Give data as a PHP array of numbers. Each method has a `float` form with the suffix `F32`, for example `pearsonTestF32`; it uses single precision.
- A buffer that the library writes (`scratch`, `order`, `out`, and the data of a call that sorts) is a variable that you pass by reference. The library writes it only when the call succeeds.
- A table of counts is an array of integers in row order.
- A result with several numbers is an object with read-only properties. The names are the C field names in camelCase: `$result->pValue`.
- A running calculation has a `State` object. The `...Init` call returns it, and you give it to the next calls.

### A result with a standard deviation and a note

`describeSample` gives one `SampleSummary` object. It has `stdDev`, the sample standard deviation in the unit of the data, and `stdError`, the standard error of the mean.
The fields `skewness` and `kurtosis` come with a note: `hasSkewness` and `hasKurtosis`. The note is 1 when the library could compute the value.
When the note is 0, the value is NaN: do not use it.

## Functions

<!-- functions:begin -->

Each function has a `float` form with the suffix `F32`; it takes `float` data and gives `float` results. `U` is the unit of your data.

| PHP call | C function | Inputs and result, with units |
| --- | --- | --- |
| `Stats::pearsonTest(array $x, array $y, int $alternative): TestResult`<br>`pearsonTestF32` for `float` | `rm_stats_pearson_test`<br>`rm_stats_pearson_test_f32` | Pearson correlation and p-value, both unitless. |
| `Stats::chiSquareGof(array $observed, array $expected, int $estimatedParameters): Categorical`<br>`chiSquareGofF32` for `float` | `rm_stats_chi_square_gof`<br>`rm_stats_chi_square_gof_f32` | Chi-square goodness of fit of counts to expected counts. |
| `Stats::chiSquareGofUniform(array $observed): Categorical`<br>`chiSquareGofUniformF32` for `float` | `rm_stats_chi_square_gof_uniform`<br>`rm_stats_chi_square_gof_uniform_f32` | Chi-square goodness of fit of counts to equal expected counts. |
| `Stats::chiSquareIndependence(array $table, int $rows, int $cols, int $yates): Categorical`<br>`chiSquareIndependenceF32` for `float` | `rm_stats_chi_square_independence`<br>`rm_stats_chi_square_independence_f32` | Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1). |
| `Stats::expectedCounts(array $table, int $rows, int $cols, array &$out): void`<br>`expectedCountsF32` for `float` | `rm_stats_expected_counts`<br>`rm_stats_expected_counts_f32` | Expected counts of a row-major table; out holds rows times cols values. |
| `Stats::gTestGof(array $observed, array $expected, int $estimatedParameters): Categorical`<br>`gTestGofF32` for `float` | `rm_stats_g_test_gof`<br>`rm_stats_g_test_gof_f32` | G test of goodness of fit of counts to expected counts. |
| `Stats::gTestIndependence(array $table, int $rows, int $cols): Categorical`<br>`gTestIndependenceF32` for `float` | `rm_stats_g_test_independence`<br>`rm_stats_g_test_independence_f32` | G test of independence of a row-major table. |
| `Stats::cramersV(array $table, int $rows, int $cols): float`<br>`cramersVF32` for `float` | `rm_stats_cramers_v`<br>`rm_stats_cramers_v_f32` | Cramer's V of a row-major table, unitless. |
| `Stats::phiCoefficient(int $a, int $b, int $c, int $d): float`<br>`phiCoefficientF32` for `float` | `rm_stats_phi_coefficient`<br>`rm_stats_phi_coefficient_f32` | Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless. |
| `Stats::mcnemar(int $b, int $c, int $exact): TestResult`<br>`mcnemarF32` for `float` | `rm_stats_mcnemar`<br>`rm_stats_mcnemar_f32` | Paired-count test of the discordant counts b and c; exact is 0 or 1. |
| `Stats::pAdjust(array $p, int $method, array &$out, array &$work): void`<br>`pAdjustF32` for `float` | `rm_stats_p_adjust`<br>`rm_stats_p_adjust_f32` | Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by. |
| `Stats::reject(array $p, float $alpha, int $method, array &$flags, array &$work, array &$count): void`<br>`rejectF32` for `float` | `rm_stats_reject`<br>`rm_stats_reject_f32` | Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected. |
| `Stats::spearmanTest(array $x, array $y, int $alternative, array &$scratch): TestResult`<br>`spearmanTestF32` for `float` | `rm_stats_spearman_test`<br>`rm_stats_spearman_test_f32` | Spearman correlation and p-value, both unitless. |
| `Stats::pearson(array $x, array $y): float`<br>`pearsonF32` for `float` | `rm_stats_pearson`<br>`rm_stats_pearson_f32` | Pearson correlation, unitless. |
| `Stats::spearman(array $x, array $y, array &$scratch): float`<br>`spearmanF32` for `float` | `rm_stats_spearman`<br>`rm_stats_spearman_f32` | Spearman rank correlation, unitless. |
| `Stats::kendallTauB(array $x, array $y): float`<br>`kendallTauBF32` for `float` | `rm_stats_kendall_tau_b`<br>`rm_stats_kendall_tau_b_f32` | Kendall tau-b, unitless. |
| `Stats::kendallTauBMerge(array $x, array $y, array &$scratch): float`<br>`kendallTauBMergeF32` for `float` | `rm_stats_kendall_tau_b_merge`<br>`rm_stats_kendall_tau_b_merge_f32` | Kendall tau-b by merge counting, unitless. |
| `Stats::fisherExact(array $table, int $alternative): TestResult`<br>`fisherExactF32` for `float` | `rm_stats_fisher_exact`<br>`rm_stats_fisher_exact_f32` | Fisher exact test of a 2 by 2 table: odds ratio and p-value. |
| `Stats::fisherConditionalOddsRatio(array $table): float`<br>`fisherConditionalOddsRatioF32` for `float` | `rm_stats_fisher_conditional_odds_ratio`<br>`rm_stats_fisher_conditional_odds_ratio_f32` | Conditional odds ratio of a 2 by 2 table, unitless. |
| `Stats::fisherOddsRatioInterval(array $table, float $confidence, int $alternative): Interval`<br>`fisherOddsRatioIntervalF32` for `float` | `rm_stats_fisher_odds_ratio_interval`<br>`rm_stats_fisher_odds_ratio_interval_f32` | Odds ratio interval of a 2 by 2 table, unitless. |
| `Stats::mannWhitney(array $x, array $y, int $alternative, int $method, int $continuity, array &$scratch): TestResult`<br>`mannWhitneyF32` for `float` | `rm_stats_mann_whitney`<br>`rm_stats_mann_whitney_f32` | Mann-Whitney U statistic and p-value. |
| `Stats::mean(array $data): float`<br>`meanF32` for `float` | `rm_stats_mean`<br>`rm_stats_mean_f32` | Arithmetic mean, in the unit of the data. |
| `Stats::variance(array $data, int $bias): float`<br>`varianceF32` for `float` | `rm_stats_variance`<br>`rm_stats_variance_f32` | Variance, in the squared unit of the data. |
| `Stats::skewness(array $data, int $bias): float`<br>`skewnessF32` for `float` | `rm_stats_skewness`<br>`rm_stats_skewness_f32` | Skewness, unitless. |
| `Stats::kurtosis(array $data, int $bias): float`<br>`kurtosisF32` for `float` | `rm_stats_kurtosis`<br>`rm_stats_kurtosis_f32` | Excess kurtosis, unitless. |
| `Stats::weightedMean(array $data, array $weights): float`<br>`weightedMeanF32` for `float` | `rm_stats_weighted_mean`<br>`rm_stats_weighted_mean_f32` | Weighted mean, in the unit of the data. |
| `Stats::weightedVariance(array $data, array $weights): float`<br>`weightedVarianceF32` for `float` | `rm_stats_weighted_variance`<br>`rm_stats_weighted_variance_f32` | Weighted variance, in the squared unit of the data. |
| `Stats::weightedVarianceFrequency(array $data, array $weights): float`<br>`weightedVarianceFrequencyF32` for `float` | `rm_stats_weighted_variance_frequency`<br>`rm_stats_weighted_variance_frequency_f32` | Frequency-weighted variance, in the squared unit of the data. |
| `Stats::weightedVarianceReliability(array $data, array $weights): float`<br>`weightedVarianceReliabilityF32` for `float` | `rm_stats_weighted_variance_reliability`<br>`rm_stats_weighted_variance_reliability_f32` | Reliability-weighted variance, in the squared unit of the data. |
| `Stats::sortValues(array &$data): void`<br>`sortValuesF32` for `float` | `rm_stats_sort_values`<br>`rm_stats_sort_values_f32` | Sort the values in place, ascending. |
| `Stats::median(array &$data): float`<br>`medianF32` for `float` | `rm_stats_median`<br>`rm_stats_median_f32` | Median, in the unit of the data; sorts the data in place. |
| `Stats::rank(array $data, int $method, array &$order, array &$out): void`<br>`rankF32` for `float` | `rm_stats_rank`<br>`rm_stats_rank_f32` | Ranks of the data; the order buffer and the output both hold one value per datum. |
| `Stats::trimmedMean(array &$data, float $proportion): float`<br>`trimmedMeanF32` for `float` | `rm_stats_trimmed_mean`<br>`rm_stats_trimmed_mean_f32` | Trimmed mean, in the unit of the data; sorts the data in place. |
| `Stats::winsorizedMean(array &$data, float $proportion): float`<br>`winsorizedMeanF32` for `float` | `rm_stats_winsorized_mean`<br>`rm_stats_winsorized_mean_f32` | Winsorized mean, in the unit of the data; sorts the data in place. |
| `Stats::hodgesLehmann(array $data, array &$scratch): float`<br>`hodgesLehmannF32` for `float` | `rm_stats_hodges_lehmann`<br>`rm_stats_hodges_lehmann_f32` | Hodges-Lehmann location, in the unit of the data. |
| `Stats::hodgesLehmannShift(array $x, array $y, array &$scratch): float`<br>`hodgesLehmannShiftF32` for `float` | `rm_stats_hodges_lehmann_shift`<br>`rm_stats_hodges_lehmann_shift_f32` | Hodges-Lehmann shift of two samples, in the unit of the data. |
| `Stats::quantile(array &$data, float $p, int $kind): float`<br>`quantileF32` for `float` | `rm_stats_quantile`<br>`rm_stats_quantile_f32` | Quantile, in the unit of the data; sorts the data in place. |
| `Stats::quantileSorted(array $sorted, float $p, int $kind): float`<br>`quantileSortedF32` for `float` | `rm_stats_quantile_sorted`<br>`rm_stats_quantile_sorted_f32` | Quantile of sorted data, in the unit of the data. |
| `Stats::iqr(array &$data, int $kind): float`<br>`iqrF32` for `float` | `rm_stats_iqr`<br>`rm_stats_iqr_f32` | Interquartile range, in the unit of the data; sorts the data in place. |
| `Stats::weightedQuantile(array &$data, array &$weights, float $p): float`<br>`weightedQuantileF32` for `float` | `rm_stats_weighted_quantile`<br>`rm_stats_weighted_quantile_f32` | Weighted quantile, in the unit of the data; reorders both inputs. |
| `Stats::weightedQuantileSorted(array $sorted, array $weights, float $p): float`<br>`weightedQuantileSortedF32` for `float` | `rm_stats_weighted_quantile_sorted`<br>`rm_stats_weighted_quantile_sorted_f32` | Weighted quantile of sorted data, in the unit of the data. |
| `Stats::weightedMedian(array &$data, array &$weights): float`<br>`weightedMedianF32` for `float` | `rm_stats_weighted_median`<br>`rm_stats_weighted_median_f32` | Weighted median, in the unit of the data; reorders both inputs. |
| `Stats::mad(array &$data, array &$scratch): float`<br>`madF32` for `float` | `rm_stats_mad`<br>`rm_stats_mad_f32` | Median absolute deviation, in the unit of the data; sorts the data in place. |
| `Stats::madNormal(array &$data, array &$scratch): float`<br>`madNormalF32` for `float` | `rm_stats_mad_normal`<br>`rm_stats_mad_normal_f32` | Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place. |
| `Stats::sn(array $data, array &$scratch): float`<br>`snF32` for `float` | `rm_stats_sn`<br>`rm_stats_sn_f32` | Sn scale, in the unit of the data. |
| `Stats::qn(array $data, array &$scratch): float`<br>`qnF32` for `float` | `rm_stats_qn`<br>`rm_stats_qn_f32` | Qn scale, in the unit of the data. |
| `Stats::wilcoxon(array $data, int $zero, int $alternative, int $method, int $continuity, array &$scratch): TestResult`<br>`wilcoxonF32` for `float` | `rm_stats_wilcoxon`<br>`rm_stats_wilcoxon_f32` | Wilcoxon signed-rank statistic and p-value. |
| `Stats::linearFit(array $x, array $y): LineFit`<br>`linearFitF32` for `float` | `rm_stats_linear_fit`<br>`rm_stats_linear_fit_f32` | Straight-line fit of y on x: slope, intercept, errors, r squared and slope test. |
| `Stats::linearFitWeighted(array $x, array $y, array $weights): LineFit`<br>`linearFitWeightedF32` for `float` | `rm_stats_linear_fit_weighted`<br>`rm_stats_linear_fit_weighted_f32` | Weighted straight-line fit of y on x; the weights are not negative. |
| `Stats::linearFitOrigin(array $x, array $y): OriginFit`<br>`linearFitOriginF32` for `float` | `rm_stats_linear_fit_origin`<br>`rm_stats_linear_fit_origin_f32` | Fit of a line through the origin: slope, error, r squared and slope test. |
| `Stats::linearBand(array $x, array $y, float $at, float $level): Band`<br>`linearBandF32` for `float` | `rm_stats_linear_band`<br>`rm_stats_linear_band_f32` | Fitted value at one x with confidence and prediction limits, in the unit of y. |
| `Stats::polyFit(array $x, array $y, int $degree, float $center, array &$work, array &$coef, array &$se): FitSummary`<br>`polyFitF32` for `float` | `rm_stats_poly_fit`<br>`rm_stats_poly_fit_f32` | Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers. |
| `Stats::multiFit(array $design, int $columns, array $y, array &$work, array &$coef, array &$se): FitSummary`<br>`multiFitF32` for `float` | `rm_stats_multi_fit`<br>`rm_stats_multi_fit_f32` | Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers. |
| `Stats::theilSen(array $x, array $y, float $level, array &$work): TheilSen`<br>`theilSenF32` for `float` | `rm_stats_theil_sen`<br>`rm_stats_theil_sen_f32` | Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten. |
| `Stats::histogramCounts(array $data, array $edges, array &$counts, array &$inside): void`<br>`histogramCountsF32` for `float` | `rm_stats_histogram_counts`<br>`rm_stats_histogram_counts_f32` | Histogram counts for the bin edges; inside is the number of values inside the edges. |
| `Stats::histogramDensity(array $data, array $edges, array &$counts, array &$density): void`<br>`histogramDensityF32` for `float` | `rm_stats_histogram_density`<br>`rm_stats_histogram_density_f32` | Histogram density for the bin edges, in 1 per unit of the data. |
| `Stats::histogramEqualCounts(array $data, float $lo, float $hi, int $bins, array &$counts, array &$inside): void`<br>`histogramEqualCountsF32` for `float` | `rm_stats_histogram_equal_counts`<br>`rm_stats_histogram_equal_counts_f32` | Histogram counts for equal bins from lo to hi; inside is the number of values inside. |
| `Stats::histogramEqualDensity(array $data, float $lo, float $hi, int $bins, array &$counts, array &$density): void`<br>`histogramEqualDensityF32` for `float` | `rm_stats_histogram_equal_density`<br>`rm_stats_histogram_equal_density_f32` | Histogram density for equal bins from lo to hi, in 1 per unit of the data. |
| `Stats::histogramWeighted(array $data, array $weights, array $edges, array &$sums): float`<br>`histogramWeightedF32` for `float` | `rm_stats_histogram_weighted`<br>`rm_stats_histogram_weighted_f32` | Weighted histogram sums; the result is the total weight inside the edges. |
| `Stats::histogramWeightedDensity(array $data, array $weights, array $edges, array &$density): void`<br>`histogramWeightedDensityF32` for `float` | `rm_stats_histogram_weighted_density`<br>`rm_stats_histogram_weighted_density_f32` | Weighted histogram density for the bin edges, in 1 per unit of the data. |
| `Stats::binWidthSturges(array $data): float`<br>`binWidthSturgesF32` for `float` | `rm_stats_bin_width_sturges`<br>`rm_stats_bin_width_sturges_f32` | Sturges bin width, in the unit of the data. |
| `Stats::binWidthScott(array $data): float`<br>`binWidthScottF32` for `float` | `rm_stats_bin_width_scott`<br>`rm_stats_bin_width_scott_f32` | Scott bin width, in the unit of the data. |
| `Stats::binWidthFreedmanDiaconis(array &$data): float`<br>`binWidthFreedmanDiaconisF32` for `float` | `rm_stats_bin_width_freedman_diaconis`<br>`rm_stats_bin_width_freedman_diaconis_f32` | Freedman-Diaconis bin width, in the unit of the data; sorts the data in place. |
| `Stats::bandwidthScott(array $data): float`<br>`bandwidthScottF32` for `float` | `rm_stats_bandwidth_scott`<br>`rm_stats_bandwidth_scott_f32` | Scott kernel bandwidth, in the unit of the data. |
| `Stats::bandwidthSilverman(array $data): float`<br>`bandwidthSilvermanF32` for `float` | `rm_stats_bandwidth_silverman`<br>`rm_stats_bandwidth_silverman_f32` | Silverman kernel bandwidth, in the unit of the data. |
| `Stats::kdeGaussian(array $data, float $bandwidth, float $at): float`<br>`kdeGaussianF32` for `float` | `rm_stats_kde_gaussian`<br>`rm_stats_kde_gaussian_f32` | Gaussian kernel density at one point, in 1 per unit of the data. |
| `Stats::kdeGaussianCdf(array $data, float $bandwidth, float $at): float`<br>`kdeGaussianCdfF32` for `float` | `rm_stats_kde_gaussian_cdf`<br>`rm_stats_kde_gaussian_cdf_f32` | Gaussian kernel cumulative distribution at one point, unitless. |
| `Stats::autocovarianceBiased(array $data, int $maxLag, array &$out): void`<br>`autocovarianceBiasedF32` for `float` | `rm_stats_autocovariance_biased`<br>`rm_stats_autocovariance_biased_f32` | Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. |
| `Stats::autocovarianceUnbiased(array $data, int $maxLag, array &$out): void`<br>`autocovarianceUnbiasedF32` for `float` | `rm_stats_autocovariance_unbiased`<br>`rm_stats_autocovariance_unbiased_f32` | Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. |
| `Stats::autocorrelationBiased(array $data, int $maxLag, array &$out): void`<br>`autocorrelationBiasedF32` for `float` | `rm_stats_autocorrelation_biased`<br>`rm_stats_autocorrelation_biased_f32` | Biased autocorrelation for lags 0 to `max_lag`, unitless. |
| `Stats::autocorrelationUnbiased(array $data, int $maxLag, array &$out): void`<br>`autocorrelationUnbiasedF32` for `float` | `rm_stats_autocorrelation_unbiased`<br>`rm_stats_autocorrelation_unbiased_f32` | Unbiased autocorrelation for lags 0 to `max_lag`, unitless. |
| `Stats::ljungBox(array $data, int $maxLag): float`<br>`ljungBoxF32` for `float` | `rm_stats_ljung_box`<br>`rm_stats_ljung_box_f32` | Ljung-Box statistic for lags 1 to `max_lag`, unitless. |
| `Stats::runningMomentsInit(): State`<br>`runningMomentsInitF32` for `float` | `rm_stats_running_moments_init`<br>`rm_stats_running_moments_init_f32` | Start a running mean, variance, skewness and kurtosis. Call it before the first push. |
| `Stats::runningMomentsPush(State $state, float $x): void`<br>`runningMomentsPushF32` for `float` | `rm_stats_running_moments_push`<br>`rm_stats_running_moments_push_f32` | Add one finite value, in the unit of the data. |
| `Stats::runningMomentsPushArray(State $state, array $data): void`<br>`runningMomentsPushArrayF32` for `float` | `rm_stats_running_moments_push_array`<br>`rm_stats_running_moments_push_array_f32` | Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. |
| `Stats::runningMomentsMerge(State $state, State $other): void`<br>`runningMomentsMergeF32` for `float` | `rm_stats_running_moments_merge`<br>`rm_stats_running_moments_merge_f32` | Merge the state `other` into `state`, as if its values had been pushed. |
| `Stats::runningMomentsCount(State $state): int`<br>`runningMomentsCountF32` for `float` | `rm_stats_running_moments_count`<br>`rm_stats_running_moments_count_f32` | Number of values pushed. |
| `Stats::runningMomentsMean(State $state): float`<br>`runningMomentsMeanF32` for `float` | `rm_stats_running_moments_mean`<br>`rm_stats_running_moments_mean_f32` | Mean, in the unit of the data. |
| `Stats::runningMomentsVariance(State $state): float`<br>`runningMomentsVarianceF32` for `float` | `rm_stats_running_moments_variance`<br>`rm_stats_running_moments_variance_f32` | Sample variance (divisor n - 1), in the squared unit. |
| `Stats::runningMomentsVariancePopulation(State $state): float`<br>`runningMomentsVariancePopulationF32` for `float` | `rm_stats_running_moments_variance_population`<br>`rm_stats_running_moments_variance_population_f32` | Population variance (divisor n), in the squared unit. |
| `Stats::runningMomentsStandardDeviation(State $state): float`<br>`runningMomentsStandardDeviationF32` for `float` | `rm_stats_running_moments_standard_deviation`<br>`rm_stats_running_moments_standard_deviation_f32` | Sample standard deviation, in the unit of the data. |
| `Stats::runningMomentsStandardError(State $state): float`<br>`runningMomentsStandardErrorF32` for `float` | `rm_stats_running_moments_standard_error`<br>`rm_stats_running_moments_standard_error_f32` | Standard error of the mean, in the unit of the data. |
| `Stats::runningMomentsMin(State $state): float`<br>`runningMomentsMinF32` for `float` | `rm_stats_running_moments_min`<br>`rm_stats_running_moments_min_f32` | Smallest value, in the unit of the data. |
| `Stats::runningMomentsMax(State $state): float`<br>`runningMomentsMaxF32` for `float` | `rm_stats_running_moments_max`<br>`rm_stats_running_moments_max_f32` | Largest value, in the unit of the data. |
| `Stats::runningMomentsSkewness(State $state, int $bias): float`<br>`runningMomentsSkewnessF32` for `float` | `rm_stats_running_moments_skewness`<br>`rm_stats_running_moments_skewness_f32` | Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. |
| `Stats::runningMomentsKurtosis(State $state, int $bias): float`<br>`runningMomentsKurtosisF32` for `float` | `rm_stats_running_moments_kurtosis`<br>`rm_stats_running_moments_kurtosis_f32` | Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. |
| `Stats::runningWeightedInit(): State`<br>`runningWeightedInitF32` for `float` | `rm_stats_running_weighted_init`<br>`rm_stats_running_weighted_init_f32` | Start a running weighted mean and variance. Call it before the first push. |
| `Stats::runningWeightedPush(State $state, float $x, float $w): void`<br>`runningWeightedPushF32` for `float` | `rm_stats_running_weighted_push`<br>`rm_stats_running_weighted_push_f32` | Add one finite value with a finite weight above or equal to zero. |
| `Stats::runningWeightedPushArray(State $state, array $x, array $w): void`<br>`runningWeightedPushArrayF32` for `float` | `rm_stats_running_weighted_push_array`<br>`rm_stats_running_weighted_push_array_f32` | Add `x_len` values with their weights; the two lengths must be equal. |
| `Stats::runningWeightedMerge(State $state, State $other): void`<br>`runningWeightedMergeF32` for `float` | `rm_stats_running_weighted_merge`<br>`rm_stats_running_weighted_merge_f32` | Merge the state `other` into `state`. |
| `Stats::runningWeightedCount(State $state): int`<br>`runningWeightedCountF32` for `float` | `rm_stats_running_weighted_count`<br>`rm_stats_running_weighted_count_f32` | Number of values pushed. |
| `Stats::runningWeightedSumOfWeights(State $state): float`<br>`runningWeightedSumOfWeightsF32` for `float` | `rm_stats_running_weighted_sum_of_weights`<br>`rm_stats_running_weighted_sum_of_weights_f32` | Sum of the weights. |
| `Stats::runningWeightedMean(State $state): float`<br>`runningWeightedMeanF32` for `float` | `rm_stats_running_weighted_mean`<br>`rm_stats_running_weighted_mean_f32` | Weighted mean, in the unit of the data. |
| `Stats::runningWeightedVariance(State $state): float`<br>`runningWeightedVarianceF32` for `float` | `rm_stats_running_weighted_variance`<br>`rm_stats_running_weighted_variance_f32` | Weighted variance (weighted sum divided by the sum of weights), in the squared unit. |
| `Stats::runningCovarianceInit(): State`<br>`runningCovarianceInitF32` for `float` | `rm_stats_running_covariance_init`<br>`rm_stats_running_covariance_init_f32` | Start a running covariance and correlation of pairs. Call it before the first push. |
| `Stats::runningCovariancePush(State $state, float $x, float $y): void`<br>`runningCovariancePushF32` for `float` | `rm_stats_running_covariance_push`<br>`rm_stats_running_covariance_push_f32` | Add one pair of finite values. |
| `Stats::runningCovariancePushArray(State $state, array $x, array $y): void`<br>`runningCovariancePushArrayF32` for `float` | `rm_stats_running_covariance_push_array`<br>`rm_stats_running_covariance_push_array_f32` | Add `x_len` pairs; the two lengths must be equal. |
| `Stats::runningCovarianceMerge(State $state, State $other): void`<br>`runningCovarianceMergeF32` for `float` | `rm_stats_running_covariance_merge`<br>`rm_stats_running_covariance_merge_f32` | Merge the state `other` into `state`. |
| `Stats::runningCovarianceCount(State $state): int`<br>`runningCovarianceCountF32` for `float` | `rm_stats_running_covariance_count`<br>`rm_stats_running_covariance_count_f32` | Number of pairs pushed. |
| `Stats::runningCovarianceCovariance(State $state): float`<br>`runningCovarianceCovarianceF32` for `float` | `rm_stats_running_covariance_covariance`<br>`rm_stats_running_covariance_covariance_f32` | Sample covariance, in the product of the units of x and y. |
| `Stats::runningCovarianceCorrelation(State $state): float`<br>`runningCovarianceCorrelationF32` for `float` | `rm_stats_running_covariance_correlation`<br>`rm_stats_running_covariance_correlation_f32` | Pearson correlation of the pairs, unitless. |
| `Stats::runningCovarianceSlope(State $state): float`<br>`runningCovarianceSlopeF32` for `float` | `rm_stats_running_covariance_slope`<br>`rm_stats_running_covariance_slope_f32` | Least squares slope of y on x, in the unit of y per unit of x. |
| `Stats::runningCovarianceIntercept(State $state): float`<br>`runningCovarianceInterceptF32` for `float` | `rm_stats_running_covariance_intercept`<br>`rm_stats_running_covariance_intercept_f32` | Least squares intercept of y on x, in the unit of y. |
| `Stats::exponentialMomentsInit(float $alpha): State`<br>`exponentialMomentsInitF32` for `float` | `rm_stats_exponential_moments_init`<br>`rm_stats_exponential_moments_init_f32` | Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1. |
| `Stats::exponentialMomentsPush(State $state, float $x): void`<br>`exponentialMomentsPushF32` for `float` | `rm_stats_exponential_moments_push`<br>`rm_stats_exponential_moments_push_f32` | Add one finite value. |
| `Stats::exponentialMomentsPushArray(State $state, array $data): void`<br>`exponentialMomentsPushArrayF32` for `float` | `rm_stats_exponential_moments_push_array`<br>`rm_stats_exponential_moments_push_array_f32` | Add `data_len` finite values in order. |
| `Stats::exponentialMomentsCount(State $state): int`<br>`exponentialMomentsCountF32` for `float` | `rm_stats_exponential_moments_count`<br>`rm_stats_exponential_moments_count_f32` | Number of values pushed. |
| `Stats::exponentialMomentsMean(State $state): float`<br>`exponentialMomentsMeanF32` for `float` | `rm_stats_exponential_moments_mean`<br>`rm_stats_exponential_moments_mean_f32` | Exponentially weighted mean, in the unit of the data. |
| `Stats::exponentialMomentsVariance(State $state): float`<br>`exponentialMomentsVarianceF32` for `float` | `rm_stats_exponential_moments_variance`<br>`rm_stats_exponential_moments_variance_f32` | Exponentially weighted variance, in the squared unit. |
| `Stats::exponentialMomentsStandardDeviation(State $state): float`<br>`exponentialMomentsStandardDeviationF32` for `float` | `rm_stats_exponential_moments_standard_deviation`<br>`rm_stats_exponential_moments_standard_deviation_f32` | Exponentially weighted standard deviation, in the unit of the data. |
| `Stats::runningHistogramInit(array $edges, array &$counts): State`<br>`runningHistogramInitF32` for `float` | `rm_stats_running_histogram_init`<br>`rm_stats_running_histogram_init_f32` | Start a running histogram with bin `edges` (strictly increasing, `edges_len` = `counts_len` + 1). The state keeps both pointers: do not free or change the buffers until the last call. `counts` receives the count of each bin. |
| `Stats::runningHistogramPushArray(State $state, array $data): void`<br>`runningHistogramPushArrayF32` for `float` | `rm_stats_running_histogram_push_array`<br>`rm_stats_running_histogram_push_array_f32` | Add `data_len` finite values to the histogram. A failing value stops the call before any change. |
| `Stats::runningHistogramPushArraySkipping(State $state, array $data, array &$skipped): void`<br>`runningHistogramPushArraySkippingF32` for `float` | `rm_stats_running_histogram_push_array_skipping`<br>`rm_stats_running_histogram_push_array_skipping_f32` | Add the finite values of `data_len` values to the histogram; `skipped` is the number of values that were not finite. |
| `Stats::runningHistogramMerge(State $state, State $other): void`<br>`runningHistogramMergeF32` for `float` | `rm_stats_running_histogram_merge`<br>`rm_stats_running_histogram_merge_f32` | Merge the histogram `other` into `state`; the edges must be equal. |
| `Stats::runningHistogramQuantileBins(State $state, float $q): Interval`<br>`runningHistogramQuantileBinsF32` for `float` | `rm_stats_running_histogram_quantile_bins`<br>`rm_stats_running_histogram_quantile_bins_f32` | Bin that holds the quantile `q` in [0, 1]: its lower and upper edge, in the unit of the data. |
| `Stats::runningSketchInit(float $relativeError, float $minAbs, array &$pos, array &$neg): State`<br>`runningSketchInitF32` for `float` | `rm_stats_running_sketch_init`<br>`rm_stats_running_sketch_init_f32` | Start a running quantile sketch with a relative error in (0, 1) and the smallest absolute value `min_abs` above 0; `pos` and `neg` are count buffers of the same length. The state keeps both pointers: do not free or change the buffers until the last call. |
| `Stats::runningSketchPushArray(State $state, array $data): void`<br>`runningSketchPushArrayF32` for `float` | `rm_stats_running_sketch_push_array`<br>`rm_stats_running_sketch_push_array_f32` | Add `data_len` finite values to the sketch. A failing value stops the call before any change. |
| `Stats::runningSketchPushArraySkipping(State $state, array $data, array &$skipped): void`<br>`runningSketchPushArraySkippingF32` for `float` | `rm_stats_running_sketch_push_array_skipping`<br>`rm_stats_running_sketch_push_array_skipping_f32` | Add the finite values of `data_len` values to the sketch; `skipped` is the number of values that were not finite. |
| `Stats::runningSketchMerge(State $state, State $other): void`<br>`runningSketchMergeF32` for `float` | `rm_stats_running_sketch_merge`<br>`rm_stats_running_sketch_merge_f32` | Merge the sketch `other` into `state`; the error, range and length must be equal. |
| `Stats::runningSketchQuantile(State $state, float $q): SketchQuantile`<br>`runningSketchQuantileF32` for `float` | `rm_stats_running_sketch_quantile`<br>`rm_stats_running_sketch_quantile_f32` | Quantile `q` in [0, 1] of the values: the value, and whether the relative error bound holds for it. |
| `Stats::tTestOneSample(array $x, float $mu0, float $confidence): TTestResult`<br>`tTestOneSampleF32` for `float` | `rm_stats_t_test_one_sample`<br>`rm_stats_t_test_one_sample_f32` | One-sample t test of a mean against mu0; confidence is a fraction. |
| `Stats::tTestTwoSample(array $x, array $y, int $variances, float $confidence): TTestResult`<br>`tTestTwoSampleF32` for `float` | `rm_stats_t_test_two_sample`<br>`rm_stats_t_test_two_sample_f32` | Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction. |
| `Stats::tTestPaired(array $x, array $y, float $confidence): TTestResult`<br>`tTestPairedF32` for `float` | `rm_stats_t_test_paired`<br>`rm_stats_t_test_paired_f32` | Paired t test of x minus y; confidence is a fraction. |
| `Stats::tTestOneSampleFromSummary(float $mean, float $sd, int $n, float $mu0, float $confidence): TTestResult`<br>`tTestOneSampleFromSummaryF32` for `float` | `rm_stats_t_test_one_sample_from_summary`<br>`rm_stats_t_test_one_sample_from_summary_f32` | One-sample t test from the mean, standard deviation and count. |
| `Stats::tTestTwoSampleFromSummary(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): TTestResult`<br>`tTestTwoSampleFromSummaryF32` for `float` | `rm_stats_t_test_two_sample_from_summary`<br>`rm_stats_t_test_two_sample_from_summary_f32` | Two-sample t test from the means, standard deviations and counts. |
| `Stats::cohenD(array $x, array $y): float`<br>`cohenDF32` for `float` | `rm_stats_cohen_d`<br>`rm_stats_cohen_d_f32` | Cohen d effect size of two samples, unitless. |
| `Stats::hedgesG(array $x, array $y): float`<br>`hedgesGF32` for `float` | `rm_stats_hedges_g`<br>`rm_stats_hedges_g_f32` | Hedges g effect size of two samples, unitless. |
| `Stats::anovaOneWay(array $values, array $sizes): AnovaResult`<br>`anovaOneWayF32` for `float` | `rm_stats_anova_one_way`<br>`rm_stats_anova_one_way_f32` | One-way analysis of variance; values are the groups end to end, sizes their lengths. |
| `Stats::anovaOneWayFromSummary(array $n, array $mean, array $sd): AnovaResult`<br>`anovaOneWayFromSummaryF32` for `float` | `rm_stats_anova_one_way_from_summary`<br>`rm_stats_anova_one_way_from_summary_f32` | One-way analysis of variance from counts, means and standard deviations. |
| `Stats::kruskalWallis(array $values, array $sizes, array &$scratch, array &$order): KruskalWallisResult`<br>`kruskalWallisF32` for `float` | `rm_stats_kruskal_wallis`<br>`rm_stats_kruskal_wallis_f32` | Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes. |
| `Stats::fTestVariances(array $x, array $y): FTestResult`<br>`fTestVariancesF32` for `float` | `rm_stats_f_test_variances`<br>`rm_stats_f_test_variances_f32` | F test of two variances. |
| `Stats::levene(array $values, array $sizes, int $centre, float $trim, array &$work): LeveneResult`<br>`leveneF32` for `float` | `rm_stats_levene`<br>`rm_stats_levene_f32` | Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values. |
| `Stats::brownForsythe(array $values, array $sizes, array &$work): LeveneResult`<br>`brownForsytheF32` for `float` | `rm_stats_brown_forsythe`<br>`rm_stats_brown_forsythe_f32` | Brown-Forsythe test (Levene about the median); work holds N values. |
| `Stats::bartlett(array $values, array $sizes): BartlettResult`<br>`bartlettF32` for `float` | `rm_stats_bartlett`<br>`rm_stats_bartlett_f32` | Bartlett test of equal variances. |
| `Stats::bartlettFromSummary(array $n, array $variance): BartlettResult`<br>`bartlettFromSummaryF32` for `float` | `rm_stats_bartlett_from_summary`<br>`rm_stats_bartlett_from_summary_f32` | Bartlett test from counts and variances. |
| `Stats::kolmogorovSf(float $x): float`<br>`kolmogorovSfF32` for `float` | `rm_stats_kolmogorov_sf`<br>`rm_stats_kolmogorov_sf_f32` | Kolmogorov limit-law tail probability, unitless. |
| `Stats::kuiperSf(float $x): float`<br>`kuiperSfF32` for `float` | `rm_stats_kuiper_sf`<br>`rm_stats_kuiper_sf_f32` | Kuiper limit-law tail probability, unitless. |
| `Stats::kolmogorovExactSf(int $n, float $d, array &$scratch): float`<br>`kolmogorovExactSfF32` for `float` | `rm_stats_kolmogorov_exact_sf`<br>`rm_stats_kolmogorov_exact_sf_f32` | Exact Kolmogorov tail probability of n values at distance d, unitless. |
| `Stats::andersonDarlingSf(float $x, int $copies): float`<br>`andersonDarlingSfF32` for `float` | `rm_stats_anderson_darling_sf`<br>`rm_stats_anderson_darling_sf_f32` | Anderson-Darling limit-law tail probability, unitless. |
| `Stats::andersonDarlingSfAt(float $x, int $copies, float $c): float`<br>`andersonDarlingSfAtF32` for `float` | `rm_stats_anderson_darling_sf_at`<br>`rm_stats_anderson_darling_sf_at_f32` | Anderson-Darling limit-law tail probability on a chosen contour position, unitless. |
| `Stats::kuiperOneSample(array &$cdfValues): TestResult`<br>`kuiperOneSampleF32` for `float` | `rm_stats_kuiper_one_sample`<br>`rm_stats_kuiper_one_sample_f32` | Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value. |
| `Stats::andersonDarlingOneSample(array &$cdfValues): TestResult`<br>`andersonDarlingOneSampleF32` for `float` | `rm_stats_anderson_darling_one_sample`<br>`rm_stats_anderson_darling_one_sample_f32` | Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value. |
| `Stats::ksOneSample(array &$cdfValues, int $method, array &$scratch): TestResult`<br>`ksOneSampleF32` for `float` | `rm_stats_ks_one_sample`<br>`rm_stats_ks_one_sample_f32` | Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value. |
| `Stats::ksTwoSample(array $x, array $y, int $method, array &$scratch): TestResult`<br>`ksTwoSampleF32` for `float` | `rm_stats_ks_two_sample`<br>`rm_stats_ks_two_sample_f32` | Kolmogorov-Smirnov two-sample test: statistic and p-value. |
| `Stats::kuiperTwoSample(array $x, array $y, array &$scratch): TestResult`<br>`kuiperTwoSampleF32` for `float` | `rm_stats_kuiper_two_sample`<br>`rm_stats_kuiper_two_sample_f32` | Kuiper two-sample test: statistic and p-value. |
| `Stats::andersonDarlingKSample(array $data, array $sizes, array &$scratch): AdK`<br>`andersonDarlingKSampleF32` for `float` | `rm_stats_anderson_darling_k_sample`<br>`rm_stats_anderson_darling_k_sample_f32` | Anderson-Darling k-sample test of pooled data cut into samples by sizes. |
| `Stats::kaplanMeier(array $values, array $detected, int $censoring, array &$order, array &$outValues, array &$outCdf, array &$outVariance): KaplanMeier`<br>`kaplanMeierF32` for `float` | `rm_stats_kaplan_meier`<br>`rm_stats_kaplan_meier_f32` | Product-limit estimate: steps written to the three output buffers and a summary. |
| `Stats::kaplanMeierAt(float $t, array $stepsValues, array $stepsCdf, float $belowFirst): float`<br>`kaplanMeierAtF32` for `float` | `rm_stats_kaplan_meier_at`<br>`rm_stats_kaplan_meier_at_f32` | Product-limit estimate of P(X < t), unitless. |
| `Stats::kaplanMeierQuantile(float $p, array $stepsValues, array $stepsCdf, float $belowFirst): float`<br>`kaplanMeierQuantileF32` for `float` | `rm_stats_kaplan_meier_quantile`<br>`rm_stats_kaplan_meier_quantile_f32` | Quantile of the product-limit estimate, in the unit of the data. |
| `Stats::kaplanMeierMean(array $values, array $detected, int $censoring, array &$order): KaplanMeierMean`<br>`kaplanMeierMeanF32` for `float` | `rm_stats_kaplan_meier_mean`<br>`rm_stats_kaplan_meier_mean_f32` | Mean of the product-limit estimate and the variance of the mean. |
| `Stats::kaplanMeierInterval(float $cdf, float $variance, int $censoring, float $level): Interval`<br>`kaplanMeierIntervalF32` for `float` | `rm_stats_kaplan_meier_interval`<br>`rm_stats_kaplan_meier_interval_f32` | Confidence interval of a product-limit value, unitless. |
| `Stats::logrankTest(array $x, array $xDetected, array $y, array $yDetected, int $censoring, int $weight, int $alternative, array &$order): Logrank`<br>`logrankTestF32` for `float` | `rm_stats_logrank_test`<br>`rm_stats_logrank_test_f32` | Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value. |
| `Stats::generalizedKendall(array $x, array $xDetected, int $xCensoring, array $y, array $yDetected, int $yCensoring, int $alternative): CensoredKendall`<br>`generalizedKendallF32` for `float` | `rm_stats_generalized_kendall`<br>`rm_stats_generalized_kendall_f32` | Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value. |
| `Stats::ratioOfMeans(array $x, array $y, int $variances, float $confidence): Ratio`<br>`ratioOfMeansF32` for `float` | `rm_stats_ratio_of_means`<br>`rm_stats_ratio_of_means_f32` | Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which. |
| `Stats::ratioOfMeansFromSummary(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): Ratio`<br>`ratioOfMeansFromSummaryF32` for `float` | `rm_stats_ratio_of_means_from_summary`<br>`rm_stats_ratio_of_means_from_summary_f32` | Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which. |
| `Stats::ratioOfMeansPaired(array $x, array $y, float $confidence): Ratio`<br>`ratioOfMeansPairedF32` for `float` | `rm_stats_ratio_of_means_paired`<br>`rm_stats_ratio_of_means_paired_f32` | Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which. |
| `Stats::describeSample(array $data, float $confidence, array &$work): SampleSummary`<br>`describeSampleF32` for `float` | `rm_stats_describe_sample`<br>`rm_stats_describe_sample_f32` | Describe one sample in one record; work has the length of data or more; confidence is a fraction. |
| `Stats::compareTwoGroups(array $x, array $y, float $confidence): GroupComparison`<br>`compareTwoGroupsF32` for `float` | `rm_stats_compare_two_groups`<br>`rm_stats_compare_two_groups_f32` | Compare two independent groups in one record (Welch); confidence is a fraction. |
| `Stats::comparePaired(array $before, array $after, float $confidence): PairedComparison`<br>`comparePairedF32` for `float` | `rm_stats_compare_paired`<br>`rm_stats_compare_paired_f32` | Compare paired values (before, after) in one record; confidence is a fraction. |
| `Stats::fitWorkLen(int $n, int $p): int` | `rm_stats_fit_work_len` | Length in values of the work buffer of a polynomial or multiple fit of n points and p columns. |
| `Stats::theilSenWorkLen(int $n): int` | `rm_stats_theil_sen_work_len` | Length in values of the work buffer of a Theil-Sen fit of n points. |
| `Stats::errorKind(int $code): int` | `rm_stats_error_kind` | Extract the error kind from an encoded code. |
| `Stats::errorKindName(int $code): string` | `rm_stats_error_kind_name` | Static null-terminated name of an error kind. |
| `Stats::version(): string` | `rm_stats_version` | Static null-terminated crate version. |
| `Stats::ksOneSampleWorkLen(int $n): int` | `rm_stats_ks_one_sample_work_len` | Scratch length that `rm_stats_ks_one_sample` needs for n values with the exact method. |
| Not bound | `rm_stats_anderson_darling_sf_at_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_anderson_darling_sf_at_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_anderson_darling_sf_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_anderson_darling_sf_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_fisher_odds_ratio_interval_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_fisher_odds_ratio_interval_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_kaplan_meier_interval_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_kaplan_meier_interval_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_kolmogorov_sf_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_kolmogorov_sf_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_kuiper_sf_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_kuiper_sf_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_t_test_one_sample_from_summary_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_t_test_one_sample_from_summary_ratio` | the forms of this language come with its own task |
| Not bound | `rm_stats_t_test_two_sample_from_summary_i64` | the forms of this language come with its own task |
| Not bound | `rm_stats_t_test_two_sample_from_summary_ratio` | the forms of this language come with its own task |

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp

### pearsonTest

`Stats::pearsonTest(array $x, array $y, int $alternative): TestResult`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

Pearson correlation and p-value, both unitless.

### chiSquareGof

`Stats::chiSquareGof(array $observed, array $expected, int $estimatedParameters): Categorical`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

Chi-square goodness of fit of counts to expected counts.

### chiSquareGofUniform

`Stats::chiSquareGofUniform(array $observed): Categorical`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

Chi-square goodness of fit of counts to equal expected counts.

### chiSquareIndependence

`Stats::chiSquareIndependence(array $table, int $rows, int $cols, int $yates): Categorical`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).

### expectedCounts

`Stats::expectedCounts(array $table, int $rows, int $cols, array &$out): void`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

Expected counts of a row-major table; out holds rows times cols values.

### gTestGof

`Stats::gTestGof(array $observed, array $expected, int $estimatedParameters): Categorical`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

G test of goodness of fit of counts to expected counts.

### gTestIndependence

`Stats::gTestIndependence(array $table, int $rows, int $cols): Categorical`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

G test of independence of a row-major table.

### cramersV

`Stats::cramersV(array $table, int $rows, int $cols): float`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

Cramer's V of a row-major table, unitless.

### phiCoefficient

`Stats::phiCoefficient(int $a, int $b, int $c, int $d): float`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.

### mcnemar

`Stats::mcnemar(int $b, int $c, int $exact): TestResult`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

Paired-count test of the discordant counts b and c; exact is 0 or 1.

### pAdjust

`Stats::pAdjust(array $p, int $method, array &$out, array &$work): void`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.

### reject

`Stats::reject(array $p, float $alpha, int $method, array &$flags, array &$work, array &$count): void`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.

### spearmanTest

`Stats::spearmanTest(array $x, array $y, int $alternative, array &$scratch): TestResult`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

Spearman correlation and p-value, both unitless.

### pearson

`Stats::pearson(array $x, array $y): float`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

Pearson correlation, unitless.

### spearman

`Stats::spearman(array $x, array $y, array &$scratch): float`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

Spearman rank correlation, unitless.

### kendallTauB

`Stats::kendallTauB(array $x, array $y): float`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

Kendall tau-b, unitless.

### kendallTauBMerge

`Stats::kendallTauBMerge(array $x, array $y, array &$scratch): float`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

Kendall tau-b by merge counting, unitless.

### fisherExact

`Stats::fisherExact(array $table, int $alternative): TestResult`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

Fisher exact test of a 2 by 2 table: odds ratio and p-value.

### fisherConditionalOddsRatio

`Stats::fisherConditionalOddsRatio(array $table): float`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

Conditional odds ratio of a 2 by 2 table, unitless.

### fisherOddsRatioInterval

`Stats::fisherOddsRatioInterval(array $table, float $confidence, int $alternative): Interval`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

Odds ratio interval of a 2 by 2 table, unitless.

### mannWhitney

`Stats::mannWhitney(array $x, array $y, int $alternative, int $method, int $continuity, array &$scratch): TestResult`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

Mann-Whitney U statistic and p-value.

### mean

`Stats::mean(array $data): float`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

Arithmetic mean, in the unit of the data.

### variance

`Stats::variance(array $data, int $bias): float`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

Variance, in the squared unit of the data.

### skewness

`Stats::skewness(array $data, int $bias): float`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

Skewness, unitless.

### kurtosis

`Stats::kurtosis(array $data, int $bias): float`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

Excess kurtosis, unitless.

### weightedMean

`Stats::weightedMean(array $data, array $weights): float`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

Weighted mean, in the unit of the data.

### weightedVariance

`Stats::weightedVariance(array $data, array $weights): float`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

Weighted variance, in the squared unit of the data.

### weightedVarianceFrequency

`Stats::weightedVarianceFrequency(array $data, array $weights): float`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

Frequency-weighted variance, in the squared unit of the data.

### weightedVarianceReliability

`Stats::weightedVarianceReliability(array $data, array $weights): float`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

Reliability-weighted variance, in the squared unit of the data.

### sortValues

`Stats::sortValues(array &$data): void`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

Sort the values in place, ascending.

### median

`Stats::median(array &$data): float`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

Median, in the unit of the data; sorts the data in place.

### rank

`Stats::rank(array $data, int $method, array &$order, array &$out): void`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

Ranks of the data; the order buffer and the output both hold one value per datum.

### trimmedMean

`Stats::trimmedMean(array &$data, float $proportion): float`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

Trimmed mean, in the unit of the data; sorts the data in place.

### winsorizedMean

`Stats::winsorizedMean(array &$data, float $proportion): float`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

Winsorized mean, in the unit of the data; sorts the data in place.

### hodgesLehmann

`Stats::hodgesLehmann(array $data, array &$scratch): float`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

Hodges-Lehmann location, in the unit of the data.

### hodgesLehmannShift

`Stats::hodgesLehmannShift(array $x, array $y, array &$scratch): float`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

Hodges-Lehmann shift of two samples, in the unit of the data.

### quantile

`Stats::quantile(array &$data, float $p, int $kind): float`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

Quantile, in the unit of the data; sorts the data in place.

### quantileSorted

`Stats::quantileSorted(array $sorted, float $p, int $kind): float`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

Quantile of sorted data, in the unit of the data.

### iqr

`Stats::iqr(array &$data, int $kind): float`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

Interquartile range, in the unit of the data; sorts the data in place.

### weightedQuantile

`Stats::weightedQuantile(array &$data, array &$weights, float $p): float`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

Weighted quantile, in the unit of the data; reorders both inputs.

### weightedQuantileSorted

`Stats::weightedQuantileSorted(array $sorted, array $weights, float $p): float`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

Weighted quantile of sorted data, in the unit of the data.

### weightedMedian

`Stats::weightedMedian(array &$data, array &$weights): float`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

Weighted median, in the unit of the data; reorders both inputs.

### mad

`Stats::mad(array &$data, array &$scratch): float`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

Median absolute deviation, in the unit of the data; sorts the data in place.

### madNormal

`Stats::madNormal(array &$data, array &$scratch): float`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.

### sn

`Stats::sn(array $data, array &$scratch): float`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

Sn scale, in the unit of the data.

### qn

`Stats::qn(array $data, array &$scratch): float`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

Qn scale, in the unit of the data.

### wilcoxon

`Stats::wilcoxon(array $data, int $zero, int $alternative, int $method, int $continuity, array &$scratch): TestResult`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

Wilcoxon signed-rank statistic and p-value.

### tTestOneSample

`Stats::tTestOneSample(array $x, float $mu0, float $confidence): TTestResult`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

One-sample t test of a mean against mu0; confidence is a fraction.

### tTestTwoSample

`Stats::tTestTwoSample(array $x, array $y, int $variances, float $confidence): TTestResult`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.

### tTestPaired

`Stats::tTestPaired(array $x, array $y, float $confidence): TTestResult`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

Paired t test of x minus y; confidence is a fraction.

### tTestOneSampleFromSummary

`Stats::tTestOneSampleFromSummary(float $mean, float $sd, int $n, float $mu0, float $confidence): TTestResult`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

One-sample t test from the mean, standard deviation and count.

### tTestTwoSampleFromSummary

`Stats::tTestTwoSampleFromSummary(float $mean1, float $sd1, int $n1, float $mean2, float $sd2, int $n2, int $variances, float $confidence): TTestResult`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

Two-sample t test from the means, standard deviations and counts.

### cohenD

`Stats::cohenD(array $x, array $y): float`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

Cohen d effect size of two samples, unitless.

### hedgesG

`Stats::hedgesG(array $x, array $y): float`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

Hedges g effect size of two samples, unitless.

### anovaOneWay

`Stats::anovaOneWay(array $values, array $sizes): AnovaResult`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

One-way analysis of variance; values are the groups end to end, sizes their lengths.

### anovaOneWayFromSummary

`Stats::anovaOneWayFromSummary(array $n, array $mean, array $sd): AnovaResult`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

One-way analysis of variance from counts, means and standard deviations.

### kruskalWallis

`Stats::kruskalWallis(array $values, array $sizes, array &$scratch, array &$order): KruskalWallisResult`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.

### fTestVariances

`Stats::fTestVariances(array $x, array $y): FTestResult`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

F test of two variances.

### levene

`Stats::levene(array $values, array $sizes, int $centre, float $trim, array &$work): LeveneResult`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.

### brownForsythe

`Stats::brownForsythe(array $values, array $sizes, array &$work): LeveneResult`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

Brown-Forsythe test (Levene about the median); work holds N values.

### bartlett

`Stats::bartlett(array $values, array $sizes): BartlettResult`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

Bartlett test of equal variances.

### bartlettFromSummary

`Stats::bartlettFromSummary(array $n, array $variance): BartlettResult`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

Bartlett test from counts and variances.

### kaplanMeier

`Stats::kaplanMeier(array $values, array $detected, int $censoring, array &$order, array &$outValues, array &$outCdf, array &$outVariance): KaplanMeier`

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

Product-limit estimate: steps written to the three output buffers and a summary.

### kaplanMeierAt

`Stats::kaplanMeierAt(float $t, array $stepsValues, array $stepsCdf, float $belowFirst): float`

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

Product-limit estimate of P(X < t), unitless.

### kaplanMeierQuantile

`Stats::kaplanMeierQuantile(float $p, array $stepsValues, array $stepsCdf, float $belowFirst): float`

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

Quantile of the product-limit estimate, in the unit of the data.

### kaplanMeierMean

`Stats::kaplanMeierMean(array $values, array $detected, int $censoring, array &$order): KaplanMeierMean`

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

Mean of the product-limit estimate and the variance of the mean.

### kaplanMeierInterval

`Stats::kaplanMeierInterval(float $cdf, float $variance, int $censoring, float $level): Interval`

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

Confidence interval of a product-limit value, unitless.

### logrankTest

`Stats::logrankTest(array $x, array $xDetected, array $y, array $yDetected, int $censoring, int $weight, int $alternative, array &$order): Logrank`

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.

### generalizedKendall

`Stats::generalizedKendall(array $x, array $xDetected, int $xCensoring, array $y, array $yDetected, int $yCensoring, int $alternative): CensoredKendall`

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->