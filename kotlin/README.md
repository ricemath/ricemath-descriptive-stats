# Kotlin descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
The package is `com.ricemath.descriptivestats.kotlin`. It is a thin layer over the Java classes of this library.
It does the calculations in the C library, not in Kotlin.

The package is for the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`. You need JDK 22 or later, `kotlinc`
and a copy of this repository. Run these steps in the copy:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/descriptivestats/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/*.kt
```

Run your program with `-Dricemath.descriptive-stats.lib=/absolute/path/to/libricemath_descriptive_stats_capi.so`
and `--enable-native-access=ALL-UNNAMED`. Put `classes` and `kotlin-stdlib.jar` on the class path.
The native file is `libricemath_descriptive_stats_capi.dylib` on macOS and
`ricemath_descriptive_stats_capi.dll` on Windows.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.descriptivestats.kotlin.StatsException
import com.ricemath.descriptivestats.kotlin.mean
import com.ricemath.descriptivestats.kotlin.quantile

fun main() {
    val data = doubleArrayOf(4.0, 1.0, 3.0, 2.0)
    println("mean: " + mean(data))
    println("quantile: " + quantile(data = data, p = 0.75, kind = 6))
    try {
        mean(DoubleArray(0))
    } catch (error: StatsException) {
        println("${error.kind}: ${error.field}: ${error.reason}")
    }
}
```

Compile and run it on Linux (use `;` in the class path on Windows):

```sh
kotlinc -jvm-target 22 -cp classes -d classes Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib=/absolute/path/to/libricemath_descriptive_stats_capi.so -cp classes:/path/to/kotlin-stdlib.jar ExampleKt
```

Output:

```text
mean: 2.5
quantile: 3.25
INVALID_INPUT: data: has too few values
```

## Errors and memory

A failed calculation throws the unchecked `StatsException`.
Its `kind` is `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field` names the argument and `reason` explains the failure.
A call that fails leaves your arrays unchanged. Each call keeps no native memory after it ends.
Use `DoubleArray` or `FloatArray` for data and `LongArray` for counts.

## Results with a standard deviation

A result record has fields with names, for example `TestResult` has `statistic` and `pValue`.
A running object such as `ExponentialMoments` has the calls `variance()` and `standardDeviation()`.
The standard deviation is in the unit of your data. The variance is in the squared unit.
A sketch quantile has the field `value` and a note, `boundHolds`. When `boundHolds` is `false`, do not trust the
stated relative error for that value.

<!-- functions:begin -->

## Functions

Each function has a `Float` form with the same name and `FloatArray` or `Float` inputs.
`U` means the unit of your data. The C function names show which library call runs.

| Function | Inputs | Result | C functions |
| --- | --- | --- | --- |
| `andersonDarlingKSample` | `data`, `sizes`, `scratch` | Anderson-Darling k-sample test of pooled data cut into samples by sizes. (Double and Float) | `rm_stats_anderson_darling_k_sample`, `rm_stats_anderson_darling_k_sample_f32` |
| `andersonDarlingOneSample` | `cdfValues` | Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value. (Double and Float) | `rm_stats_anderson_darling_one_sample`, `rm_stats_anderson_darling_one_sample_f32` |
| `andersonDarlingSf` | `x`, `copies` | Anderson-Darling limit-law tail probability, unitless. (Double and Float) | `rm_stats_anderson_darling_sf`, `rm_stats_anderson_darling_sf_f32` |
| `andersonDarlingSfAt` | `x`, `copies`, `contour` | Anderson-Darling limit-law tail probability on a chosen contour position, unitless. (Double and Float) | `rm_stats_anderson_darling_sf_at`, `rm_stats_anderson_darling_sf_at_f32` |
| `anovaOneWay` | `values`, `sizes`, `groupCount` | One-way analysis of variance; values are the groups end to end, sizes their lengths. (Double and Float) | `rm_stats_anova_one_way`, `rm_stats_anova_one_way_f32` |
| `anovaOneWayFromSummary` | `n`, `mean`, `sd`, `groupCount` | One-way analysis of variance from counts, means and standard deviations. (Double and Float) | `rm_stats_anova_one_way_from_summary`, `rm_stats_anova_one_way_from_summary_f32` |
| `autocorrelationBiased` | `data`, `maxLag`, `out` | Biased autocorrelation for lags 0 to `max_lag`, unitless. (Double and Float) | `rm_stats_autocorrelation_biased`, `rm_stats_autocorrelation_biased_f32` |
| `autocorrelationUnbiased` | `data`, `maxLag`, `out` | Unbiased autocorrelation for lags 0 to `max_lag`, unitless. (Double and Float) | `rm_stats_autocorrelation_unbiased`, `rm_stats_autocorrelation_unbiased_f32` |
| `autocovarianceBiased` | `data`, `maxLag`, `out` | Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. (Double and Float) | `rm_stats_autocovariance_biased`, `rm_stats_autocovariance_biased_f32` |
| `autocovarianceUnbiased` | `data`, `maxLag`, `out` | Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. (Double and Float) | `rm_stats_autocovariance_unbiased`, `rm_stats_autocovariance_unbiased_f32` |
| `bandwidthScott` | `data` | Scott kernel bandwidth, in the unit of the data. (Double and Float) | `rm_stats_bandwidth_scott`, `rm_stats_bandwidth_scott_f32` |
| `bandwidthSilverman` | `data` | Silverman kernel bandwidth, in the unit of the data. (Double and Float) | `rm_stats_bandwidth_silverman`, `rm_stats_bandwidth_silverman_f32` |
| `bartlett` | `values`, `sizes`, `groupCount` | Bartlett test of equal variances. (Double and Float) | `rm_stats_bartlett`, `rm_stats_bartlett_f32` |
| `bartlettFromSummary` | `n`, `variance`, `groupCount` | Bartlett test from counts and variances. (Double and Float) | `rm_stats_bartlett_from_summary`, `rm_stats_bartlett_from_summary_f32` |
| `binWidthFreedmanDiaconis` | `data` | Freedman-Diaconis bin width, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_bin_width_freedman_diaconis`, `rm_stats_bin_width_freedman_diaconis_f32` |
| `binWidthScott` | `data` | Scott bin width, in the unit of the data. (Double and Float) | `rm_stats_bin_width_scott`, `rm_stats_bin_width_scott_f32` |
| `binWidthSturges` | `data` | Sturges bin width, in the unit of the data. (Double and Float) | `rm_stats_bin_width_sturges`, `rm_stats_bin_width_sturges_f32` |
| `brownForsythe` | `values`, `sizes`, `groupCount`, `work` | Brown-Forsythe test (Levene about the median); work holds N values. (Double and Float) | `rm_stats_brown_forsythe`, `rm_stats_brown_forsythe_f32` |
| `chiSquareGof` | `observed`, `expected`, `estimatedParameters` | Chi-square goodness of fit of counts to expected counts. (Double and Float) | `rm_stats_chi_square_gof`, `rm_stats_chi_square_gof_f32` |
| `chiSquareGofUniform` | `observed` | Chi-square goodness of fit of counts to equal expected counts. (Double and Float; Float form `chiSquareGofUniformF32`) | `rm_stats_chi_square_gof_uniform`, `rm_stats_chi_square_gof_uniform_f32` |
| `chiSquareIndependence` | `table`, `rows`, `cols`, `yates` | Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1). (Double and Float; Float form `chiSquareIndependenceF32`) | `rm_stats_chi_square_independence`, `rm_stats_chi_square_independence_f32` |
| `cohenD` | `x`, `y` | Cohen d effect size of two samples, unitless. (Double and Float) | `rm_stats_cohen_d`, `rm_stats_cohen_d_f32` |
| `comparePaired` | `before`, `after`, `confidence` | Compare paired values (before, after) in one record; confidence is a fraction. (Double and Float) | `rm_stats_compare_paired`, `rm_stats_compare_paired_f32` |
| `compareTwoGroups` | `x`, `y`, `confidence` | Compare two independent groups in one record (Welch); confidence is a fraction. (Double and Float) | `rm_stats_compare_two_groups`, `rm_stats_compare_two_groups_f32` |
| `cramersV` | `table`, `rows`, `cols` | Cramer's V of a row-major table, unitless. (Double and Float; Float form `cramersVF32`) | `rm_stats_cramers_v`, `rm_stats_cramers_v_f32` |
| `describeSample` | `data`, `confidence`, `work` | Describe one sample in one record; work has the length of data or more; confidence is a fraction. (Double and Float) | `rm_stats_describe_sample`, `rm_stats_describe_sample_f32` |
| `errorKind` | `code` | Classify an encoded C error. (Double) | `rm_stats_error_kind` |
| `errorKindName` | `code` | Name an encoded C error. (Double) | `rm_stats_error_kind_name` |
| `expectedCounts` | `table`, `rows`, `cols`, `out` | Expected counts of a row-major table; out holds rows times cols values. (Double and Float) | `rm_stats_expected_counts`, `rm_stats_expected_counts_f32` |
| `fTestVariances` | `x`, `y` | F test of two variances. (Double and Float) | `rm_stats_f_test_variances`, `rm_stats_f_test_variances_f32` |
| `fisherConditionalOddsRatio` | `table` | Conditional odds ratio of a 2 by 2 table, unitless. (Double and Float; Float form `fisherConditionalOddsRatioF32`) | `rm_stats_fisher_conditional_odds_ratio`, `rm_stats_fisher_conditional_odds_ratio_f32` |
| `fisherExact` | `table`, `alternative` | Fisher exact test of a 2 by 2 table: odds ratio and p-value. (Double and Float; Float form `fisherExactF32`) | `rm_stats_fisher_exact`, `rm_stats_fisher_exact_f32` |
| `fisherOddsRatioInterval` | `table`, `confidence`, `alternative` | Odds ratio interval of a 2 by 2 table, unitless. (Double and Float) | `rm_stats_fisher_odds_ratio_interval`, `rm_stats_fisher_odds_ratio_interval_f32` |
| `fitWorkLen` | `n`, `p` | Length in values of the work buffer of a polynomial or multiple fit. (Double) | `rm_stats_fit_work_len` |
| `gTestGof` | `observed`, `expected`, `estimatedParameters` | G test of goodness of fit of counts to expected counts. (Double and Float) | `rm_stats_g_test_gof`, `rm_stats_g_test_gof_f32` |
| `gTestIndependence` | `table`, `rows`, `cols` | G test of independence of a row-major table. (Double and Float; Float form `gTestIndependenceF32`) | `rm_stats_g_test_independence`, `rm_stats_g_test_independence_f32` |
| `generalizedKendall` | `x`, `xDetected`, `xCensoring`, `y`, `yDetected`, `yCensoring`, `alternative` | Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value. (Double and Float) | `rm_stats_generalized_kendall`, `rm_stats_generalized_kendall_f32` |
| `hedgesG` | `x`, `y` | Hedges g effect size of two samples, unitless. (Double and Float) | `rm_stats_hedges_g`, `rm_stats_hedges_g_f32` |
| `histogramCounts` | `data`, `edges`, `counts`, `inside` | Histogram counts for the bin edges; inside is the number of values inside the edges. (Double and Float) | `rm_stats_histogram_counts`, `rm_stats_histogram_counts_f32` |
| `histogramDensity` | `data`, `edges`, `counts`, `density` | Histogram density for the bin edges, in 1 per unit of the data. (Double and Float) | `rm_stats_histogram_density`, `rm_stats_histogram_density_f32` |
| `histogramEqualCounts` | `data`, `lo`, `hi`, `bins`, `counts`, `inside` | Histogram counts for equal bins from lo to hi; inside is the number of values inside. (Double and Float) | `rm_stats_histogram_equal_counts`, `rm_stats_histogram_equal_counts_f32` |
| `histogramEqualDensity` | `data`, `lo`, `hi`, `bins`, `counts`, `density` | Histogram density for equal bins from lo to hi, in 1 per unit of the data. (Double and Float) | `rm_stats_histogram_equal_density`, `rm_stats_histogram_equal_density_f32` |
| `histogramWeighted` | `data`, `weights`, `edges`, `sums` | Weighted histogram sums; the result is the total weight inside the edges. (Double and Float) | `rm_stats_histogram_weighted`, `rm_stats_histogram_weighted_f32` |
| `histogramWeightedDensity` | `data`, `weights`, `edges`, `density` | Weighted histogram density for the bin edges, in 1 per unit of the data. (Double and Float) | `rm_stats_histogram_weighted_density`, `rm_stats_histogram_weighted_density_f32` |
| `hodgesLehmann` | `data`, `scratch` | Hodges-Lehmann location, in the unit of the data. (Double and Float) | `rm_stats_hodges_lehmann`, `rm_stats_hodges_lehmann_f32` |
| `hodgesLehmannShift` | `x`, `y`, `scratch` | Hodges-Lehmann shift of two samples, in the unit of the data. (Double and Float) | `rm_stats_hodges_lehmann_shift`, `rm_stats_hodges_lehmann_shift_f32` |
| `iqr` | `data`, `kind` | Interquartile range, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_iqr`, `rm_stats_iqr_f32` |
| `kaplanMeier` | `values`, `detected`, `censoring`, `order`, `outValues`, `outCdf`, `outVariance` | Product-limit estimate: steps written to the three output buffers and a summary. (Double and Float) | `rm_stats_kaplan_meier`, `rm_stats_kaplan_meier_f32` |
| `kaplanMeierAt` | `t`, `stepsValues`, `stepsCdf`, `belowFirst` | Product-limit estimate of P(X &lt; t), unitless. (Double and Float) | `rm_stats_kaplan_meier_at`, `rm_stats_kaplan_meier_at_f32` |
| `kaplanMeierInterval` | `cdf`, `variance`, `censoring`, `level` | Confidence interval of a product-limit value, unitless. (Double and Float) | `rm_stats_kaplan_meier_interval`, `rm_stats_kaplan_meier_interval_f32` |
| `kaplanMeierMean` | `values`, `detected`, `censoring`, `order` | Mean of the product-limit estimate and the variance of the mean. (Double and Float) | `rm_stats_kaplan_meier_mean`, `rm_stats_kaplan_meier_mean_f32` |
| `kaplanMeierQuantile` | `p`, `stepsValues`, `stepsCdf`, `belowFirst` | Quantile of the product-limit estimate, in the unit of the data. (Double and Float) | `rm_stats_kaplan_meier_quantile`, `rm_stats_kaplan_meier_quantile_f32` |
| `kdeGaussian` | `data`, `bandwidth`, `at` | Gaussian kernel density at one point, in 1 per unit of the data. (Double and Float) | `rm_stats_kde_gaussian`, `rm_stats_kde_gaussian_f32` |
| `kdeGaussianCdf` | `data`, `bandwidth`, `at` | Gaussian kernel cumulative distribution at one point, unitless. (Double and Float) | `rm_stats_kde_gaussian_cdf`, `rm_stats_kde_gaussian_cdf_f32` |
| `kendallTauB` | `x`, `y` | Kendall tau-b, unitless. (Double and Float) | `rm_stats_kendall_tau_b`, `rm_stats_kendall_tau_b_f32` |
| `kendallTauBMerge` | `x`, `y`, `scratch` | Kendall tau-b by merge counting, unitless. (Double and Float) | `rm_stats_kendall_tau_b_merge`, `rm_stats_kendall_tau_b_merge_f32` |
| `kolmogorovExactSf` | `n`, `d`, `scratch` | Exact Kolmogorov tail probability of n values at distance d, unitless. (Double and Float) | `rm_stats_kolmogorov_exact_sf`, `rm_stats_kolmogorov_exact_sf_f32` |
| `kolmogorovSf` | `x` | Kolmogorov limit-law tail probability, unitless. (Double and Float) | `rm_stats_kolmogorov_sf`, `rm_stats_kolmogorov_sf_f32` |
| `kruskalWallis` | `values`, `sizes`, `groupCount`, `scratch`, `order` | Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes. (Double and Float) | `rm_stats_kruskal_wallis`, `rm_stats_kruskal_wallis_f32` |
| `ksOneSample` | `cdfValues`, `method`, `scratch` | Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value. (Double and Float) | `rm_stats_ks_one_sample`, `rm_stats_ks_one_sample_f32` |
| `ksOneSampleWorkLen` | `n` | Length in values of the scratch buffer of the exact one-sample KS test. (Double) | `rm_stats_ks_one_sample_work_len` |
| `ksTwoSample` | `x`, `y`, `method`, `scratch` | Kolmogorov-Smirnov two-sample test: statistic and p-value. (Double and Float) | `rm_stats_ks_two_sample`, `rm_stats_ks_two_sample_f32` |
| `kuiperOneSample` | `cdfValues` | Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value. (Double and Float) | `rm_stats_kuiper_one_sample`, `rm_stats_kuiper_one_sample_f32` |
| `kuiperSf` | `x` | Kuiper limit-law tail probability, unitless. (Double and Float) | `rm_stats_kuiper_sf`, `rm_stats_kuiper_sf_f32` |
| `kuiperTwoSample` | `x`, `y`, `scratch` | Kuiper two-sample test: statistic and p-value. (Double and Float) | `rm_stats_kuiper_two_sample`, `rm_stats_kuiper_two_sample_f32` |
| `kurtosis` | `data`, `bias` | Excess kurtosis, unitless. (Double and Float) | `rm_stats_kurtosis`, `rm_stats_kurtosis_f32` |
| `levene` | `values`, `sizes`, `groupCount`, `centre`, `trim`, `work` | Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values. (Double and Float) | `rm_stats_levene`, `rm_stats_levene_f32` |
| `linearBand` | `x`, `y`, `at`, `level` | Fitted value at one x with confidence and prediction limits, in the unit of y. (Double and Float) | `rm_stats_linear_band`, `rm_stats_linear_band_f32` |
| `linearFit` | `x`, `y` | Straight-line fit of y on x: slope, intercept, errors, r squared and slope test. (Double and Float) | `rm_stats_linear_fit`, `rm_stats_linear_fit_f32` |
| `linearFitOrigin` | `x`, `y` | Fit of a line through the origin: slope, error, r squared and slope test. (Double and Float) | `rm_stats_linear_fit_origin`, `rm_stats_linear_fit_origin_f32` |
| `linearFitWeighted` | `x`, `y`, `weights` | Weighted straight-line fit of y on x; the weights are not negative. (Double and Float) | `rm_stats_linear_fit_weighted`, `rm_stats_linear_fit_weighted_f32` |
| `ljungBox` | `data`, `maxLag` | Ljung-Box statistic for lags 1 to `max_lag`, unitless. (Double and Float) | `rm_stats_ljung_box`, `rm_stats_ljung_box_f32` |
| `logrankTest` | `x`, `xDetected`, `y`, `yDetected`, `censoring`, `weight`, `alternative`, `order` | Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value. (Double and Float) | `rm_stats_logrank_test`, `rm_stats_logrank_test_f32` |
| `mad` | `data`, `scratch` | Median absolute deviation, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_mad`, `rm_stats_mad_f32` |
| `madNormal` | `data`, `scratch` | Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_mad_normal`, `rm_stats_mad_normal_f32` |
| `mannWhitney` | `x`, `y`, `alternative`, `method`, `continuity`, `scratch` | Mann-Whitney U statistic and p-value. (Double and Float) | `rm_stats_mann_whitney`, `rm_stats_mann_whitney_f32` |
| `mcnemar` | `b`, `cc`, `exact` | Paired-count test of the discordant counts b and c; exact is 0 or 1. (Double and Float; Float form `mcnemarF32`) | `rm_stats_mcnemar`, `rm_stats_mcnemar_f32` |
| `mean` | `data` | Arithmetic mean, in the unit of the data. (Double and Float) | `rm_stats_mean`, `rm_stats_mean_f32` |
| `median` | `data` | Median, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_median`, `rm_stats_median_f32` |
| `multiFit` | `design`, `columns`, `y`, `work`, `coef`, `se` | Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers. (Double and Float) | `rm_stats_multi_fit`, `rm_stats_multi_fit_f32` |
| `pAdjust` | `p`, `method`, `out`, `work` | Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by. (Double and Float) | `rm_stats_p_adjust`, `rm_stats_p_adjust_f32` |
| `pearson` | `x`, `y` | Pearson correlation, unitless. (Double and Float) | `rm_stats_pearson`, `rm_stats_pearson_f32` |
| `pearsonTest` | `x`, `y`, `alternative` | Pearson correlation and p-value, both unitless. (Double and Float) | `rm_stats_pearson_test`, `rm_stats_pearson_test_f32` |
| `phiCoefficient` | `a`, `b`, `cc`, `d` | Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless. (Double and Float; Float form `phiCoefficientF32`) | `rm_stats_phi_coefficient`, `rm_stats_phi_coefficient_f32` |
| `polyFit` | `x`, `y`, `degree`, `center`, `work`, `coef`, `se` | Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers. (Double and Float) | `rm_stats_poly_fit`, `rm_stats_poly_fit_f32` |
| `qn` | `data`, `scratch` | Qn scale, in the unit of the data. (Double and Float) | `rm_stats_qn`, `rm_stats_qn_f32` |
| `quantile` | `data`, `p`, `kind` | Quantile, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_quantile`, `rm_stats_quantile_f32` |
| `quantileSorted` | `sorted`, `p`, `kind` | Quantile of sorted data, in the unit of the data. (Double and Float) | `rm_stats_quantile_sorted`, `rm_stats_quantile_sorted_f32` |
| `rank` | `data`, `method`, `order`, `out` | Ranks of the data; the order buffer and the output both hold one value per datum. (Double and Float) | `rm_stats_rank`, `rm_stats_rank_f32` |
| `ratioOfMeans` | `x`, `y`, `variances`, `confidence` | Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which. (Double and Float) | `rm_stats_ratio_of_means`, `rm_stats_ratio_of_means_f32` |
| `ratioOfMeansFromSummary` | `mean1`, `sd1`, `n1`, `mean2`, `sd2`, `n2`, `variances`, `confidence` | Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which. (Double and Float) | `rm_stats_ratio_of_means_from_summary`, `rm_stats_ratio_of_means_from_summary_f32` |
| `ratioOfMeansPaired` | `x`, `y`, `confidence` | Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which. (Double and Float) | `rm_stats_ratio_of_means_paired`, `rm_stats_ratio_of_means_paired_f32` |
| `reject` | `p`, `alpha`, `method`, `flags`, `work` | Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected. (Double and Float) | `rm_stats_reject`, `rm_stats_reject_f32` |
| `skewness` | `data`, `bias` | Skewness, unitless. (Double and Float) | `rm_stats_skewness`, `rm_stats_skewness_f32` |
| `sn` | `data`, `scratch` | Sn scale, in the unit of the data. (Double and Float) | `rm_stats_sn`, `rm_stats_sn_f32` |
| `sortValues` | `data` | Sort the values in place, ascending. (Double and Float) | `rm_stats_sort_values`, `rm_stats_sort_values_f32` |
| `spearman` | `x`, `y`, `scratch` | Spearman rank correlation, unitless. (Double and Float) | `rm_stats_spearman`, `rm_stats_spearman_f32` |
| `spearmanTest` | `x`, `y`, `alternative`, `scratch` | Spearman correlation and p-value, both unitless. (Double and Float) | `rm_stats_spearman_test`, `rm_stats_spearman_test_f32` |
| `tTestOneSample` | `x`, `mu0`, `confidence` | One-sample t test of a mean against mu0; confidence is a fraction. (Double and Float) | `rm_stats_t_test_one_sample`, `rm_stats_t_test_one_sample_f32` |
| `tTestOneSampleFromSummary` | `mean`, `sd`, `n`, `mu0`, `confidence` | One-sample t test from the mean, standard deviation and count. (Double and Float) | `rm_stats_t_test_one_sample_from_summary`, `rm_stats_t_test_one_sample_from_summary_f32` |
| `tTestPaired` | `x`, `y`, `confidence` | Paired t test of x minus y; confidence is a fraction. (Double and Float) | `rm_stats_t_test_paired`, `rm_stats_t_test_paired_f32` |
| `tTestTwoSample` | `x`, `y`, `variances`, `confidence` | Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction. (Double and Float) | `rm_stats_t_test_two_sample`, `rm_stats_t_test_two_sample_f32` |
| `tTestTwoSampleFromSummary` | `mean1`, `sd1`, `n1`, `mean2`, `sd2`, `n2`, `variances`, `confidence` | Two-sample t test from the means, standard deviations and counts. (Double and Float) | `rm_stats_t_test_two_sample_from_summary`, `rm_stats_t_test_two_sample_from_summary_f32` |
| `theilSen` | `x`, `y`, `level`, `work` | Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten. (Double and Float) | `rm_stats_theil_sen`, `rm_stats_theil_sen_f32` |
| `theilSenWorkLen` | `n` | Length in values of the work buffer of a Theil-Sen fit. (Double) | `rm_stats_theil_sen_work_len` |
| `trimmedMean` | `data`, `proportion` | Trimmed mean, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_trimmed_mean`, `rm_stats_trimmed_mean_f32` |
| `variance` | `data`, `bias` | Variance, in the squared unit of the data. (Double and Float) | `rm_stats_variance`, `rm_stats_variance_f32` |
| `version` | none | Native library version. (Double) | `rm_stats_version` |
| `weightedMean` | `data`, `weights` | Weighted mean, in the unit of the data. (Double and Float) | `rm_stats_weighted_mean`, `rm_stats_weighted_mean_f32` |
| `weightedMedian` | `data`, `weights` | Weighted median, in the unit of the data; reorders both inputs. (Double and Float) | `rm_stats_weighted_median`, `rm_stats_weighted_median_f32` |
| `weightedQuantile` | `data`, `weights`, `p` | Weighted quantile, in the unit of the data; reorders both inputs. (Double and Float) | `rm_stats_weighted_quantile`, `rm_stats_weighted_quantile_f32` |
| `weightedQuantileSorted` | `sorted`, `weights`, `p` | Weighted quantile of sorted data, in the unit of the data. (Double and Float) | `rm_stats_weighted_quantile_sorted`, `rm_stats_weighted_quantile_sorted_f32` |
| `weightedVariance` | `data`, `weights` | Weighted variance, in the squared unit of the data. (Double and Float) | `rm_stats_weighted_variance`, `rm_stats_weighted_variance_f32` |
| `weightedVarianceFrequency` | `data`, `weights` | Frequency-weighted variance, in the squared unit of the data. (Double and Float) | `rm_stats_weighted_variance_frequency`, `rm_stats_weighted_variance_frequency_f32` |
| `weightedVarianceReliability` | `data`, `weights` | Reliability-weighted variance, in the squared unit of the data. (Double and Float) | `rm_stats_weighted_variance_reliability`, `rm_stats_weighted_variance_reliability_f32` |
| `wilcoxon` | `data`, `zero`, `alternative`, `method`, `continuity`, `scratch` | Wilcoxon signed-rank statistic and p-value. (Double and Float) | `rm_stats_wilcoxon`, `rm_stats_wilcoxon_f32` |
| `winsorizedMean` | `data`, `proportion` | Winsorized mean, in the unit of the data; sorts the data in place. (Double and Float) | `rm_stats_winsorized_mean`, `rm_stats_winsorized_mean_f32` |
| `ExponentialMoments.count` | none | Number of values pushed. (Double) | `rm_stats_exponential_moments_count` |
| `ExponentialMoments.mean` | none | Exponentially weighted mean, in the unit of the data. (Double) | `rm_stats_exponential_moments_mean` |
| `ExponentialMoments.push` | `x` | Add one finite value. (Double) | `rm_stats_exponential_moments_push` |
| `ExponentialMoments.pushArray` | `data` | Add `data_len` finite values in order. (Double) | `rm_stats_exponential_moments_push_array` |
| `ExponentialMoments.standardDeviation` | none | Exponentially weighted standard deviation, in the unit of the data. (Double) | `rm_stats_exponential_moments_standard_deviation` |
| `ExponentialMoments.variance` | none | Exponentially weighted variance, in the squared unit. (Double) | `rm_stats_exponential_moments_variance` |
| `ExponentialMomentsF32.count` | none | Number of values pushed. (Double) | `rm_stats_exponential_moments_count_f32` |
| `ExponentialMomentsF32.mean` | none | Exponentially weighted mean, in the unit of the data. (Double) | `rm_stats_exponential_moments_mean_f32` |
| `ExponentialMomentsF32.push` | `x` | Add one finite value. (Double) | `rm_stats_exponential_moments_push_f32` |
| `ExponentialMomentsF32.pushArray` | `data` | Add `data_len` finite values in order. (Double) | `rm_stats_exponential_moments_push_array_f32` |
| `ExponentialMomentsF32.standardDeviation` | none | Exponentially weighted standard deviation, in the unit of the data. (Double) | `rm_stats_exponential_moments_standard_deviation_f32` |
| `ExponentialMomentsF32.variance` | none | Exponentially weighted variance, in the squared unit. (Double) | `rm_stats_exponential_moments_variance_f32` |
| `QuantileSketch.merge` | `other` | Add the counts of another sketch with equal error, range and length. (Double) | `rm_stats_running_sketch_merge` |
| `QuantileSketch.pushArray` | `data` | Add finite values; a failing value stops the call before any change. (Double) | `rm_stats_running_sketch_push_array` |
| `QuantileSketch.pushArraySkipping` | `data` | Add the finite values and ignore the others. (Double) | `rm_stats_running_sketch_push_array`, `rm_stats_running_sketch_push_array_skipping` |
| `QuantileSketch.quantile` | `q` | Quantile of the values. (Double) | `rm_stats_running_sketch_quantile` |
| `QuantileSketchF32.merge` | `other` | Add the counts of another sketch with equal error, range and length. (Double) | `rm_stats_running_sketch_merge_f32` |
| `QuantileSketchF32.pushArray` | `data` | Add finite values; a failing value stops the call before any change. (Double) | `rm_stats_running_sketch_push_array_f32` |
| `QuantileSketchF32.pushArraySkipping` | `data` | Add the finite values and ignore the others. (Double) | `rm_stats_running_sketch_push_array_f32`, `rm_stats_running_sketch_push_array_skipping_f32` |
| `QuantileSketchF32.quantile` | `q` | Quantile of the values. (Double) | `rm_stats_running_sketch_quantile_f32` |
| `RunningCovariance.correlation` | none | Pearson correlation of the pairs, unitless. (Double) | `rm_stats_running_covariance_correlation` |
| `RunningCovariance.count` | none | Number of pairs pushed. (Double) | `rm_stats_running_covariance_count` |
| `RunningCovariance.covariance` | none | Sample covariance, in the product of the units of x and y. (Double) | `rm_stats_running_covariance_covariance` |
| `RunningCovariance.intercept` | none | Least squares intercept of y on x, in the unit of y. (Double) | `rm_stats_running_covariance_intercept` |
| `RunningCovariance.merge` | `other` | Merge the state `other` into `state`. (Double) | `rm_stats_running_covariance_merge` |
| `RunningCovariance.push` | `x`, `y` | Add one pair of finite values. (Double) | `rm_stats_running_covariance_push` |
| `RunningCovariance.pushArray` | `x`, `y` | Add `x_len` pairs; the two lengths must be equal. (Double) | `rm_stats_running_covariance_push_array` |
| `RunningCovariance.slope` | none | Least squares slope of y on x, in the unit of y per unit of x. (Double) | `rm_stats_running_covariance_slope` |
| `RunningCovarianceF32.correlation` | none | Pearson correlation of the pairs, unitless. (Double) | `rm_stats_running_covariance_correlation_f32` |
| `RunningCovarianceF32.count` | none | Number of pairs pushed. (Double) | `rm_stats_running_covariance_count_f32` |
| `RunningCovarianceF32.covariance` | none | Sample covariance, in the product of the units of x and y. (Double) | `rm_stats_running_covariance_covariance_f32` |
| `RunningCovarianceF32.intercept` | none | Least squares intercept of y on x, in the unit of y. (Double) | `rm_stats_running_covariance_intercept_f32` |
| `RunningCovarianceF32.merge` | `other` | Merge the state `other` into `state`. (Double) | `rm_stats_running_covariance_merge_f32` |
| `RunningCovarianceF32.push` | `x`, `y` | Add one pair of finite values. (Double) | `rm_stats_running_covariance_push_f32` |
| `RunningCovarianceF32.pushArray` | `x`, `y` | Add `x_len` pairs; the two lengths must be equal. (Double) | `rm_stats_running_covariance_push_array_f32` |
| `RunningCovarianceF32.slope` | none | Least squares slope of y on x, in the unit of y per unit of x. (Double) | `rm_stats_running_covariance_slope_f32` |
| `RunningHistogram.counts` | none | Count of each bin. (Double) | none |
| `RunningHistogram.merge` | `other` | Add the counts of another histogram with equal edges. (Double) | `rm_stats_running_histogram_merge` |
| `RunningHistogram.pushArray` | `data` | Add finite values; a failing value stops the call before any change. (Double) | `rm_stats_running_histogram_push_array` |
| `RunningHistogram.pushArraySkipping` | `data` | Add the finite values and ignore the others. (Double) | `rm_stats_running_histogram_push_array`, `rm_stats_running_histogram_push_array_skipping` |
| `RunningHistogram.quantileBins` | `q` | Lower and upper edge of the bin that holds the quantile. (Double) | `rm_stats_running_histogram_quantile_bins` |
| `RunningHistogramF32.counts` | none | Count of each bin. (Double) | none |
| `RunningHistogramF32.merge` | `other` | Add the counts of another histogram with equal edges. (Double) | `rm_stats_running_histogram_merge_f32` |
| `RunningHistogramF32.pushArray` | `data` | Add finite values; a failing value stops the call before any change. (Double) | `rm_stats_running_histogram_push_array_f32` |
| `RunningHistogramF32.pushArraySkipping` | `data` | Add the finite values and ignore the others. (Double) | `rm_stats_running_histogram_push_array_f32`, `rm_stats_running_histogram_push_array_skipping_f32` |
| `RunningHistogramF32.quantileBins` | `q` | Lower and upper edge of the bin that holds the quantile. (Double) | `rm_stats_running_histogram_quantile_bins_f32` |
| `RunningMoments.count` | none | Number of values pushed. (Double) | `rm_stats_running_moments_count` |
| `RunningMoments.kurtosis` | `bias` | Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. (Double) | `rm_stats_running_moments_kurtosis` |
| `RunningMoments.max` | none | Largest value, in the unit of the data. (Double) | `rm_stats_running_moments_max` |
| `RunningMoments.mean` | none | Mean, in the unit of the data. (Double) | `rm_stats_running_moments_mean` |
| `RunningMoments.merge` | `other` | Merge the state `other` into `state`, as if its values had been pushed. (Double) | `rm_stats_running_moments_merge` |
| `RunningMoments.min` | none | Smallest value, in the unit of the data. (Double) | `rm_stats_running_moments_min` |
| `RunningMoments.push` | `x` | Add one finite value, in the unit of the data. (Double) | `rm_stats_running_moments_push` |
| `RunningMoments.pushArray` | `data` | Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. (Double) | `rm_stats_running_moments_push_array` |
| `RunningMoments.skewness` | `bias` | Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. (Double) | `rm_stats_running_moments_skewness` |
| `RunningMoments.standardDeviation` | none | Sample standard deviation, in the unit of the data. (Double) | `rm_stats_running_moments_standard_deviation` |
| `RunningMoments.standardError` | none | Standard error of the mean, in the unit of the data. (Double) | `rm_stats_running_moments_standard_error` |
| `RunningMoments.variance` | none | Sample variance (divisor n - 1), in the squared unit. (Double) | `rm_stats_running_moments_variance` |
| `RunningMoments.variancePopulation` | none | Population variance (divisor n), in the squared unit. (Double) | `rm_stats_running_moments_variance_population` |
| `RunningMomentsF32.count` | none | Number of values pushed. (Double) | `rm_stats_running_moments_count_f32` |
| `RunningMomentsF32.kurtosis` | `bias` | Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. (Double) | `rm_stats_running_moments_kurtosis_f32` |
| `RunningMomentsF32.max` | none | Largest value, in the unit of the data. (Double) | `rm_stats_running_moments_max_f32` |
| `RunningMomentsF32.mean` | none | Mean, in the unit of the data. (Double) | `rm_stats_running_moments_mean_f32` |
| `RunningMomentsF32.merge` | `other` | Merge the state `other` into `state`, as if its values had been pushed. (Double) | `rm_stats_running_moments_merge_f32` |
| `RunningMomentsF32.min` | none | Smallest value, in the unit of the data. (Double) | `rm_stats_running_moments_min_f32` |
| `RunningMomentsF32.push` | `x` | Add one finite value, in the unit of the data. (Double) | `rm_stats_running_moments_push_f32` |
| `RunningMomentsF32.pushArray` | `data` | Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. (Double) | `rm_stats_running_moments_push_array_f32` |
| `RunningMomentsF32.skewness` | `bias` | Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. (Double) | `rm_stats_running_moments_skewness_f32` |
| `RunningMomentsF32.standardDeviation` | none | Sample standard deviation, in the unit of the data. (Double) | `rm_stats_running_moments_standard_deviation_f32` |
| `RunningMomentsF32.standardError` | none | Standard error of the mean, in the unit of the data. (Double) | `rm_stats_running_moments_standard_error_f32` |
| `RunningMomentsF32.variance` | none | Sample variance (divisor n - 1), in the squared unit. (Double) | `rm_stats_running_moments_variance_f32` |
| `RunningMomentsF32.variancePopulation` | none | Population variance (divisor n), in the squared unit. (Double) | `rm_stats_running_moments_variance_population_f32` |
| `RunningWeighted.count` | none | Number of values pushed. (Double) | `rm_stats_running_weighted_count` |
| `RunningWeighted.mean` | none | Weighted mean, in the unit of the data. (Double) | `rm_stats_running_weighted_mean` |
| `RunningWeighted.merge` | `other` | Merge the state `other` into `state`. (Double) | `rm_stats_running_weighted_merge` |
| `RunningWeighted.push` | `x`, `w` | Add one finite value with a finite weight above or equal to zero. (Double) | `rm_stats_running_weighted_push` |
| `RunningWeighted.pushArray` | `x`, `w` | Add `x_len` values with their weights; the two lengths must be equal. (Double) | `rm_stats_running_weighted_push_array` |
| `RunningWeighted.sumOfWeights` | none | Sum of the weights. (Double) | `rm_stats_running_weighted_sum_of_weights` |
| `RunningWeighted.variance` | none | Weighted variance (weighted sum divided by the sum of weights), in the squared unit. (Double) | `rm_stats_running_weighted_variance` |
| `RunningWeightedF32.count` | none | Number of values pushed. (Double) | `rm_stats_running_weighted_count_f32` |
| `RunningWeightedF32.mean` | none | Weighted mean, in the unit of the data. (Double) | `rm_stats_running_weighted_mean_f32` |
| `RunningWeightedF32.merge` | `other` | Merge the state `other` into `state`. (Double) | `rm_stats_running_weighted_merge_f32` |
| `RunningWeightedF32.push` | `x`, `w` | Add one finite value with a finite weight above or equal to zero. (Double) | `rm_stats_running_weighted_push_f32` |
| `RunningWeightedF32.pushArray` | `x`, `w` | Add `x_len` values with their weights; the two lengths must be equal. (Double) | `rm_stats_running_weighted_push_array_f32` |
| `RunningWeightedF32.sumOfWeights` | none | Sum of the weights. (Double) | `rm_stats_running_weighted_sum_of_weights_f32` |
| `RunningWeightedF32.variance` | none | Weighted variance (weighted sum divided by the sum of weights), in the squared unit. (Double) | `rm_stats_running_weighted_variance_f32` |
| `rm_stats_anderson_darling_sf_at_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_anderson_darling_sf_at_i64` |
| `rm_stats_anderson_darling_sf_at_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_anderson_darling_sf_at_ratio` |
| `rm_stats_anderson_darling_sf_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_anderson_darling_sf_i64` |
| `rm_stats_anderson_darling_sf_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_anderson_darling_sf_ratio` |
| `rm_stats_fisher_odds_ratio_interval_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_fisher_odds_ratio_interval_i64` |
| `rm_stats_fisher_odds_ratio_interval_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_fisher_odds_ratio_interval_ratio` |
| `rm_stats_kaplan_meier_interval_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_kaplan_meier_interval_i64` |
| `rm_stats_kaplan_meier_interval_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_kaplan_meier_interval_ratio` |
| `rm_stats_kolmogorov_sf_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_kolmogorov_sf_i64` |
| `rm_stats_kolmogorov_sf_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_kolmogorov_sf_ratio` |
| `rm_stats_kuiper_sf_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_kuiper_sf_i64` |
| `rm_stats_kuiper_sf_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_kuiper_sf_ratio` |
| `rm_stats_t_test_one_sample_from_summary_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_t_test_one_sample_from_summary_i64` |
| `rm_stats_t_test_one_sample_from_summary_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_t_test_one_sample_from_summary_ratio` |
| `rm_stats_t_test_two_sample_from_summary_i64` | none | Not in this package: the Java package has no call for it. | `rm_stats_t_test_two_sample_from_summary_i64` |
| `rm_stats_t_test_two_sample_from_summary_ratio` | none | Not in this package: the Java package has no call for it. | `rm_stats_t_test_two_sample_from_summary_ratio` |

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp

