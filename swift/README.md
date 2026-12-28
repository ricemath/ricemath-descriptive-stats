# Swift descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
The Swift package is `RiceMathDescriptiveStats`. It is a thin layer over the C library of this project.
It does the calculations in the C library, not in Swift.

The package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.
No package index holds this package. Use it as a path dependency.

## Install

You need Swift 6 or later, Rust with `cargo`, and a copy of this repository. Run this step in the copy:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
```

This makes `target/release/libricemath_descriptive_stats_capi.so`.
Then add the `swift/` folder of the copy as a path dependency. The package name that you use in
`.product(name:package:)` is `swift`, the name of that folder.
When you build, tell the linker where the C library is, and put the same folder in the run path:

```sh
swift build -Xlinker -L/path/to/ricemath-descriptive-stats/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-descriptive-stats/target/release
```

## Complete example

Save this as `Package.swift`:

```swift
// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "Example",
    dependencies: [.package(path: "/path/to/ricemath-descriptive-stats/swift")],
    targets: [
        .executableTarget(
            name: "Example",
            dependencies: [.product(name: "RiceMathDescriptiveStats", package: "swift")]),
    ],
    swiftLanguageModes: [.v6]
)
```

Save this as `Sources/Example/main.swift`:

```swift
import RiceMathDescriptiveStats