### anovaOneWay

`anovaOneWay(values: double[], sizes: long[], groupCount: long)`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Result:** One-way analysis of variance; values are the groups end to end, sizes their lengths.

### anovaOneWayFromSummary

`anovaOneWayFromSummary(n: long[], mean: double[], sd: double[], groupCount: long)`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Result:** One-way analysis of variance from counts, means and standard deviations.

### bartlett

`bartlett(values: double[], sizes: long[], groupCount: long)`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Result:** Bartlett test of equal variances.

### bartlettFromSummary

`bartlettFromSummary(n: long[], variance: double[], groupCount: long)`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Result:** Bartlett test from counts and variances.

### brownForsythe

`brownForsythe(values: double[], sizes: long[], groupCount: long, work: double[])`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Result:** Brown-Forsythe test (Levene about the median); work holds N values.

### chiSquareGof

`chiSquareGof(observed: long[], expected: double[], estimatedParameters: long)`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Result:** Chi-square goodness of fit of counts to expected counts.

### chiSquareGofUniform

`chiSquareGofUniform(observed: long[])`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Result:** Chi-square goodness of fit of counts to equal expected counts.

### chiSquareIndependence

`chiSquareIndependence(table: long[], rows: long, cols: long, yates: int)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Result:** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).

### cohenD

`cohenD(x: double[], y: double[])`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Result:** Cohen d effect size of two samples, unitless.

### cramersV

`cramersV(table: long[], rows: long, cols: long)`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Result:** Cramer's V of a row-major table, unitless.

### expectedCounts

`expectedCounts(table: long[], rows: long, cols: long, out: double[])`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Result:** Expected counts of a row-major table; out holds rows times cols values.

### fTestVariances

`fTestVariances(x: double[], y: double[])`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Result:** F test of two variances.

### fisherConditionalOddsRatio

`fisherConditionalOddsRatio(table: long[])`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Result:** Conditional odds ratio of a 2 by 2 table, unitless.

### fisherExact

`fisherExact(table: long[], alternative: int)`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Result:** Fisher exact test of a 2 by 2 table: odds ratio and p-value.

### fisherOddsRatioInterval

`fisherOddsRatioInterval(table: long[], confidence: double, alternative: int)`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Result:** Odds ratio interval of a 2 by 2 table, unitless.

### gTestGof

`gTestGof(observed: long[], expected: double[], estimatedParameters: long)`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Result:** G test of goodness of fit of counts to expected counts.

### gTestIndependence

`gTestIndependence(table: long[], rows: long, cols: long)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Result:** G test of independence of a row-major table.

### generalizedKendall

`generalizedKendall(x: double[], xDetected: byte[], xCensoring: int, y: double[], yDetected: byte[], yCensoring: int, alternative: int)`

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Result:** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.

### hedgesG

`hedgesG(x: double[], y: double[])`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Result:** Hedges g effect size of two samples, unitless.

### hodgesLehmann

`hodgesLehmann(data: double[], scratch: double[])`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Result:** Hodges-Lehmann location, in the unit of the data.

### hodgesLehmannShift

`hodgesLehmannShift(x: double[], y: double[], scratch: double[])`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Result:** Hodges-Lehmann shift of two samples, in the unit of the data.

### iqr

`iqr(data: double[], kind: int)`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Result:** Interquartile range, in the unit of the data; sorts the data in place.

### kaplanMeier

`kaplanMeier(values: double[], detected: byte[], censoring: int, order: long[], outValues: double[], outCdf: double[], outVariance: double[])`

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Result:** Product-limit estimate: steps written to the three output buffers and a summary.

### kaplanMeierAt

`kaplanMeierAt(t: double, stepsValues: double[], stepsCdf: double[], belowFirst: double)`

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Result:** Product-limit estimate of P(X &lt; t), unitless.

### kaplanMeierInterval

`kaplanMeierInterval(cdf: double, variance: double, censoring: int, level: double)`

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Result:** Confidence interval of a product-limit value, unitless.