let data: [Double] = [4, 1, 3, 2]
print("mean: \(try mean(data: data))")
print("quantile: \(try quantile(data: data, p: 0.75, kind: 6))")
do {
    _ = try mean(data: [Double]())
} catch let error as StatsError {
    print("\(error.kind): \(error.field): \(error.reason)")
}
```

Build and run it on Linux with the build command of the Install section, then run `.build/debug/Example`.

Output:

```text
mean: 2.5
quantile: 3.25
invalidInput: data: has too few values
```

## Errors

Each function that can fail has the keyword `throws`. A failed calculation throws a `StatsError`.
Its `kind` is a `StatsErrorKind`: `invalidInput`, `noValue`, `nullPointer`, `panic` or `unknownError`.
`invalidInput` means that an input is not valid. `noValue` means that the inputs are valid but
the calculation has no value, for example a correlation of data that do not change.
`field` names the input and `reason` explains the failure in plain words.
`position` is the place of the failing input in the C call, from 1, or 0.
`expected`, `found`, `index`, `expectedValue` and `foundValue` hold more detail when the
library gives it. Each is `nil` when it has no value.

```swift
do {
    _ = try pearson(x: [1, 1, 1] as [Double], y: [1, 2, 3] as [Double])
} catch let error as StatsError {
    print(error.kind == .noValue)
}
```

## Results with a standard deviation

`describeSample` returns a `SampleSummary`. It holds the count, the mean, the variance,
`stdDev` (the standard deviation), `stdError` (the standard error of the mean), the interval
of the mean, the five-number summary, `skewness` and `kurtosis`.
Each value has the unit of your data, except the count.
Read the note of the shape fields: the value of `skewness` is NaN when `hasSkewness` is 0,
and the value of `kurtosis` is NaN when `hasKurtosis` is 0. Test the flag before you use the value.

## Types, units and codes

- Each function has a `Float` form with `[Float]` or `Float` inputs and results. When the `Double`
  and `Float` forms have the same inputs, the name of the `Float` form ends with `F32`.
- A result is a `Sendable` struct, for example `TestResult` with `statistic` and `pValue`, and
  `Interval` with `lower` and `upper`. The `Float` forms end with `F32`.
- A function with more than one result gives a named tuple, for example `histogramCounts` gives
  `(counts: [Int], inside: Int)`.
- `sortValues` returns the sorted copy of the data. The input stays unchanged.
- A count is an `Int` or a `UInt64`. A flag that is 0 or 1 in C is a `Bool`.
- The work buffers that some C calls need are made inside the package.
- `alternative`: 0 two-sided, 1 less, 2 greater. Rank `method`: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.
  Test `method`: 0 exact, 1 asymptotic. `zero`: 0 Wilcox, 1 Pratt, 2 split. `kind`: 0 through 8
  select the quantile types 1 through 9.
- `bias`: `false` gives the biased value, `true` gives the corrected value.
- A running calculation is a class, for example `RunningMoments`. Use one value in one thread at a time.
  Different values and the plain functions are safe in different threads.
- NaN and infinity in the data are rejected.

<!-- functions:begin -->

## Functions

Each function has a `Float` form with the same name and `[Float]` or `Float` inputs.
When the two forms have the same inputs, the `Float` form has the suffix `F32`.
`U` means the unit of your data. The C function names show which library call runs.

| Function | Inputs | Result | C functions |
| --- | --- | --- | --- |
| `andersonDarlingKSample` | `data`: [Double], `sizes`: [Int] | AdK. Anderson-Darling k-sample test of pooled data cut into samples by sizes. (Double and Float forms) | `rm_stats_anderson_darling_k_sample, rm_stats_anderson_darling_k_sample_f32` |
| `andersonDarlingOneSample` | `cdfValues`: [Double] | TestResult. Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and p-value. (Double and Float forms) | `rm_stats_anderson_darling_one_sample, rm_stats_anderson_darling_one_sample_f32` |
| `andersonDarlingSf` | `x`: Double, `copies`: Int | Double. Anderson-Darling limit-law tail probability, unitless. (Double and Float forms) | `rm_stats_anderson_darling_sf, rm_stats_anderson_darling_sf_f32` |
| `andersonDarlingSfAt` | `x`: Double, `copies`: Int, `c`: Double | Double. Anderson-Darling limit-law tail probability on a chosen contour position, unitless. (Double and Float forms) | `rm_stats_anderson_darling_sf_at, rm_stats_anderson_darling_sf_at_f32` |
| `anovaOneWay` | `values`: [Double], `sizes`: [Int] | AnovaResult. One-way analysis of variance; values are the groups end to end, sizes their lengths. (Double and Float forms) | `rm_stats_anova_one_way, rm_stats_anova_one_way_f32` |
| `anovaOneWayFromSummary` | `n`: [Int], `mean`: [Double], `sd`: [Double] | AnovaResult. One-way analysis of variance from counts, means and standard deviations. (Double and Float forms) | `rm_stats_anova_one_way_from_summary, rm_stats_anova_one_way_from_summary_f32` |
| `autocorrelationBiased` | `data`: [Double], `maxLag`: Int | [Double]. Biased autocorrelation for lags 0 to `max_lag`, unitless. (Double and Float forms) | `rm_stats_autocorrelation_biased, rm_stats_autocorrelation_biased_f32` |
| `autocorrelationUnbiased` | `data`: [Double], `maxLag`: Int | [Double]. Unbiased autocorrelation for lags 0 to `max_lag`, unitless. (Double and Float forms) | `rm_stats_autocorrelation_unbiased, rm_stats_autocorrelation_unbiased_f32` |
| `autocovarianceBiased` | `data`: [Double], `maxLag`: Int | [Double]. Biased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. (Double and Float forms) | `rm_stats_autocovariance_biased, rm_stats_autocovariance_biased_f32` |
| `autocovarianceUnbiased` | `data`: [Double], `maxLag`: Int | [Double]. Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data. (Double and Float forms) | `rm_stats_autocovariance_unbiased, rm_stats_autocovariance_unbiased_f32` |
| `bandwidthScott` | `data`: [Double] | Double. Scott kernel bandwidth, in the unit of the data. (Double and Float forms) | `rm_stats_bandwidth_scott, rm_stats_bandwidth_scott_f32` |
| `bandwidthSilverman` | `data`: [Double] | Double. Silverman kernel bandwidth, in the unit of the data. (Double and Float forms) | `rm_stats_bandwidth_silverman, rm_stats_bandwidth_silverman_f32` |
| `bartlett` | `values`: [Double], `sizes`: [Int] | BartlettResult. Bartlett test of equal variances. (Double and Float forms) | `rm_stats_bartlett, rm_stats_bartlett_f32` |
| `bartlettFromSummary` | `n`: [Int], `variance`: [Double] | BartlettResult. Bartlett test from counts and variances. (Double and Float forms) | `rm_stats_bartlett_from_summary, rm_stats_bartlett_from_summary_f32` |
| `binWidthFreedmanDiaconis` | `data`: [Double] | Double. Freedman-Diaconis bin width, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_bin_width_freedman_diaconis, rm_stats_bin_width_freedman_diaconis_f32` |
| `binWidthScott` | `data`: [Double] | Double. Scott bin width, in the unit of the data. (Double and Float forms) | `rm_stats_bin_width_scott, rm_stats_bin_width_scott_f32` |
| `binWidthSturges` | `data`: [Double] | Double. Sturges bin width, in the unit of the data. (Double and Float forms) | `rm_stats_bin_width_sturges, rm_stats_bin_width_sturges_f32` |
| `brownForsythe` | `values`: [Double], `sizes`: [Int] | LeveneResult. Brown-Forsythe test (Levene about the median); work holds N values. (Double and Float forms) | `rm_stats_brown_forsythe, rm_stats_brown_forsythe_f32` |
| `chiSquareGof` | `observed`: [UInt64], `expected`: [Double], `estimatedParameters`: Int | Categorical. Chi-square goodness of fit of counts to expected counts. (Double and Float forms) | `rm_stats_chi_square_gof, rm_stats_chi_square_gof_f32` |
| `chiSquareGofUniform` | `observed`: [UInt64] | Categorical. Chi-square goodness of fit of counts to equal expected counts. (Double and Float forms) | `rm_stats_chi_square_gof_uniform, rm_stats_chi_square_gof_uniform_f32` |
| `chiSquareIndependence` | `table`: [UInt64], `rows`: Int, `cols`: Int, `yates`: Bool | Categorical. Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1). (Double and Float forms) | `rm_stats_chi_square_independence, rm_stats_chi_square_independence_f32` |
| `cohenD` | `x`: [Double], `y`: [Double] | Double. Cohen d effect size of two samples, unitless. (Double and Float forms) | `rm_stats_cohen_d, rm_stats_cohen_d_f32` |
| `comparePaired` | `before`: [Double], `after`: [Double], `confidence`: Double | PairedComparison. Compare paired values (before, after) in one record; confidence is a fraction. (Double and Float forms) | `rm_stats_compare_paired, rm_stats_compare_paired_f32` |
| `compareTwoGroups` | `x`: [Double], `y`: [Double], `confidence`: Double | GroupComparison. Compare two independent groups in one record (Welch); confidence is a fraction. (Double and Float forms) | `rm_stats_compare_two_groups, rm_stats_compare_two_groups_f32` |
| `cramersV` | `table`: [UInt64], `rows`: Int, `cols`: Int | Double. Cramer's V of a row-major table, unitless. (Double and Float forms) | `rm_stats_cramers_v, rm_stats_cramers_v_f32` |
| `describeSample` | `data`: [Double], `confidence`: Double | SampleSummary. Describe one sample in one record; work has the length of data or more; confidence is a fraction. (Double and Float forms) | `rm_stats_describe_sample, rm_stats_describe_sample_f32` |
| `expectedCounts` | `table`: [UInt64], `rows`: Int, `cols`: Int | [Double]. Expected counts of a row-major table; out holds rows times cols values. (Double and Float forms) | `rm_stats_expected_counts, rm_stats_expected_counts_f32` |
| `fTestVariances` | `x`: [Double], `y`: [Double] | FTestResult. F test of two variances. (Double and Float forms) | `rm_stats_f_test_variances, rm_stats_f_test_variances_f32` |
| `fisherConditionalOddsRatio` | `table`: [UInt64] | Double. Conditional odds ratio of a 2 by 2 table, unitless. (Double and Float forms) | `rm_stats_fisher_conditional_odds_ratio, rm_stats_fisher_conditional_odds_ratio_f32` |
| `fisherExact` | `table`: [UInt64], `alternative`: Int32 | TestResult. Fisher exact test of a 2 by 2 table: odds ratio and p-value. (Double and Float forms) | `rm_stats_fisher_exact, rm_stats_fisher_exact_f32` |
| `fisherOddsRatioInterval` | `table`: [UInt64], `confidence`: Double, `alternative`: Int32 | Interval. Odds ratio interval of a 2 by 2 table, unitless. (Double and Float forms) | `rm_stats_fisher_odds_ratio_interval, rm_stats_fisher_odds_ratio_interval_f32` |
| `gTestGof` | `observed`: [UInt64], `expected`: [Double], `estimatedParameters`: Int | Categorical. G test of goodness of fit of counts to expected counts. (Double and Float forms) | `rm_stats_g_test_gof, rm_stats_g_test_gof_f32` |
| `gTestIndependence` | `table`: [UInt64], `rows`: Int, `cols`: Int | Categorical. G test of independence of a row-major table. (Double and Float forms) | `rm_stats_g_test_independence, rm_stats_g_test_independence_f32` |
| `generalizedKendall` | `x`: [Double], `xDetected`: [Bool], `xCensoring`: Int32, `y`: [Double], `yDetected`: [Bool], `yCensoring`: Int32, `alternative`: Int32 | CensoredKendall. Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value. (Double and Float forms) | `rm_stats_generalized_kendall, rm_stats_generalized_kendall_f32` |
| `hedgesG` | `x`: [Double], `y`: [Double] | Double. Hedges g effect size of two samples, unitless. (Double and Float forms) | `rm_stats_hedges_g, rm_stats_hedges_g_f32` |
| `histogramCounts` | `data`: [Double], `edges`: [Double] | [Int], Int. Histogram counts for the bin edges; inside is the number of values inside the edges. (Double and Float forms) | `rm_stats_histogram_counts, rm_stats_histogram_counts_f32` |
| `histogramDensity` | `data`: [Double], `edges`: [Double] | [Int], [Double]. Histogram density for the bin edges, in 1 per unit of the data. (Double and Float forms) | `rm_stats_histogram_density, rm_stats_histogram_density_f32` |
| `histogramEqualCounts` | `data`: [Double], `lo`: Double, `hi`: Double, `bins`: Int | [Int], Int. Histogram counts for equal bins from lo to hi; inside is the number of values inside. (Double and Float forms) | `rm_stats_histogram_equal_counts, rm_stats_histogram_equal_counts_f32` |
| `histogramEqualDensity` | `data`: [Double], `lo`: Double, `hi`: Double, `bins`: Int | [Int], [Double]. Histogram density for equal bins from lo to hi, in 1 per unit of the data. (Double and Float forms) | `rm_stats_histogram_equal_density, rm_stats_histogram_equal_density_f32` |
| `histogramWeighted` | `data`: [Double], `weights`: [Double], `edges`: [Double] | [Double], Double. Weighted histogram sums; the result is the total weight inside the edges. (Double and Float forms) | `rm_stats_histogram_weighted, rm_stats_histogram_weighted_f32` |
| `histogramWeightedDensity` | `data`: [Double], `weights`: [Double], `edges`: [Double] | [Double]. Weighted histogram density for the bin edges, in 1 per unit of the data. (Double and Float forms) | `rm_stats_histogram_weighted_density, rm_stats_histogram_weighted_density_f32` |
| `hodgesLehmann` | `data`: [Double] | Double. Hodges-Lehmann location, in the unit of the data. (Double and Float forms) | `rm_stats_hodges_lehmann, rm_stats_hodges_lehmann_f32` |
| `hodgesLehmannShift` | `x`: [Double], `y`: [Double] | Double. Hodges-Lehmann shift of two samples, in the unit of the data. (Double and Float forms) | `rm_stats_hodges_lehmann_shift, rm_stats_hodges_lehmann_shift_f32` |
| `iqr` | `data`: [Double], `kind`: Int32 | Double. Interquartile range, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_iqr, rm_stats_iqr_f32` |
| `kaplanMeier` | `values`: [Double], `detected`: [Bool], `censoring`: Int32 | [Double], [Double], [Double], KaplanMeier. Product-limit estimate: steps written to the three output buffers and a summary. (Double and Float forms) | `rm_stats_kaplan_meier, rm_stats_kaplan_meier_f32` |
| `kaplanMeierAt` | `t`: Double, `stepsValues`: [Double], `stepsCdf`: [Double], `belowFirst`: Double | Double. Product-limit estimate of P(X < t), unitless. (Double and Float forms) | `rm_stats_kaplan_meier_at, rm_stats_kaplan_meier_at_f32` |
| `kaplanMeierInterval` | `cdf`: Double, `variance`: Double, `censoring`: Int32, `level`: Double | Interval. Confidence interval of a product-limit value, unitless. (Double and Float forms) | `rm_stats_kaplan_meier_interval, rm_stats_kaplan_meier_interval_f32` |
| `kaplanMeierMean` | `values`: [Double], `detected`: [Bool], `censoring`: Int32 | KaplanMeierMean. Mean of the product-limit estimate and the variance of the mean. (Double and Float forms) | `rm_stats_kaplan_meier_mean, rm_stats_kaplan_meier_mean_f32` |
| `kaplanMeierQuantile` | `p`: Double, `stepsValues`: [Double], `stepsCdf`: [Double], `belowFirst`: Double | Double. Quantile of the product-limit estimate, in the unit of the data. (Double and Float forms) | `rm_stats_kaplan_meier_quantile, rm_stats_kaplan_meier_quantile_f32` |
| `kdeGaussian` | `data`: [Double], `bandwidth`: Double, `at`: Double | Double. Gaussian kernel density at one point, in 1 per unit of the data. (Double and Float forms) | `rm_stats_kde_gaussian, rm_stats_kde_gaussian_f32` |
| `kdeGaussianCdf` | `data`: [Double], `bandwidth`: Double, `at`: Double | Double. Gaussian kernel cumulative distribution at one point, unitless. (Double and Float forms) | `rm_stats_kde_gaussian_cdf, rm_stats_kde_gaussian_cdf_f32` |
| `kendallTauB` | `x`: [Double], `y`: [Double] | Double. Kendall tau-b, unitless. (Double and Float forms) | `rm_stats_kendall_tau_b, rm_stats_kendall_tau_b_f32` |
| `kendallTauBMerge` | `x`: [Double], `y`: [Double] | Double. Kendall tau-b by merge counting, unitless. (Double and Float forms) | `rm_stats_kendall_tau_b_merge, rm_stats_kendall_tau_b_merge_f32` |
| `kolmogorovExactSf` | `n`: Int, `d`: Double | Double. Exact Kolmogorov tail probability of n values at distance d, unitless. (Double and Float forms) | `rm_stats_kolmogorov_exact_sf, rm_stats_kolmogorov_exact_sf_f32` |
| `kolmogorovSf` | `x`: Double | Double. Kolmogorov limit-law tail probability, unitless. (Double and Float forms) | `rm_stats_kolmogorov_sf, rm_stats_kolmogorov_sf_f32` |
| `kruskalWallis` | `values`: [Double], `sizes`: [Int] | KruskalWallisResult. Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes. (Double and Float forms) | `rm_stats_kruskal_wallis, rm_stats_kruskal_wallis_f32` |
| `ksOneSample` | `cdfValues`: [Double], `method`: Int32 | TestResult. Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and p-value. (Double and Float forms) | `rm_stats_ks_one_sample, rm_stats_ks_one_sample_f32` |
| `ksTwoSample` | `x`: [Double], `y`: [Double], `method`: Int32 | TestResult. Kolmogorov-Smirnov two-sample test: statistic and p-value. (Double and Float forms) | `rm_stats_ks_two_sample, rm_stats_ks_two_sample_f32` |
| `kuiperOneSample` | `cdfValues`: [Double] | TestResult. Kuiper one-sample test of CDF values (the input is reordered): statistic and p-value. (Double and Float forms) | `rm_stats_kuiper_one_sample, rm_stats_kuiper_one_sample_f32` |
| `kuiperSf` | `x`: Double | Double. Kuiper limit-law tail probability, unitless. (Double and Float forms) | `rm_stats_kuiper_sf, rm_stats_kuiper_sf_f32` |
| `kuiperTwoSample` | `x`: [Double], `y`: [Double] | TestResult. Kuiper two-sample test: statistic and p-value. (Double and Float forms) | `rm_stats_kuiper_two_sample, rm_stats_kuiper_two_sample_f32` |
| `kurtosis` | `data`: [Double], `bias`: Bool | Double. Excess kurtosis, unitless. (Double and Float forms) | `rm_stats_kurtosis, rm_stats_kurtosis_f32` |
| `levene` | `values`: [Double], `sizes`: [Int], `centre`: Int32, `trim`: Double | LeveneResult. Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values. (Double and Float forms) | `rm_stats_levene, rm_stats_levene_f32` |
| `linearBand` | `x`: [Double], `y`: [Double], `at`: Double, `level`: Double | Band. Fitted value at one x with confidence and prediction limits, in the unit of y. (Double and Float forms) | `rm_stats_linear_band, rm_stats_linear_band_f32` |
| `linearFit` | `x`: [Double], `y`: [Double] | LineFit. Straight-line fit of y on x: slope, intercept, errors, r squared and slope test. (Double and Float forms) | `rm_stats_linear_fit, rm_stats_linear_fit_f32` |
| `linearFitOrigin` | `x`: [Double], `y`: [Double] | OriginFit. Fit of a line through the origin: slope, error, r squared and slope test. (Double and Float forms) | `rm_stats_linear_fit_origin, rm_stats_linear_fit_origin_f32` |
| `linearFitWeighted` | `x`: [Double], `y`: [Double], `weights`: [Double] | LineFit. Weighted straight-line fit of y on x; the weights are not negative. (Double and Float forms) | `rm_stats_linear_fit_weighted, rm_stats_linear_fit_weighted_f32` |
| `ljungBox` | `data`: [Double], `maxLag`: Int | Double. Ljung-Box statistic for lags 1 to `max_lag`, unitless. (Double and Float forms) | `rm_stats_ljung_box, rm_stats_ljung_box_f32` |
| `logrankTest` | `x`: [Double], `xDetected`: [Bool], `y`: [Double], `yDetected`: [Bool], `censoring`: Int32, `weight`: Int32, `alternative`: Int32 | Logrank. Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value. (Double and Float forms) | `rm_stats_logrank_test, rm_stats_logrank_test_f32` |
| `mad` | `data`: [Double] | Double. Median absolute deviation, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_mad, rm_stats_mad_f32` |
| `madNormal` | `data`: [Double] | Double. Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_mad_normal, rm_stats_mad_normal_f32` |
| `mannWhitney` | `x`: [Double], `y`: [Double], `alternative`: Int32, `method`: Int32, `continuity`: Bool | TestResult. Mann-Whitney U statistic and p-value. (Double and Float forms) | `rm_stats_mann_whitney, rm_stats_mann_whitney_f32` |
| `mcnemar` | `b`: UInt64, `c`: UInt64, `exact`: Bool | TestResult. Paired-count test of the discordant counts b and c; exact is 0 or 1. (Double and Float forms) | `rm_stats_mcnemar, rm_stats_mcnemar_f32` |
| `mean` | `data`: [Double] | Double. Arithmetic mean, in the unit of the data. (Double and Float forms) | `rm_stats_mean, rm_stats_mean_f32` |
| `median` | `data`: [Double] | Double. Median, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_median, rm_stats_median_f32` |
| `multiFit` | `design`: [Double], `columns`: Int, `y`: [Double] | [Double], [Double], FitSummary. Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient and error buffers. (Double and Float forms) | `rm_stats_multi_fit, rm_stats_multi_fit_f32` |
| `pAdjust` | `p`: [Double], `method`: Int32 | [Double]. Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by. (Double and Float forms) | `rm_stats_p_adjust, rm_stats_p_adjust_f32` |
| `pearson` | `x`: [Double], `y`: [Double] | Double. Pearson correlation, unitless. (Double and Float forms) | `rm_stats_pearson, rm_stats_pearson_f32` |
| `pearsonTest` | `x`: [Double], `y`: [Double], `alternative`: Int32 | TestResult. Pearson correlation and p-value, both unitless. (Double and Float forms) | `rm_stats_pearson_test, rm_stats_pearson_test_f32` |
| `phiCoefficient` | `a`: UInt64, `b`: UInt64, `c`: UInt64, `d`: UInt64 | Double. Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless. (Double and Float forms) | `rm_stats_phi_coefficient, rm_stats_phi_coefficient_f32` |
| `polyFit` | `x`: [Double], `y`: [Double], `degree`: Int, `center`: Double | [Double], [Double], FitSummary. Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and error buffers. (Double and Float forms) | `rm_stats_poly_fit, rm_stats_poly_fit_f32` |
| `qn` | `data`: [Double] | Double. Qn scale, in the unit of the data. (Double and Float forms) | `rm_stats_qn, rm_stats_qn_f32` |
| `quantile` | `data`: [Double], `p`: Double, `kind`: Int32 | Double. Quantile, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_quantile, rm_stats_quantile_f32` |
| `quantileSorted` | `sorted`: [Double], `p`: Double, `kind`: Int32 | Double. Quantile of sorted data, in the unit of the data. (Double and Float forms) | `rm_stats_quantile_sorted, rm_stats_quantile_sorted_f32` |
| `rank` | `data`: [Double], `method`: Int32 | [Double]. Ranks of the data; the order buffer and the output both hold one value per datum. (Double and Float forms) | `rm_stats_rank, rm_stats_rank_f32` |
| `ratioOfMeans` | `x`: [Double], `y`: [Double], `variances`: Int32, `confidence`: Double | Ratio. Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing limit is NaN and kind says which. (Double and Float forms) | `rm_stats_ratio_of_means, rm_stats_ratio_of_means_f32` |
| `ratioOfMeansFromSummary` | `mean1`: Double, `sd1`: Double, `n1`: Int, `mean2`: Double, `sd2`: Double, `n2`: Int, `variances`: Int32, `confidence`: Double | Ratio. Ratio of two sample means from means, standard deviations and counts; a missing limit is NaN and kind says which. (Double and Float forms) | `rm_stats_ratio_of_means_from_summary, rm_stats_ratio_of_means_from_summary_f32` |
| `ratioOfMeansPaired` | `x`: [Double], `y`: [Double], `confidence`: Double | Ratio. Ratio of the means of paired samples with Fieller limits; a missing limit is NaN and kind says which. (Double and Float forms) | `rm_stats_ratio_of_means_paired, rm_stats_ratio_of_means_paired_f32` |
| `reject` | `p`: [Double], `alpha`: Double, `method`: Int32 | [Bool], Int. Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected. (Double and Float forms) | `rm_stats_reject, rm_stats_reject_f32` |
| `skewness` | `data`: [Double], `bias`: Bool | Double. Skewness, unitless. (Double and Float forms) | `rm_stats_skewness, rm_stats_skewness_f32` |
| `sn` | `data`: [Double] | Double. Sn scale, in the unit of the data. (Double and Float forms) | `rm_stats_sn, rm_stats_sn_f32` |
| `sortValues` | `data`: [Double] | [Double]. Sort the values in place, ascending. (Double and Float forms) | `rm_stats_sort_values, rm_stats_sort_values_f32` |
| `spearman` | `x`: [Double], `y`: [Double] | Double. Spearman rank correlation, unitless. (Double and Float forms) | `rm_stats_spearman, rm_stats_spearman_f32` |
| `spearmanTest` | `x`: [Double], `y`: [Double], `alternative`: Int32 | TestResult. Spearman correlation and p-value, both unitless. (Double and Float forms) | `rm_stats_spearman_test, rm_stats_spearman_test_f32` |
| `tTestOneSample` | `x`: [Double], `mu0`: Double, `confidence`: Double | TTestResult. One-sample t test of a mean against mu0; confidence is a fraction. (Double and Float forms) | `rm_stats_t_test_one_sample, rm_stats_t_test_one_sample_f32` |
| `tTestOneSampleFromSummary` | `mean`: Double, `sd`: Double, `n`: Int, `mu0`: Double, `confidence`: Double | TTestResult. One-sample t test from the mean, standard deviation and count. (Double and Float forms) | `rm_stats_t_test_one_sample_from_summary, rm_stats_t_test_one_sample_from_summary_f32` |
| `tTestPaired` | `x`: [Double], `y`: [Double], `confidence`: Double | TTestResult. Paired t test of x minus y; confidence is a fraction. (Double and Float forms) | `rm_stats_t_test_paired, rm_stats_t_test_paired_f32` |
| `tTestTwoSample` | `x`: [Double], `y`: [Double], `variances`: Int32, `confidence`: Double | TTestResult. Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction. (Double and Float forms) | `rm_stats_t_test_two_sample, rm_stats_t_test_two_sample_f32` |
| `tTestTwoSampleFromSummary` | `mean1`: Double, `sd1`: Double, `n1`: Int, `mean2`: Double, `sd2`: Double, `n2`: Int, `variances`: Int32, `confidence`: Double | TTestResult. Two-sample t test from the means, standard deviations and counts. (Double and Float forms) | `rm_stats_t_test_two_sample_from_summary, rm_stats_t_test_two_sample_from_summary_f32` |
| `theilSen` | `x`: [Double], `y`: [Double], `level`: Double | TheilSen. Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten. (Double and Float forms) | `rm_stats_theil_sen, rm_stats_theil_sen_f32` |
| `trimmedMean` | `data`: [Double], `proportion`: Double | Double. Trimmed mean, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_trimmed_mean, rm_stats_trimmed_mean_f32` |
| `variance` | `data`: [Double], `bias`: Bool | Double. Variance, in the squared unit of the data. (Double and Float forms) | `rm_stats_variance, rm_stats_variance_f32` |
| `weightedMean` | `data`: [Double], `weights`: [Double] | Double. Weighted mean, in the unit of the data. (Double and Float forms) | `rm_stats_weighted_mean, rm_stats_weighted_mean_f32` |
| `weightedMedian` | `data`: [Double], `weights`: [Double] | Double. Weighted median, in the unit of the data; reorders both inputs. (Double and Float forms) | `rm_stats_weighted_median, rm_stats_weighted_median_f32` |
| `weightedQuantile` | `data`: [Double], `weights`: [Double], `p`: Double | Double. Weighted quantile, in the unit of the data; reorders both inputs. (Double and Float forms) | `rm_stats_weighted_quantile, rm_stats_weighted_quantile_f32` |
| `weightedQuantileSorted` | `sorted`: [Double], `weights`: [Double], `p`: Double | Double. Weighted quantile of sorted data, in the unit of the data. (Double and Float forms) | `rm_stats_weighted_quantile_sorted, rm_stats_weighted_quantile_sorted_f32` |
| `weightedVariance` | `data`: [Double], `weights`: [Double] | Double. Weighted variance, in the squared unit of the data. (Double and Float forms) | `rm_stats_weighted_variance, rm_stats_weighted_variance_f32` |
| `weightedVarianceFrequency` | `data`: [Double], `weights`: [Double] | Double. Frequency-weighted variance, in the squared unit of the data. (Double and Float forms) | `rm_stats_weighted_variance_frequency, rm_stats_weighted_variance_frequency_f32` |
| `weightedVarianceReliability` | `data`: [Double], `weights`: [Double] | Double. Reliability-weighted variance, in the squared unit of the data. (Double and Float forms) | `rm_stats_weighted_variance_reliability, rm_stats_weighted_variance_reliability_f32` |
| `wilcoxon` | `data`: [Double], `zero`: Int32, `alternative`: Int32, `method`: Int32, `continuity`: Bool | TestResult. Wilcoxon signed-rank statistic and p-value. (Double and Float forms) | `rm_stats_wilcoxon, rm_stats_wilcoxon_f32` |
| `winsorizedMean` | `data`: [Double], `proportion`: Double | Double. Winsorized mean, in the unit of the data; sorts the data in place. (Double and Float forms) | `rm_stats_winsorized_mean, rm_stats_winsorized_mean_f32` |
| `ExponentialMoments.init` | `alpha`: Double | nothing. Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1. (state class) | `rm_stats_exponential_moments_init` |
| `ExponentialMoments.push` | `x`: Double | nothing. Add one finite value. (state class) | `rm_stats_exponential_moments_push` |
| `ExponentialMoments.pushArray` | `data`: [Double] | nothing. Add `data_len` finite values in order. (state class) | `rm_stats_exponential_moments_push_array` |
| `ExponentialMoments.count` | none | UInt64. Number of values pushed. (state class) | `rm_stats_exponential_moments_count` |
| `ExponentialMoments.mean` | none | Double. Exponentially weighted mean, in the unit of the data. (state class) | `rm_stats_exponential_moments_mean` |
| `ExponentialMoments.variance` | none | Double. Exponentially weighted variance, in the squared unit. (state class) | `rm_stats_exponential_moments_variance` |
| `ExponentialMoments.standardDeviation` | none | Double. Exponentially weighted standard deviation, in the unit of the data. (state class) | `rm_stats_exponential_moments_standard_deviation` |
| `ExponentialMomentsF32.init` | `alpha`: Float | nothing. Start an exponentially weighted mean and variance with the smoothing factor `alpha`, above 0 and at most 1. (state class) | `rm_stats_exponential_moments_init_f32` |
| `ExponentialMomentsF32.push` | `x`: Float | nothing. Add one finite value. (state class) | `rm_stats_exponential_moments_push_f32` |
| `ExponentialMomentsF32.pushArray` | `data`: [Float] | nothing. Add `data_len` finite values in order. (state class) | `rm_stats_exponential_moments_push_array_f32` |
| `ExponentialMomentsF32.count` | none | UInt64. Number of values pushed. (state class) | `rm_stats_exponential_moments_count_f32` |
| `ExponentialMomentsF32.mean` | none | Float. Exponentially weighted mean, in the unit of the data. (state class) | `rm_stats_exponential_moments_mean_f32` |
| `ExponentialMomentsF32.variance` | none | Float. Exponentially weighted variance, in the squared unit. (state class) | `rm_stats_exponential_moments_variance_f32` |
| `ExponentialMomentsF32.standardDeviation` | none | Float. Exponentially weighted standard deviation, in the unit of the data. (state class) | `rm_stats_exponential_moments_standard_deviation_f32` |
| `RunningCovariance.init` | none | nothing. Start a running covariance and correlation of pairs. Call it before the first push. (state class) | `rm_stats_running_covariance_init` |
| `RunningCovariance.push` | `x`: Double, `y`: Double | nothing. Add one pair of finite values. (state class) | `rm_stats_running_covariance_push` |
| `RunningCovariance.pushArray` | `x`: [Double], `y`: [Double] | nothing. Add `x_len` pairs; the two lengths must be equal. (state class) | `rm_stats_running_covariance_push_array` |
| `RunningCovariance.merge` | `other`: RunningCovariance | nothing. Merge the state `other` into `state`. (state class) | `rm_stats_running_covariance_merge` |
| `RunningCovariance.count` | none | UInt64. Number of pairs pushed. (state class) | `rm_stats_running_covariance_count` |
| `RunningCovariance.covariance` | none | Double. Sample covariance, in the product of the units of x and y. (state class) | `rm_stats_running_covariance_covariance` |
| `RunningCovariance.correlation` | none | Double. Pearson correlation of the pairs, unitless. (state class) | `rm_stats_running_covariance_correlation` |
| `RunningCovariance.slope` | none | Double. Least squares slope of y on x, in the unit of y per unit of x. (state class) | `rm_stats_running_covariance_slope` |
| `RunningCovariance.intercept` | none | Double. Least squares intercept of y on x, in the unit of y. (state class) | `rm_stats_running_covariance_intercept` |
| `RunningCovarianceF32.init` | none | nothing. Start a running covariance and correlation of pairs. Call it before the first push. (state class) | `rm_stats_running_covariance_init_f32` |
| `RunningCovarianceF32.push` | `x`: Float, `y`: Float | nothing. Add one pair of finite values. (state class) | `rm_stats_running_covariance_push_f32` |
| `RunningCovarianceF32.pushArray` | `x`: [Float], `y`: [Float] | nothing. Add `x_len` pairs; the two lengths must be equal. (state class) | `rm_stats_running_covariance_push_array_f32` |
| `RunningCovarianceF32.merge` | `other`: RunningCovarianceF32 | nothing. Merge the state `other` into `state`. (state class) | `rm_stats_running_covariance_merge_f32` |
| `RunningCovarianceF32.count` | none | UInt64. Number of pairs pushed. (state class) | `rm_stats_running_covariance_count_f32` |
| `RunningCovarianceF32.covariance` | none | Float. Sample covariance, in the product of the units of x and y. (state class) | `rm_stats_running_covariance_covariance_f32` |
| `RunningCovarianceF32.correlation` | none | Float. Pearson correlation of the pairs, unitless. (state class) | `rm_stats_running_covariance_correlation_f32` |
| `RunningCovarianceF32.slope` | none | Float. Least squares slope of y on x, in the unit of y per unit of x. (state class) | `rm_stats_running_covariance_slope_f32` |
| `RunningCovarianceF32.intercept` | none | Float. Least squares intercept of y on x, in the unit of y. (state class) | `rm_stats_running_covariance_intercept_f32` |
| `RunningMoments.init` | none | nothing. Start a running mean, variance, skewness and kurtosis. Call it before the first push. (state class) | `rm_stats_running_moments_init` |
| `RunningMoments.push` | `x`: Double | nothing. Add one finite value, in the unit of the data. (state class) | `rm_stats_running_moments_push` |
| `RunningMoments.pushArray` | `data`: [Double] | nothing. Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. (state class) | `rm_stats_running_moments_push_array` |
| `RunningMoments.merge` | `other`: RunningMoments | nothing. Merge the state `other` into `state`, as if its values had been pushed. (state class) | `rm_stats_running_moments_merge` |
| `RunningMoments.count` | none | UInt64. Number of values pushed. (state class) | `rm_stats_running_moments_count` |
| `RunningMoments.mean` | none | Double. Mean, in the unit of the data. (state class) | `rm_stats_running_moments_mean` |
| `RunningMoments.variance` | none | Double. Sample variance (divisor n - 1), in the squared unit. (state class) | `rm_stats_running_moments_variance` |
| `RunningMoments.variancePopulation` | none | Double. Population variance (divisor n), in the squared unit. (state class) | `rm_stats_running_moments_variance_population` |
| `RunningMoments.standardDeviation` | none | Double. Sample standard deviation, in the unit of the data. (state class) | `rm_stats_running_moments_standard_deviation` |
| `RunningMoments.standardError` | none | Double. Standard error of the mean, in the unit of the data. (state class) | `rm_stats_running_moments_standard_error` |
| `RunningMoments.min` | none | Double. Smallest value, in the unit of the data. (state class) | `rm_stats_running_moments_min` |
| `RunningMoments.max` | none | Double. Largest value, in the unit of the data. (state class) | `rm_stats_running_moments_max` |
| `RunningMoments.skewness` | `bias`: Bool | Double. Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. (state class) | `rm_stats_running_moments_skewness` |
| `RunningMoments.kurtosis` | `bias`: Bool | Double. Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. (state class) | `rm_stats_running_moments_kurtosis` |
| `RunningMomentsF32.init` | none | nothing. Start a running mean, variance, skewness and kurtosis. Call it before the first push. (state class) | `rm_stats_running_moments_init_f32` |
| `RunningMomentsF32.push` | `x`: Float | nothing. Add one finite value, in the unit of the data. (state class) | `rm_stats_running_moments_push_f32` |
| `RunningMomentsF32.pushArray` | `data`: [Float] | nothing. Add `data_len` finite values in order. A failing value stops the call; earlier values stay in the state. (state class) | `rm_stats_running_moments_push_array_f32` |
| `RunningMomentsF32.merge` | `other`: RunningMomentsF32 | nothing. Merge the state `other` into `state`, as if its values had been pushed. (state class) | `rm_stats_running_moments_merge_f32` |
| `RunningMomentsF32.count` | none | UInt64. Number of values pushed. (state class) | `rm_stats_running_moments_count_f32` |
| `RunningMomentsF32.mean` | none | Float. Mean, in the unit of the data. (state class) | `rm_stats_running_moments_mean_f32` |
| `RunningMomentsF32.variance` | none | Float. Sample variance (divisor n - 1), in the squared unit. (state class) | `rm_stats_running_moments_variance_f32` |
| `RunningMomentsF32.variancePopulation` | none | Float. Population variance (divisor n), in the squared unit. (state class) | `rm_stats_running_moments_variance_population_f32` |
| `RunningMomentsF32.standardDeviation` | none | Float. Sample standard deviation, in the unit of the data. (state class) | `rm_stats_running_moments_standard_deviation_f32` |
| `RunningMomentsF32.standardError` | none | Float. Standard error of the mean, in the unit of the data. (state class) | `rm_stats_running_moments_standard_error_f32` |
| `RunningMomentsF32.min` | none | Float. Smallest value, in the unit of the data. (state class) | `rm_stats_running_moments_min_f32` |
| `RunningMomentsF32.max` | none | Float. Largest value, in the unit of the data. (state class) | `rm_stats_running_moments_max_f32` |
| `RunningMomentsF32.skewness` | `bias`: Bool | Float. Skewness of the stream, unitless; `bias` 0 is biased, 1 is corrected. (state class) | `rm_stats_running_moments_skewness_f32` |
| `RunningMomentsF32.kurtosis` | `bias`: Bool | Float. Excess kurtosis of the stream, unitless; `bias` 0 is biased, 1 is corrected. (state class) | `rm_stats_running_moments_kurtosis_f32` |
| `RunningWeighted.init` | none | nothing. Start a running weighted mean and variance. Call it before the first push. (state class) | `rm_stats_running_weighted_init` |
| `RunningWeighted.push` | `x`: Double, `w`: Double | nothing. Add one finite value with a finite weight above or equal to zero. (state class) | `rm_stats_running_weighted_push` |
| `RunningWeighted.pushArray` | `x`: [Double], `w`: [Double] | nothing. Add `x_len` values with their weights; the two lengths must be equal. (state class) | `rm_stats_running_weighted_push_array` |
| `RunningWeighted.merge` | `other`: RunningWeighted | nothing. Merge the state `other` into `state`. (state class) | `rm_stats_running_weighted_merge` |
| `RunningWeighted.count` | none | UInt64. Number of values pushed. (state class) | `rm_stats_running_weighted_count` |
| `RunningWeighted.sumOfWeights` | none | Double. Sum of the weights. (state class) | `rm_stats_running_weighted_sum_of_weights` |
| `RunningWeighted.mean` | none | Double. Weighted mean, in the unit of the data. (state class) | `rm_stats_running_weighted_mean` |
| `RunningWeighted.variance` | none | Double. Weighted variance (weighted sum divided by the sum of weights), in the squared unit. (state class) | `rm_stats_running_weighted_variance` |
| `RunningWeightedF32.init` | none | nothing. Start a running weighted mean and variance. Call it before the first push. (state class) | `rm_stats_running_weighted_init_f32` |
| `RunningWeightedF32.push` | `x`: Float, `w`: Float | nothing. Add one finite value with a finite weight above or equal to zero. (state class) | `rm_stats_running_weighted_push_f32` |
| `RunningWeightedF32.pushArray` | `x`: [Float], `w`: [Float] | nothing. Add `x_len` values with their weights; the two lengths must be equal. (state class) | `rm_stats_running_weighted_push_array_f32` |
| `RunningWeightedF32.merge` | `other`: RunningWeightedF32 | nothing. Merge the state `other` into `state`. (state class) | `rm_stats_running_weighted_merge_f32` |
| `RunningWeightedF32.count` | none | UInt64. Number of values pushed. (state class) | `rm_stats_running_weighted_count_f32` |
| `RunningWeightedF32.sumOfWeights` | none | Float. Sum of the weights. (state class) | `rm_stats_running_weighted_sum_of_weights_f32` |
| `RunningWeightedF32.mean` | none | Float. Weighted mean, in the unit of the data. (state class) | `rm_stats_running_weighted_mean_f32` |
| `RunningWeightedF32.variance` | none | Float. Weighted variance (weighted sum divided by the sum of weights), in the squared unit. (state class) | `rm_stats_running_weighted_variance_f32` |

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp

### anovaOneWay

`anovaOneWay(values: [Double], sizes: [Int])`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Result:** One-way analysis of variance; values are the groups end to end, sizes their lengths.

### anovaOneWayFromSummary

`anovaOneWayFromSummary(n: [Int], mean: [Double], sd: [Double])`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Result:** One-way analysis of variance from counts, means and standard deviations.

### bartlett

`bartlett(values: [Double], sizes: [Int])`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Result:** Bartlett test of equal variances.

### bartlettFromSummary

`bartlettFromSummary(n: [Int], variance: [Double])`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Result:** Bartlett test from counts and variances.

### brownForsythe

`brownForsythe(values: [Double], sizes: [Int])`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Result:** Brown-Forsythe test (Levene about the median); work holds N values.

### chiSquareGof

`chiSquareGof(observed: [UInt64], expected: [Double], estimatedParameters: Int)`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Result:** Chi-square goodness of fit of counts to expected counts.

### chiSquareGofUniform

`chiSquareGofUniform(observed: [UInt64])`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Result:** Chi-square goodness of fit of counts to equal expected counts.

### chiSquareIndependence

`chiSquareIndependence(table: [UInt64], rows: Int, cols: Int, yates: Bool)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Result:** Chi-square test of independence of a row-major table, with an optional Yates correction (0 or 1).

### cohenD

`cohenD(x: [Double], y: [Double])`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Result:** Cohen d effect size of two samples, unitless.

### cramersV

`cramersV(table: [UInt64], rows: Int, cols: Int)`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Result:** Cramer's V of a row-major table, unitless.

### expectedCounts

`expectedCounts(table: [UInt64], rows: Int, cols: Int)`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Result:** Expected counts of a row-major table; out holds rows times cols values.

### fTestVariances

`fTestVariances(x: [Double], y: [Double])`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Result:** F test of two variances.

### fisherConditionalOddsRatio

`fisherConditionalOddsRatio(table: [UInt64])`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Result:** Conditional odds ratio of a 2 by 2 table, unitless.

### fisherExact

`fisherExact(table: [UInt64], alternative: Int32)`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Result:** Fisher exact test of a 2 by 2 table: odds ratio and p-value.

### fisherOddsRatioInterval

`fisherOddsRatioInterval(table: [UInt64], confidence: Double, alternative: Int32)`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Result:** Odds ratio interval of a 2 by 2 table, unitless.

### gTestGof

`gTestGof(observed: [UInt64], expected: [Double], estimatedParameters: Int)`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Result:** G test of goodness of fit of counts to expected counts.

### gTestIndependence

`gTestIndependence(table: [UInt64], rows: Int, cols: Int)`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Result:** G test of independence of a row-major table.

### generalizedKendall

`generalizedKendall(x: [Double], xDetected: [Bool], xCensoring: Int32, y: [Double], yDetected: [Bool], yCensoring: Int32, alternative: Int32)`

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Result:** Generalized Kendall test with limits in both variables: coefficient, score, variance, statistic and p-value.

### hedgesG

`hedgesG(x: [Double], y: [Double])`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Result:** Hedges g effect size of two samples, unitless.

### hodgesLehmann

`hodgesLehmann(data: [Double])`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Result:** Hodges-Lehmann location, in the unit of the data.

### hodgesLehmannShift

`hodgesLehmannShift(x: [Double], y: [Double])`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Result:** Hodges-Lehmann shift of two samples, in the unit of the data.

### iqr

`iqr(data: [Double], kind: Int32)`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Result:** Interquartile range, in the unit of the data; sorts the data in place.

### kaplanMeier

`kaplanMeier(values: [Double], detected: [Bool], censoring: Int32)`

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Result:** Product-limit estimate: steps written to the three output buffers and a summary.

### kaplanMeierAt

`kaplanMeierAt(t: Double, stepsValues: [Double], stepsCdf: [Double], belowFirst: Double)`

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Result:** Product-limit estimate of P(X < t), unitless.

### kaplanMeierInterval

`kaplanMeierInterval(cdf: Double, variance: Double, censoring: Int32, level: Double)`

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Result:** Confidence interval of a product-limit value, unitless.

### kaplanMeierMean

`kaplanMeierMean(values: [Double], detected: [Bool], censoring: Int32)`

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Result:** Mean of the product-limit estimate and the variance of the mean.

### kaplanMeierQuantile

`kaplanMeierQuantile(p: Double, stepsValues: [Double], stepsCdf: [Double], belowFirst: Double)`

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Result:** Quantile of the product-limit estimate, in the unit of the data.

### kendallTauB

`kendallTauB(x: [Double], y: [Double])`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Result:** Kendall tau-b, unitless.

### kendallTauBMerge

`kendallTauBMerge(x: [Double], y: [Double])`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Result:** Kendall tau-b by merge counting, unitless.

### kruskalWallis

`kruskalWallis(values: [Double], sizes: [Int])`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Result:** Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.

### kurtosis

`kurtosis(data: [Double], bias: Bool)`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Result:** Excess kurtosis, unitless.

### levene

`levene(values: [Double], sizes: [Int], centre: Int32, trim: Double)`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Result:** Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.

### logrankTest

`logrankTest(x: [Double], xDetected: [Bool], y: [Double], yDetected: [Bool], censoring: Int32, weight: Int32, alternative: Int32)`

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Result:** Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and p-value.

### mad

`mad(data: [Double])`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Result:** Median absolute deviation, in the unit of the data; sorts the data in place.

### madNormal

`madNormal(data: [Double])`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Result:** Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place.

### mannWhitney

`mannWhitney(x: [Double], y: [Double], alternative: Int32, method: Int32, continuity: Bool)`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Result:** Mann-Whitney U statistic and p-value.

### mcnemar

`mcnemar(b: UInt64, c: UInt64, exact: Bool)`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Result:** Paired-count test of the discordant counts b and c; exact is 0 or 1.

### mean

`mean(data: [Double])`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Result:** Arithmetic mean, in the unit of the data.

### median

`median(data: [Double])`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Result:** Median, in the unit of the data; sorts the data in place.

### pAdjust

`pAdjust(p: [Double], method: Int32)`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Result:** Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg, bh, by.

### pearson

`pearson(x: [Double], y: [Double])`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Result:** Pearson correlation, unitless.

### pearsonTest

`pearsonTest(x: [Double], y: [Double], alternative: Int32)`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Result:** Pearson correlation and p-value, both unitless.

### phiCoefficient

`phiCoefficient(a: UInt64, b: UInt64, c: UInt64, d: UInt64)`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Result:** Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.

### qn

`qn(data: [Double])`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Result:** Qn scale, in the unit of the data.

### quantile

`quantile(data: [Double], p: Double, kind: Int32)`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Result:** Quantile, in the unit of the data; sorts the data in place.

### quantileSorted

`quantileSorted(sorted: [Double], p: Double, kind: Int32)`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Result:** Quantile of sorted data, in the unit of the data.

### rank

`rank(data: [Double], method: Int32)`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Result:** Ranks of the data; the order buffer and the output both hold one value per datum.

### reject

`reject(p: [Double], alpha: Double, method: Int32)`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Result:** Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.

### skewness

`skewness(data: [Double], bias: Bool)`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Result:** Skewness, unitless.

### sn

`sn(data: [Double])`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Result:** Sn scale, in the unit of the data.

### sortValues

`sortValues(data: [Double])`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Result:** Sort the values in place, ascending.

### spearman

`spearman(x: [Double], y: [Double])`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Result:** Spearman rank correlation, unitless.

### spearmanTest

`spearmanTest(x: [Double], y: [Double], alternative: Int32)`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Result:** Spearman correlation and p-value, both unitless.

### tTestOneSample

`tTestOneSample(x: [Double], mu0: Double, confidence: Double)`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Result:** One-sample t test of a mean against mu0; confidence is a fraction.

### tTestOneSampleFromSummary

`tTestOneSampleFromSummary(mean: Double, sd: Double, n: Int, mu0: Double, confidence: Double)`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Result:** One-sample t test from the mean, standard deviation and count.

### tTestPaired

`tTestPaired(x: [Double], y: [Double], confidence: Double)`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Result:** Paired t test of x minus y; confidence is a fraction.

### tTestTwoSample

`tTestTwoSample(x: [Double], y: [Double], variances: Int32, confidence: Double)`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Result:** Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.

### tTestTwoSampleFromSummary

`tTestTwoSampleFromSummary(mean1: Double, sd1: Double, n1: Int, mean2: Double, sd2: Double, n2: Int, variances: Int32, confidence: Double)`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Result:** Two-sample t test from the means, standard deviations and counts.

### trimmedMean

`trimmedMean(data: [Double], proportion: Double)`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Result:** Trimmed mean, in the unit of the data; sorts the data in place.

### variance

`variance(data: [Double], bias: Bool)`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Result:** Variance, in the squared unit of the data.

### weightedMean

`weightedMean(data: [Double], weights: [Double])`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Result:** Weighted mean, in the unit of the data.

### weightedMedian

`weightedMedian(data: [Double], weights: [Double])`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Result:** Weighted median, in the unit of the data; reorders both inputs.

### weightedQuantile

`weightedQuantile(data: [Double], weights: [Double], p: Double)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Result:** Weighted quantile, in the unit of the data; reorders both inputs.

### weightedQuantileSorted

`weightedQuantileSorted(sorted: [Double], weights: [Double], p: Double)`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Result:** Weighted quantile of sorted data, in the unit of the data.

### weightedVariance

`weightedVariance(data: [Double], weights: [Double])`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Result:** Weighted variance, in the squared unit of the data.

### weightedVarianceFrequency

`weightedVarianceFrequency(data: [Double], weights: [Double])`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Result:** Frequency-weighted variance, in the squared unit of the data.

### weightedVarianceReliability

`weightedVarianceReliability(data: [Double], weights: [Double])`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Result:** Reliability-weighted variance, in the squared unit of the data.

### wilcoxon

`wilcoxon(data: [Double], zero: Int32, alternative: Int32, method: Int32, continuity: Bool)`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Result:** Wilcoxon signed-rank statistic and p-value.

### winsorizedMean

`winsorizedMean(data: [Double], proportion: Double)`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Result:** Winsorized mean, in the unit of the data; sorts the data in place.

<!-- functions:end -->

## Release notes

Version 0.1.2 is the first Swift package. It covers the functions of the table above for Swift 6 on Linux.
The parts for iPhone and Mac are not in this release.
The package is not on a package index: use it as a path dependency.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->