### kaplanMeierMean

`kaplanMeierMean(values: double[], detected: byte[], censoring: int, order: long[])`

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Result:** Mean of the product-limit estimate and the variance of the mean.

### kaplanMeierQuantile

`kaplanMeierQuantile(p: double, stepsValues: double[], stepsCdf: double[], belowFirst: double)`

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Result:** Quantile of the product-limit estimate, in the unit of the data.

### kendallTauB

`kendallTauB(x: double[], y: double[])`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Result:** Kendall tau-b, unitless.

### kendallTauBMerge

`kendallTauBMerge(x: double[], y: double[], scratch: double[])`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Result:** Kendall tau-b by merge counting, unitless.

### kruskalWallis

`kruskalWallis(values: double[], sizes: long[], groupCount: long, scratch: double[], order: long[])`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Result:** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.

### kurtosis

`kurtosis(data: double[], bias: int)`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Result:** Excess kurtosis, unitless.

### levene

`levene(values: double[], sizes: long[], groupCount: long, centre: int, trim: double, work: double[])`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Result:** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.

### logrankTest

`logrankTest(x: double[], xDetected: byte[], y: double[], yDetected: byte[], censoring: int, weight: int, alternative: int, order: long[])`

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Result:** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.

### mad

`mad(data: double[], scratch: double[])`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Result:** Median absolute deviation, in the unit of the data; sorts the data in place.

### madNormal

`madNormal(data: double[], scratch: double[])`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Result:** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.

### mannWhitney

`mannWhitney(x: double[], y: double[], alternative: int, method: int, continuity: int, scratch: double[])`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Result:** Mann-Whitney U statistic and p-value.

### mcnemar

`mcnemar(b: long, cc: long, exact: int)`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Result:** Paired-count test of the discordant counts b and c; exact is 0 or 1.

### mean

`mean(data: double[])`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Result:** Arithmetic mean, in the unit of the data.

### median

`median(data: double[])`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Result:** Median, in the unit of the data; sorts the data in place.

### pAdjust

`pAdjust(p: double[], method: int, out: double[], work: long[])`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Result:** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.

### pearson

`pearson(x: double[], y: double[])`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Result:** Pearson correlation, unitless.

### pearsonTest

`pearsonTest(x: double[], y: double[], alternative: int)`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Result:** Pearson correlation and p-value, both unitless.

### phiCoefficient

`phiCoefficient(a: long, b: long, cc: long, d: long)`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Result:** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.

### qn

`qn(data: double[], scratch: double[])`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Result:** Qn scale, in the unit of the data.

### quantile

`quantile(data: double[], p: double, kind: int)`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Result:** Quantile, in the unit of the data; sorts the data in place.

### quantileSorted

`quantileSorted(sorted: double[], p: double, kind: int)`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Result:** Quantile of sorted data, in the unit of the data.

### rank

`rank(data: double[], method: int, order: long[], out: double[])`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Result:** Ranks of the data; the order buffer and the output both hold one value per datum.

### reject

`reject(p: double[], alpha: double, method: int, flags: byte[], work: long[])`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Result:** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.

### skewness

`skewness(data: double[], bias: int)`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Result:** Skewness, unitless.

### sn

`sn(data: double[], scratch: double[])`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Result:** Sn scale, in the unit of the data.

### sortValues

`sortValues(data: double[])`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Result:** Sort the values in place, ascending.

### spearman

`spearman(x: double[], y: double[], scratch: double[])`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Result:** Spearman rank correlation, unitless.

### spearmanTest

`spearmanTest(x: double[], y: double[], alternative: int, scratch: double[])`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Result:** Spearman correlation and p-value, both unitless.

### tTestOneSample

`tTestOneSample(x: double[], mu0: double, confidence: double)`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Result:** One-sample t test of a mean against mu0; confidence is a fraction.

### tTestOneSampleFromSummary

`tTestOneSampleFromSummary(mean: double, sd: double, n: long, mu0: double, confidence: double)`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Result:** One-sample t test from the mean, standard deviation and count.

### tTestPaired

`tTestPaired(x: double[], y: double[], confidence: double)`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Result:** Paired t test of x minus y; confidence is a fraction.

### tTestTwoSample

`tTestTwoSample(x: double[], y: double[], variances: int, confidence: double)`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Result:** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.

### tTestTwoSampleFromSummary

`tTestTwoSampleFromSummary(mean1: double, sd1: double, n1: long, mean2: double, sd2: double, n2: long, variances: int, confidence: double)`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Result:** Two-sample t test from the means, standard deviations and counts.

### trimmedMean

`trimmedMean(data: double[], proportion: double)`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Result:** Trimmed mean, in the unit of the data; sorts the data in place.

### variance

`variance(data: double[], bias: int)`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Result:** Variance, in the squared unit of the data.

### weightedMean

`weightedMean(data: double[], weights: double[])`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Result:** Weighted mean, in the unit of the data.

### weightedMedian

`weightedMedian(data: double[], weights: double[])`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Result:** Weighted median, in the unit of the data; reorders both inputs.

### weightedQuantile

`weightedQuantile(data: double[], weights: double[], p: double)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Result:** Weighted quantile, in the unit of the data; reorders both inputs.

### weightedQuantileSorted

`weightedQuantileSorted(sorted: double[], weights: double[], p: double)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Result:** Weighted quantile of sorted data, in the unit of the data.

### weightedVariance

`weightedVariance(data: double[], weights: double[])`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Result:** Weighted variance, in the squared unit of the data.

### weightedVarianceFrequency

`weightedVarianceFrequency(data: double[], weights: double[])`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Result:** Frequency-weighted variance, in the squared unit of the data.

### weightedVarianceReliability

`weightedVarianceReliability(data: double[], weights: double[])`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Result:** Reliability-weighted variance, in the squared unit of the data.

### wilcoxon

`wilcoxon(data: double[], zero: int, alternative: int, method: int, continuity: int, scratch: double[])`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Result:** Wilcoxon signed-rank statistic and p-value.

### winsorizedMean

`winsorizedMean(data: double[], proportion: double)`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Result:** Winsorized mean, in the unit of the data; sorts the data in place.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->