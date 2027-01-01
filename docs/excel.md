# STATS, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.


## Install

An add-in adds functions to Excel. Choose one of these two forms:

- **Office add-in:** loads a local web page and the calculation module. Use it on Excel web, Mac or Windows with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support.
- **XLL:** a native extension for 64-bit Excel on Windows desktop. It needs no web server. Follow the [XLL build and install guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel-xll.md).

Both use `STATS` names. Load only one at a time. There is no import command in a cell.
Neither form has a package-registry release. Build from the checkout.

### Office add-in

Build and install the Office add-in from this checkout:

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
   Build the module from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate
   trusted by the Excel host. Preserve the directory layout. The module must be
   present as `excel/src/ricemath_descriptive_stats_wasm.wasm` beneath the served directory.
3. In an Excel host with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support,
   use **Insert > Add-ins > Upload My Add-in**, and select
   `target/excel/dist/excel/manifest.xml`. Enter a formula from the example below.

The server runs locally. There is no hosted service for this add-in.

### XLL

Build it as described in the XLL guide. Copy `target/xll/ricemath_descriptive_stats.xll` to Windows.
In file Properties, select **Unblock** if shown. In 64-bit Excel, select
**File > Options > Add-ins > Excel Add-ins > Go > Browse** and select the XLL.
Enable its checkbox. The file is unsigned; follow your organisation’s add-in policy.

## Quick start

After installation, type this in an empty cell. These are delivery times in days.
The braces make a row of numbers. You can use a range such as `A1:D1` instead.
These examples use English Excel separators; local settings can require other separators.
Results below show 12 significant digits. The worksheet can display fewer digits.

```excel
=STATS.MEAN({12,14,15,19})
```

```text
15.0000000000
```

This complete formula shows an error because a probability cannot exceed one:

```excel
=STATS.QUANTILE({12,14,15,19},2,6)
```

```text
#NUM! (p): must be finite, at least 0 and at most 1
```

## Functions

All 93 functions use the namespace `STATS` and double precision only.
`U` means the unit of the sample data; variance has units U². Probabilities,
correlations, ranks, proportions, weights and option codes are dimensionless.
Each range is flattened row by row; paired ranges must have equal cell counts.
Inputs stay unchanged, including workspace ranges. Pass numeric cells for data;
workspace contents are ignored, but their cell count is checked.
A vector result spills down a column. Histogram, autocorrelation and regression
functions spill one row. Tests spill one row containing statistic
and p-value; the odds-ratio interval spills one row containing lower and upper.
Leave enough empty cells for these results.

The table lists arguments in formula order. In workspace sizes, `n` and `m` count
flattened cells, not worksheet rows. Codes are zero-based; in particular quantile
`kind` 0–8 selects Hyndman-Fan types 1–9 in order. Those types are inverted_cdf,
averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen,
weibull, linear, median_unbiased and normal_unbiased.


| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `STATS.ANDERSON_DARLING_K_SAMPLE` [details](#anderson_darling_k_sample) | `data`: All samples one after the other, in the data unit. Finite.; `sizes`: Size of each sample, unitless whole numbers; at least two samples; the sizes add up to the count of data. | `anderson_darling_k_sample` |
| `STATS.ANDERSON_DARLING_ONE_SAMPLE` [details](#anderson_darling_one_sample) | `cdf_values`: Model distribution function values, unitless, strictly between 0 and 1. At least one value. | `anderson_darling_one_sample` |
| `STATS.ANDERSON_DARLING_SF` [details](#anderson_darling_sf) | `x`: Statistic value, unitless. Finite.; `copies`: Number of copies of the limit law, unitless. A whole number, 1 to 1000. | `anderson_darling_sf` |
| `STATS.ANDERSON_DARLING_SF_AT` [details](#anderson_darling_sf_at) | `x`: Statistic value, unitless. Finite.; `copies`: Number of copies of the limit law, unitless. A whole number, 1 to 1000.; `c`: Position of the integration contour, unitless, between 0 and 1. | `anderson_darling_sf_at` |
| `STATS.ANOVA_ONE_WAY` [details](#anova_one_way) | `g1`: Group of finite values in the data unit, one range.; `g2`: Group of finite values in the data unit, one range.; `g3`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g4`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g5`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g6`: Group of finite values in the data unit, one range. Leave out when there is no such group. | `anova_one_way` |
| `STATS.ANOVA_ONE_WAY_FROM_SUMMARY` [details](#anova_one_way_from_summary) | `n`: Counts of the groups, one range, each at least 1; at least two groups.; `mean`: Means of the groups, one range, same length as n.; `sd`: Standard deviations of the groups, one range, same length as n, 0 or more. | `anova_one_way_from_summary` |
| `STATS.AUTOCORRELATION_BIASED` [details](#autocorrelation_biased) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `maxLag`: Whole unitless number, below the number of values. | `autocorrelation_biased` |
| `STATS.AUTOCORRELATION_UNBIASED` [details](#autocorrelation_unbiased) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `maxLag`: Whole unitless number, below the number of values. | `autocorrelation_unbiased` |
| `STATS.AUTOCOVARIANCE_BIASED` [details](#autocovariance_biased) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `maxLag`: Whole unitless number, below the number of values. | `autocovariance_biased` |
| `STATS.AUTOCOVARIANCE_UNBIASED` [details](#autocovariance_unbiased) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `maxLag`: Whole unitless number, below the number of values. | `autocovariance_unbiased` |
| `STATS.BANDWIDTH_SCOTT` [details](#bandwidth_scott) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. | `bandwidth_scott` |
| `STATS.BANDWIDTH_SILVERMAN` [details](#bandwidth_silverman) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. | `bandwidth_silverman` |
| `STATS.BARTLETT` [details](#bartlett) | `g1`: Group of finite values in the data unit, one range.; `g2`: Group of finite values in the data unit, one range.; `g3`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g4`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g5`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g6`: Group of finite values in the data unit, one range. Leave out when there is no such group. | `bartlett` |
| `STATS.BARTLETT_FROM_SUMMARY` [details](#bartlett_from_summary) | `n`: Counts of the groups, one range, each at least 2; at least two groups.; `variance`: Variances of the groups, one range, same length as n, in the squared data unit. | `bartlett_from_summary` |
| `STATS.BIN_WIDTH_FREEDMAN_DIACONIS` [details](#bin_width_freedman_diaconis) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. | `bin_width_freedman_diaconis` |
| `STATS.BIN_WIDTH_SCOTT` [details](#bin_width_scott) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. | `bin_width_scott` |
| `STATS.BIN_WIDTH_STURGES` [details](#bin_width_sturges) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. | `bin_width_sturges` |
| `STATS.BROWN_FORSYTHE` [details](#brown_forsythe) | `g1`: Group of finite values in the data unit, one range.; `g2`: Group of finite values in the data unit, one range.; `g3`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g4`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g5`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g6`: Group of finite values in the data unit, one range. Leave out when there is no such group. | `brown_forsythe` |
| `STATS.CHI_SQUARE_GOF` [details](#chi_square_gof) | `observed`: Counts in the classes, whole numbers.; `expected`: Expected counts, in the unit of the counts, above 0. Same number of cells as observed.; `estimated_parameters`: Parameters fitted from the data, unitless whole number, 0 or more. | `chi_square_gof` |
| `STATS.CHI_SQUARE_GOF_UNIFORM` [details](#chi_square_gof_uniform) | `observed`: Counts in at least two classes, whole numbers. | `chi_square_gof_uniform` |
| `STATS.CHI_SQUARE_INDEPENDENCE` [details](#chi_square_independence) | `table`: Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0.; `yates`: Continuity correction, unitless: 1 applies it (2 by 2 table only), 0 does not. | `chi_square_independence` |
| `STATS.COMPARE_PAIRED` [details](#compare_paired) | `before`: Finite sample values in the data unit; at least two values.; `after`: Finite sample values in the data unit; at least two values.; `confidence`: Confidence fraction, finite and strictly between zero and one. | `compare_paired` |
| `STATS.COMPARE_TWO_GROUPS` [details](#compare_two_groups) | `x`: Finite sample values in the data unit; at least two values.; `y`: Finite sample values in the data unit; at least two values.; `confidence`: Confidence fraction, finite and strictly between zero and one. | `compare_two_groups` |
| `STATS.DESCRIBE_SAMPLE` [details](#describe_sample) | `data`: Finite sample values in the data unit; at least two values.; `confidence`: Confidence fraction, finite and strictly between zero and one. | `describe_sample` |
| `STATS.COHEN_D` [details](#cohen_d) | `x`: First sample in the data unit. At least two finite values.; `y`: Second sample in the data unit. At least two finite values. | `cohen_d` |
| `STATS.CRAMERS_V` [details](#cramers_v) | `table`: Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0. | `cramers_v` |
| `STATS.EXPECTED_COUNTS` [details](#expected_counts) | `table`: Counts, one range with a row for each group and a column for each class. Whole numbers. | `expected_counts` |
| `STATS.FISHER_CONDITIONAL_ODDS_RATIO` [details](#fisher_conditional_odds_ratio) | `table`: 2 by 2 nonnegative integer counts; total below 2^53. | `fisher_conditional_odds_ratio` |
| `STATS.FISHER_EXACT` [details](#fisher_exact) | `table`: 2 by 2 nonnegative integer counts; total below 2^53.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater. | `fisher_exact` |
| `STATS.FISHER_ODDS_RATIO_INTERVAL` [details](#fisher_odds_ratio_interval) | `table`: 2 by 2 nonnegative integer counts; total below 2^53.; `confidence`: Unitless confidence, finite and strictly between zero and one.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater. | `fisher_odds_ratio_interval` |
| `STATS.F_TEST_VARIANCES` [details](#f_test_variances) | `x`: First sample in the data unit. At least two finite values.; `y`: Second sample in the data unit. At least two finite values. | `f_test_variances` |
| `STATS.GENERALIZED_KENDALL` [details](#generalized_kendall) | `x`: First variable in the data unit. Finite.; `x_detected`: One flag for each value of x: 1 measured, 0 limit.; `x_censoring`: Side of the limits of x, unitless: 0 right, 1 left.; `y`: Second variable in the data unit. Finite. Same length as x.; `y_detected`: One flag for each value of y: 1 measured, 0 limit.; `y_censoring`: Side of the limits of y, unitless: 0 right, 1 left.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater. | `generalized_kendall` |
| `STATS.G_TEST_GOF` [details](#g_test_gof) | `observed`: Counts in the classes, whole numbers.; `expected`: Expected counts, in the unit of the counts, above 0. Same number of cells as observed.; `estimated_parameters`: Parameters fitted from the data, unitless whole number, 0 or more. | `g_test_gof` |
| `STATS.G_TEST_INDEPENDENCE` [details](#g_test_independence) | `table`: Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0. | `g_test_independence` |
| `STATS.HEDGES_G` [details](#hedges_g) | `x`: First sample in the data unit. At least two finite values.; `y`: Second sample in the data unit. At least two finite values. | `hedges_g` |
| `STATS.HISTOGRAM_COUNTS` [details](#histogram_counts) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `edges`: At least two finite values in the data unit, strictly increasing. | `histogram_counts` |
| `STATS.HISTOGRAM_DENSITY` [details](#histogram_density) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `edges`: At least two finite values in the data unit, strictly increasing. | `histogram_density` |
| `STATS.HISTOGRAM_EQUAL_COUNTS` [details](#histogram_equal_counts) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `lo`: Finite, in the data unit, below hi.; `hi`: Finite, in the data unit, above lo.; `bins`: Whole unitless number, at least 1. | `histogram_equal_counts` |
| `STATS.HISTOGRAM_EQUAL_DENSITY` [details](#histogram_equal_density) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `lo`: Finite, in the data unit, below hi.; `hi`: Finite, in the data unit, above lo.; `bins`: Whole unitless number, at least 1. | `histogram_equal_density` |
| `STATS.HISTOGRAM_WEIGHTED` [details](#histogram_weighted) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `weights`: Unitless finite nonnegative weights, same length as the data, positive sum.; `edges`: At least two finite values in the data unit, strictly increasing. | `histogram_weighted` |
| `STATS.HISTOGRAM_WEIGHTED_DENSITY` [details](#histogram_weighted_density) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `weights`: Unitless finite nonnegative weights, same length as the data, positive sum.; `edges`: At least two finite values in the data unit, strictly increasing. | `histogram_weighted_density` |
| `STATS.HODGES_LEHMANN` [details](#hodges_lehmann) | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least n * (n + 1) / 2 cells, n = data.length. | `hodges_lehmann` |
| `STATS.HODGES_LEHMANN_SHIFT` [details](#hodges_lehmann_shift) | `x`: Nonempty finite values in the data unit.; `y`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least x.length * y.length cells. | `hodges_lehmann_shift` |
| `STATS.IQR` [details](#iqr) | `data`: Nonempty finite values in the data unit.; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `iqr` |
| `STATS.KAPLAN_MEIER` [details](#kaplan_meier) | `values`: Measured values in the data unit. Finite.; `detected`: One flag for each value: 1 if the value was measured, 0 if it is a limit.; `censoring`: Side of the limits, unitless: 0 right, 1 left. | `kaplan_meier` |
| `STATS.KAPLAN_MEIER_AT` [details](#kaplan_meier_at) | `t`: Point in the data unit.; `steps_values`: Step values from KAPLAN_MEIER, in the data unit, increasing.; `steps_cdf`: Step estimates from KAPLAN_MEIER, unitless. One for each step value.; `below_first`: Estimate below the first step, unitless. | `kaplan_meier_at` |
| `STATS.KAPLAN_MEIER_INTERVAL` [details](#kaplan_meier_interval) | `cdf`: Estimate, unitless, 0 to 1.; `variance`: Variance of the estimate, unitless, 0 or more.; `censoring`: Side of the limits, unitless: 0 right, 1 left.; `level`: Confidence level, unitless, between 0 and 1. | `kaplan_meier_interval` |
| `STATS.KAPLAN_MEIER_MEAN` [details](#kaplan_meier_mean) | `values`: Measured values in the data unit. Finite.; `detected`: One flag for each value: 1 if the value was measured, 0 if it is a limit.; `censoring`: Side of the limits, unitless: 0 right, 1 left. | `kaplan_meier_mean` |
| `STATS.KAPLAN_MEIER_QUANTILE` [details](#kaplan_meier_quantile) | `p`: Probability, unitless, 0 to 1.; `steps_values`: Step values from KAPLAN_MEIER, in the data unit, increasing.; `steps_cdf`: Step estimates from KAPLAN_MEIER, unitless. One for each step value.; `below_first`: Estimate below the first step, unitless. | `kaplan_meier_quantile` |
| `STATS.KDE_GAUSSIAN` [details](#kde_gaussian) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `bandwidth`: Finite and positive, in the data unit.; `at`: Finite, in the data unit. | `kde_gaussian` |
| `STATS.KDE_GAUSSIAN_CDF` [details](#kde_gaussian_cdf) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `bandwidth`: Finite and positive, in the data unit.; `at`: Finite, in the data unit. | `kde_gaussian_cdf` |
| `STATS.KENDALL_TAU_B` [details](#kendall_tau_b) | `x`: Sample values in the data unit; at least two finite values.; `y`: Sample values in the data unit; finite, same length as x. | `kendall_tau_b` |
| `STATS.KENDALL_TAU_B_MERGE` [details](#kendall_tau_b_merge) | `x`: Sample values in the data unit; at least two finite values.; `y`: Sample values in the data unit; finite, same length as x.; `scratch`: Workspace, unitless; at least 3 * x.length cells. | `kendall_tau_b_merge` |
| `STATS.KOLMOGOROV_EXACT_SF` [details](#kolmogorov_exact_sf) | `n`: Sample size, unitless. A whole number, 1 or more.; `d`: Largest gap, unitless, 0 to 1. | `kolmogorov_exact_sf` |
| `STATS.KOLMOGOROV_SF` [details](#kolmogorov_sf) | `x`: Scaled distance, unitless. Zero or more and finite. | `kolmogorov_sf` |
| `STATS.KRUSKAL_WALLIS` [details](#kruskal_wallis) | `g1`: Group of finite values in the data unit, one range.; `g2`: Group of finite values in the data unit, one range.; `g3`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g4`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g5`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g6`: Group of finite values in the data unit, one range. Leave out when there is no such group. | `kruskal_wallis` |
| `STATS.KS_ONE_SAMPLE` [details](#ks_one_sample) | `cdf_values`: Model distribution function values, unitless, 0 to 1. At least one value.; `method`: Method, unitless: 0 exact, 1 asymptotic. | `ks_one_sample` |
| `STATS.KS_TWO_SAMPLE` [details](#ks_two_sample) | `x`: Sample values in the data unit. Nonempty and finite.; `y`: Sample values in the data unit. Nonempty and finite.; `method`: Method, unitless: 0 exact, 1 asymptotic. | `ks_two_sample` |
| `STATS.KUIPER_ONE_SAMPLE` [details](#kuiper_one_sample) | `cdf_values`: Model distribution function values, unitless, 0 to 1. At least one value. | `kuiper_one_sample` |
| `STATS.KUIPER_SF` [details](#kuiper_sf) | `x`: Scaled distance, unitless. Zero or more and finite. | `kuiper_sf` |
| `STATS.KUIPER_TWO_SAMPLE` [details](#kuiper_two_sample) | `x`: Sample values in the data unit. Nonempty and finite.; `y`: Sample values in the data unit. Nonempty and finite. | `kuiper_two_sample` |
| `STATS.KURTOSIS` [details](#kurtosis) | `data`: Finite values in the data unit; at least one value, corrected four.; `bias`: Unitless code: 0 biased, 1 corrected. | `kurtosis` |
| `STATS.LEVENE` [details](#levene) | `centre`: Centre, unitless: 0 mean, 1 median, 2 trimmed.; `trim`: Trimmed fraction in [0, 0.5), unitless; used for centre 2 only.; `g1`: Group of finite values in the data unit, one range.; `g2`: Group of finite values in the data unit, one range.; `g3`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g4`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g5`: Group of finite values in the data unit, one range. Leave out when there is no such group.; `g6`: Group of finite values in the data unit, one range. Leave out when there is no such group. | `levene` |
| `STATS.LINEAR_BAND` [details](#linear_band) | `x`: At least two finite values; not all equal.; `y`: Finite values, same length as x.; `at`: Finite, in the data unit.; `level`: Unitless, strictly between 0 and 1. | `linear_band` |
| `STATS.LINEAR_FIT` [details](#linear_fit) | `x`: At least two finite values; not all equal.; `y`: Finite values, same length as x. | `linear_fit` |
| `STATS.LINEAR_FIT_ORIGIN` [details](#linear_fit_origin) | `x`: At least two finite values; not all equal.; `y`: Finite values, same length as x. | `linear_fit_origin` |
| `STATS.LINEAR_FIT_WEIGHTED` [details](#linear_fit_weighted) | `x`: At least two finite values; not all equal.; `y`: Finite values, same length as x.; `weights`: Unitless finite nonnegative weights, same length as the data, positive sum. | `linear_fit_weighted` |
| `STATS.LJUNG_BOX` [details](#ljung_box) | `data`: Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range.; `maxLag`: Whole unitless number, below the number of values. | `ljung_box` |
| `STATS.LOGRANK_TEST` [details](#logrank_test) | `x`: First sample in the data unit. Finite.; `x_detected`: One flag for each value of x: 1 measured, 0 limit.; `y`: Second sample in the data unit. Finite.; `y_detected`: One flag for each value of y: 1 measured, 0 limit.; `censoring`: Side of the limits, unitless: 0 right, 1 left.; `weight`: Weight, unitless: 0 log-rank, 1 Gehan.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater. | `logrank_test` |
| `STATS.MAD` [details](#mad) | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least data.length cells. | `mad` |
| `STATS.MAD_NORMAL` [details](#mad_normal) | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least data.length cells. | `mad_normal` |
| `STATS.MANN_WHITNEY` [details](#mann_whitney) | `x`: Sample values in the data unit; nonempty and finite.; `y`: Sample values in the data unit; nonempty and finite.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater.; `method`: Unitless code: 0 exact (no pooled ties, C(m+n,m) <= 2^51), 1 asymptotic.; `continuity`: Unitless flag: 0 false, 1 true; ignored for exact probabilities.; `scratch`: Workspace, unitless; at least m+n cells, exact also floor(m*n/2)+1. | `mann_whitney` |
| `STATS.MCNEMAR` [details](#mcnemar) | `b`: Count of pairs that changed in one direction, whole number.; `c`: Count of pairs that changed in the other direction, whole number. b + c is above 0.; `exact`: Form of the test, unitless: 1 exact binomial p-value, 0 chi-square form. | `mcnemar` |
| `STATS.MEAN` [details](#mean) | `data`: Finite values in the data unit; nonempty. | `mean` |
| `STATS.MEDIAN` [details](#median) | `data`: Nonempty finite values in the data unit. | `median` |
| `STATS.MULTI_FIT` [details](#multi_fit) | `design`: Finite values; one row per y value; full column rank.; `y`: Finite values, same length as x. | `multi_fit` |
| `STATS.PEARSON` [details](#pearson) | `x`: Sample values in the data unit. At least two finite values.; `y`: Sample values in the data unit. Equal length to x. At least two finite values. | `pearson` |
| `STATS.PEARSON_TEST` [details](#pearson_test) | `x`: Sample values in the data unit. At least three finite values.; `y`: Sample values in the data unit. Equal length to x. At least three finite values.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater. | `pearson_test` |
| `STATS.PHI_COEFFICIENT` [details](#phi_coefficient) | `a`: Count in the first row and first column, whole number.; `b`: Count in the first row and second column, whole number.; `c`: Count in the second row and first column, whole number.; `d`: Count in the second row and second column, whole number. | `phi_coefficient` |
| `STATS.POLY_FIT` [details](#poly_fit) | `x`: At least two finite values; not all equal.; `y`: Finite values, same length as x.; `degree`: Whole unitless number below the number of pairs.; `center`: Finite, in the unit of x. | `poly_fit` |
| `STATS.P_ADJUST` [details](#p_adjust) | `p`: P-values, unitless, each 0 to 1. One range.; `method`: Method, unitless: 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 Benjamini-Hochberg, 6 Benjamini-Yekutieli. | `p_adjust` |
| `STATS.QN` [details](#qn) | `data`: At least two finite values in the data unit.; `scratch`: Workspace, unitless; at least n * (n - 1) / 2 cells, n = data.length. | `qn` |
| `STATS.QUANTILE` [details](#quantile) | `data`: Nonempty finite values in the data unit.; `p`: Unitless finite probability in [0, 1].; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `quantile` |
| `STATS.QUANTILE_SORTED` [details](#quantile_sorted) | `sorted`: Nonempty finite values in ascending order, in the data unit.; `p`: Unitless finite probability in [0, 1].; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `quantile_sorted` |
| `STATS.RANK` [details](#rank) | `data`: Nonempty finite values in the data unit.; `method`: Unitless code: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.; `order`: Workspace, unitless; at least data.length cells.; `out`: Output workspace, unitless; at least data.length cells. | `rank` |
| `STATS.RATIO_OF_MEANS` [details](#ratio_of_means) | `x`: First sample in the data unit U. At least two finite values.; `y`: Second sample in the data unit V. At least two finite values.; `variances`: Variances, unitless: 0 pooled, 1 welch.; `confidence`: Confidence level, unitless, between 0 and 1. | `ratio_of_means` |
| `STATS.RATIO_OF_MEANS_FROM_SUMMARY` [details](#ratio_of_means_from_summary) | `mean1`: Mean of the first sample, in the data unit U.; `sd1`: Standard deviation of the first sample, in U, 0 or more.; `n1`: Count of the first sample, at least 2.; `mean2`: Mean of the second sample, in the data unit V. Not zero.; `sd2`: Standard deviation of the second sample, in V, 0 or more.; `n2`: Count of the second sample, at least 2.; `variances`: Variances, unitless: 0 pooled, 1 welch.; `confidence`: Confidence level, unitless, between 0 and 1. | `ratio_of_means_from_summary` |
| `STATS.RATIO_OF_MEANS_PAIRED` [details](#ratio_of_means_paired) | `x`: First sample in the data unit U. At least two finite values.; `y`: Second sample in the data unit V. Same length as x.; `confidence`: Confidence level, unitless, between 0 and 1. | `ratio_of_means_paired` |
| `STATS.REJECT` [details](#reject) | `p`: P-values, unitless, each 0 to 1. One range.; `alpha`: Level, unitless, above 0 and below 1.; `method`: Method, unitless: 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 Benjamini-Hochberg, 6 Benjamini-Yekutieli. | `reject` |
| `STATS.SKEWNESS` [details](#skewness) | `data`: Finite values in the data unit; at least one value, corrected three.; `bias`: Unitless code: 0 biased, 1 corrected. | `skewness` |
| `STATS.SN` [details](#sn) | `data`: At least two finite values in the data unit.; `scratch`: Workspace, unitless; at least 2 * data.length cells. | `sn` |
| `STATS.SORT_VALUES` [details](#sort_values) | `data`: Finite values in the data unit; empty is allowed. | `sort_values` |
| `STATS.SPEARMAN` [details](#spearman) | `x`: Sample values in the data unit. At least two finite values.; `y`: Sample values in the data unit. Equal length to x. At least two finite values.; `scratch`: Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged. | `spearman` |
| `STATS.SPEARMAN_TEST` [details](#spearman_test) | `x`: Sample values in the data unit. At least three finite values.; `y`: Sample values in the data unit. Equal length to x. At least three finite values.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater.; `scratch`: Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged. | `spearman_test` |
| `STATS.THEIL_SEN` [details](#theil_sen) | `x`: At least two finite values; not all equal.; `y`: Finite values, same length as x.; `level`: Unitless, strictly between 0 and 1. | `theil_sen` |
| `STATS.TRIMMED_MEAN` [details](#trimmed_mean) | `data`: Nonempty finite values in the data unit.; `proportion`: Unitless finite cut proportion in [0, 0.5). | `trimmed_mean` |
| `STATS.T_TEST_ONE_SAMPLE` [details](#t_test_one_sample) | `x`: Sample values in the data unit. At least two finite values.; `mu0`: Mean under the null hypothesis, in the data unit.; `confidence`: Confidence level, unitless, between 0 and 1. | `t_test_one_sample` |
| `STATS.T_TEST_ONE_SAMPLE_FROM_SUMMARY` [details](#t_test_one_sample_from_summary) | `mean`: Sample mean, in the data unit.; `sd`: Sample standard deviation, in the data unit, 0 or more.; `n`: Count of values, at least 2.; `mu0`: Mean under the null hypothesis, in the data unit.; `confidence`: Confidence level, unitless, between 0 and 1. | `t_test_one_sample_from_summary` |
| `STATS.T_TEST_PAIRED` [details](#t_test_paired) | `x`: First sample in the data unit. At least two finite values.; `y`: Second sample in the data unit. Same length as x.; `confidence`: Confidence level, unitless, between 0 and 1. | `t_test_paired` |
| `STATS.T_TEST_TWO_SAMPLE` [details](#t_test_two_sample) | `x`: First sample in the data unit. At least two finite values.; `y`: Second sample in the data unit. At least two finite values.; `variances`: Variances, unitless: 0 pooled, 1 welch.; `confidence`: Confidence level, unitless, between 0 and 1. | `t_test_two_sample` |
| `STATS.T_TEST_TWO_SAMPLE_FROM_SUMMARY` [details](#t_test_two_sample_from_summary) | `mean1`: Mean of the first sample, in the data unit.; `sd1`: Standard deviation of the first sample, 0 or more.; `n1`: Count of the first sample, at least 2.; `mean2`: Mean of the second sample, in the data unit.; `sd2`: Standard deviation of the second sample, 0 or more.; `n2`: Count of the second sample, at least 2.; `variances`: Variances, unitless: 0 pooled, 1 welch.; `confidence`: Confidence level, unitless, between 0 and 1. | `t_test_two_sample_from_summary` |
| `STATS.VARIANCE` [details](#variance) | `data`: Finite values in the data unit; at least one value, corrected two.; `bias`: Unitless code: 0 biased, 1 corrected. | `variance` |
| `STATS.WEIGHTED_MEAN` [details](#weighted_mean) | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_mean` |
| `STATS.WEIGHTED_MEDIAN` [details](#weighted_median) | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, matching data length; positive finite sum. | `weighted_median` |
| `STATS.WEIGHTED_QUANTILE` [details](#weighted_quantile) | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, matching data length; positive finite sum.; `p`: Unitless finite probability in [0, 1]. | `weighted_quantile` |
| `STATS.WEIGHTED_QUANTILE_SORTED` [details](#weighted_quantile_sorted) | `sorted`: Nonempty finite values in ascending order, in the data unit.; `weights`: Unitless finite nonnegative weights, matching sorted length; positive finite sum.; `p`: Unitless finite probability in [0, 1]. | `weighted_quantile_sorted` |
| `STATS.WEIGHTED_VARIANCE` [details](#weighted_variance) | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_variance` |
| `STATS.WEIGHTED_VARIANCE_FREQUENCY` [details](#weighted_variance_frequency) | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_variance_frequency` |
| `STATS.WEIGHTED_VARIANCE_RELIABILITY` [details](#weighted_variance_reliability) | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_variance_reliability` |
| `STATS.WILCOXON` [details](#wilcoxon) | `data`: Nonempty finite paired differences in the data unit.; `zero`: Unitless code: 0 wilcox, 1 pratt, 2 zsplit.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater.; `method`: Unitless code: 0 exact (no ranked zeros or tied magnitudes, r < 53), 1 asymptotic.; `continuity`: Unitless code: 0 false, 1 true; applies to the approximation.; `scratch`: Workspace, unitless; at least n cells, exact also floor(r * (r + 1) / 4) + 1; r excludes zeros only for wilcox. | `wilcoxon` |
| `STATS.WINSORIZED_MEAN` [details](#winsorized_mean) | `data`: Nonempty finite values in the data unit.; `proportion`: Unitless finite cut proportion in [0, 0.5). | `winsorized_mean` |

Locations, quantiles and robust scales return U; variances return U². Skewness,
excess kurtosis, correlations, odds ratios and all test outputs are dimensionless.
`SORT_VALUES` returns sorted U values; `RANK` returns dimensionless ranks. Bias 0
uses the biased denominator, bias 1 the corrected denominator. Rank method codes
0–4 mean average, min, max, dense and ordinal. Method 0 requests exact rank-test
probabilities; method 1 requests the normal approximation. There is no automatic
method selection. Sn and Qn use asymptotic constants without small-sample factors.
Hyndman-Fan types 1–3 and tail cut counts use the exact product of the binary
probability and the sample count; results can differ at jumps from other packages.


<details>
<summary>Words used in this guide</summary>

- **Sample:** a set of measured or observed values.
- **Unit:** the measure attached to a value, such as seconds or metres.
- **Slice:** a view of a sequence of values stored by your program.
- **Finite:** a number that is neither infinity nor NaN, the marker for an undefined number.
- **Float:** a number stored with limited precision, using Rust's `f32` or `f64` type.
- **Precision:** the amount of detail a stored number can keep.
- **Mean:** the sum of values divided by their count.
- **Median:** the middle sorted value, or the average of the two middle values.
- **Rank:** a value's position when the sample is put in increasing order.
- **Tie:** two or more equal values, including negative and positive zero.
- **Quantile:** a value at a chosen fraction of the sorted sample.
- **Percentile:** a quantile whose fraction is written as a percentage.
- **Quartile:** a quantile at one quarter, one half or three quarters of the sample.
- **Interpolation:** choosing a value between two known values.
- **Weight:** a number that sets how much an observation contributes.
- **Variance:** a measure of spread in the square of the data unit.
- **Standard deviation:** the square root of variance, in the data unit.
- **Bias correction:** an adjustment for estimating a population from a sample.
- **Moment:** a summary based on powers of distances from the mean.
- **Skewness:** a measure of how uneven the two sides of a distribution are.
- **Excess kurtosis:** a measure of tail weight relative to a normal distribution.
- **Distribution:** a description of how values or probabilities are spread.
- **Normal distribution:** the symmetric bell-shaped distribution used by some methods.
- **Outlier:** a value far from most of the other values.
- **Robust:** less sensitive to a few outliers.
- **Location:** a typical value of a sample.
- **Scale:** a measure of how far values spread.
- **Correlation:** a measure of how two measurements vary together.
- **Coefficient:** the number that describes the strength and direction of a relation.
- **Statistic:** a number calculated from observations for a test.
- **Null assumption:** the no-change or no-association assumption used by a test.
- **P-value:** the probability, under the null assumption, of results at least as extreme as those observed.
- **Alternative:** the direction of difference or association that a test checks.
- **Exact test:** a test that counts possible results under the null assumption.
- **Approximation:** a calculation that replaces a more detailed probability model.
- **Continuity correction:** a half-step adjustment when a smooth model represents discrete ranks.
- **Odds:** the chance of an event divided by the chance of its absence.
- **Odds ratio:** the odds in one group divided by the odds in another group.
- **Margin:** a row or column total of a table.
- **Conditional:** calculated with the table margins held fixed.
- **Confidence interval:** bounds made by a method that covers the true value at the stated rate in repeated use.
- **Scratch:** caller-owned space that a function can overwrite while it works.
- **Overflow:** a number or storage size that is too large for its type.
- **Population:** the larger set of values that a sample is used to describe.
- **Student-t distribution:** a symmetric probability model used here to test correlation coefficients.
- **Degrees of freedom:** the independent information count used to choose a test distribution.
- **Gamma function:** an extension of factorials to noninteger inputs.
- **Complementary error function:** a function used to calculate normal tail probabilities.
- **Logarithm:** the power needed to obtain a number from a given base.

</details>

Not in this language: abs, exp, max, is_finite, to_f64, erfc, ln, mul_add, floor, ln_gamma, from_f64, sqrt, total_cmp, from_number, number, is_nan, min, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall

A finite number is neither infinity nor NaN (undefined). Each data range must have fewer than 2^53 cells.
The XLL has a further limit of 2^22 cells per range.
Only numeric cells are valid data. Do not include text, blanks, booleans or cell errors.
Scratch means work space. Pass a range with the stated cell count; its contents stay unchanged.
The input tables give all numeric options. The two corrected weighted variances require a positive denominator.

### anova_one_way_from_summary

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Call:** `=STATS.ANOVA_ONE_WAY_FROM_SUMMARY(n, mean, sd)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric cell or rectangular range | see limits | n | Counts of the groups, one range, each at least 1; at least two groups. |
| `mean` | numeric cell or rectangular range | see limits | mean | Means of the groups, one range, same length as n. |
| `sd` | numeric cell or rectangular range | see limits | sd | Standard deviations of the groups, one range, same length as n, 0 or more. |

**Result:** One-way analysis of variance from the count, mean and standard deviation of each group. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.ANOVA_ONE_WAY_FROM_SUMMARY({4,4,4},{4.125,4.9,4.45},{0.17,0.18,0.12})
```

```text
[[1.21166666667, 0.227100000000, 1.43876666667, 2.00000000000, 9.00000000000, 0.605833333333, 0.0252333333333, 24.0092470277, 0.000246615546103, 0.842156476612, 0.793169398907]]
```

**Method:** The sums of squares of `ANOVA_ONE_WAY`, rebuilt from the counts, means and standard deviations.

### anova_one_way

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Call:** `=STATS.ANOVA_ONE_WAY(g1, g2, g3, g4, g5, g6)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g1` | numeric cell or rectangular range | see limits | g1 | Group of finite values in the data unit, one range. |
| `g2` | numeric cell or rectangular range | see limits | g2 | Group of finite values in the data unit, one range. |
| `g3` | numeric cell or rectangular range | see limits | g3 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g4` | numeric cell or rectangular range | see limits | g4 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g5` | numeric cell or rectangular range | see limits | g5 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g6` | numeric cell or rectangular range | see limits | g6 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |

**Result:** One-way analysis of variance of two to six groups; each group is one range. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.ANOVA_ONE_WAY({4.1,4.3,3.9,4.2},{4.8,5.0,4.7,5.1},{4.4,4.6,4.5,4.3})
```

```text
[[1.21166666667, 0.237500000000, 1.44916666667, 2.00000000000, 9.00000000000, 0.605833333333, 0.0263888888889, 22.9578947368, 0.000292047673566, 0.836112708453, 0.785391566265]]
```

**Method:** Between-group and within-group sums of squares, F = MS between / MS within, p-value from the F distribution.

### autocorrelation_biased

**In plain words:** Measure how strongly a series resembles itself shifted by 0 to a chosen number of steps. Use this on time-ordered values; lag 0 is always 1.

**Call:** `=STATS.AUTOCORRELATION_BIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 unitless values, from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCORRELATION_BIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[1.00000000000, 0.406250000000, 0.125000000000, 0.0312500000000]]
```

**Method:** Divide the biased autocovariance at each lag by the one at lag 0.

### autocorrelation_unbiased

**In plain words:** Measure how strongly a series resembles itself shifted by 0 to a chosen number of steps, with the unbiased divisor. Use this on time-ordered values.

**Call:** `=STATS.AUTOCORRELATION_UNBIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 unitless values, from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCORRELATION_UNBIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[1.00000000000, 0.464285714286, 0.166666666667, 0.0500000000000]]
```

**Method:** Divide the unbiased autocovariance at each lag by the one at lag 0.

### autocovariance_biased

**In plain words:** Measure how much a series varies together with itself shifted by 0 to a chosen number of steps. Use this on time-ordered values.

**Call:** `=STATS.AUTOCOVARIANCE_BIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 values in U², from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCOVARIANCE_BIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[4.00000000000, 1.62500000000, 0.500000000000, 0.125000000000]]
```

**Method:** Sum the products of centred values at each lag with compensation and divide by the count n.

### autocovariance_unbiased

**In plain words:** Measure how much a series varies together with itself shifted by 0 to a chosen number of steps, with the unbiased divisor. Use this on time-ordered values.

**Call:** `=STATS.AUTOCOVARIANCE_UNBIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 values in U², from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCOVARIANCE_UNBIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[4.00000000000, 1.85714285714, 0.666666666667, 0.200000000000]]
```

**Method:** Sum the products of centred values at each lag with compensation and divide by n minus the lag.

### bandwidth_scott

**In plain words:** Choose a smoothing width for a kernel density estimate with Scott's rule. Use it as the bandwidth argument of the kernel functions.

**Call:** `=STATS.BANDWIDTH_SCOTT(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bandwidth in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BANDWIDTH_SCOTT({2,4,4,4,5,5,7,9})
```

```text
1.41061329179
```

**Method:** Scale the standard deviation by the count to the power of minus one fifth.

### bandwidth_silverman

**In plain words:** Choose a smoothing width for a kernel density estimate with Silverman's rule. Use it as the bandwidth argument of the kernel functions.

**Call:** `=STATS.BANDWIDTH_SILVERMAN(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bandwidth in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BANDWIDTH_SILVERMAN({2,4,4,4,5,5,7,9})
```

```text
1.49415522916
```

**Method:** Scale the smaller of the standard deviation and the scaled interquartile range by the count to the power of minus one fifth.

### bartlett_from_summary

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Call:** `=STATS.BARTLETT_FROM_SUMMARY(n, variance)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric cell or rectangular range | see limits | n | Counts of the groups, one range, each at least 2; at least two groups. |
| `variance` | numeric cell or rectangular range | see limits | variance | Variances of the groups, one range, same length as n, in the squared data unit. |

**Result:** Bartlett test of equal variances from the count and variance of each group. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.BARTLETT_FROM_SUMMARY({4,4,4},{0.0289,0.0324,0.0144})
```

```text
[[0.457961956678, 2.00000000000, 0.795343662119]]
```

**Method:** The Bartlett statistic from the counts and variances.

### bartlett

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Call:** `=STATS.BARTLETT(g1, g2, g3, g4, g5, g6)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g1` | numeric cell or rectangular range | see limits | g1 | Group of finite values in the data unit, one range. |
| `g2` | numeric cell or rectangular range | see limits | g2 | Group of finite values in the data unit, one range. |
| `g3` | numeric cell or rectangular range | see limits | g3 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g4` | numeric cell or rectangular range | see limits | g4 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g5` | numeric cell or rectangular range | see limits | g5 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g6` | numeric cell or rectangular range | see limits | g6 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |

**Result:** Bartlett test of equal variances of two to six groups; each group is one range. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.BARTLETT({4.1,4.3,3.9,4.2},{4.8,5.0,4.7,5.1},{4.4,4.6,4.5,4.3})
```

```text
[[0.328792115833, 2.00000000000, 0.848405937442]]
```

**Method:** Bartlett's statistic from the pooled and the group variances; p-value from the chi-square distribution.

### bin_width_freedman_diaconis

**In plain words:** Choose a histogram bin width from the spread of the middle half of the data. Use it when a few extreme values should not widen the bins.

**Call:** `=STATS.BIN_WIDTH_FREEDMAN_DIACONIS(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bin width in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BIN_WIDTH_FREEDMAN_DIACONIS({2,4,4,4,5,5,7,9})
```

```text
1.50000000000
```

**Method:** Take twice the interquartile range divided by the cube root of the count.

### bin_width_scott

**In plain words:** Choose a histogram bin width from the standard deviation of the data.

**Call:** `=STATS.BIN_WIDTH_SCOTT(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bin width in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BIN_WIDTH_SCOTT({2,4,4,4,5,5,7,9})
```

```text
3.73185447133
```

**Method:** Scale the standard deviation by the cube root of the count.

### bin_width_sturges

**In plain words:** Choose a histogram bin width from the range of the data and a bin count based on the logarithm of the sample size.

**Call:** `=STATS.BIN_WIDTH_STURGES(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bin width in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BIN_WIDTH_STURGES({2,4,4,4,5,5,7,9})
```

```text
1.75000000000
```

**Method:** Divide the data range by the number of bins from Sturges' rule.

### t_test_two_sample_from_summary

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Call:** `=STATS.T_TEST_TWO_SAMPLE_FROM_SUMMARY(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean1` | numeric cell or scalar | see limits | mean1 | Mean of the first sample, in the data unit. |
| `sd1` | numeric cell or scalar | see limits | sd1 | Standard deviation of the first sample, 0 or more. |
| `n1` | numeric cell or scalar | see limits | n1 | Count of the first sample, at least 2. |
| `mean2` | numeric cell or scalar | see limits | mean2 | Mean of the second sample, in the data unit. |
| `sd2` | numeric cell or scalar | see limits | sd2 | Standard deviation of the second sample, 0 or more. |
| `n2` | numeric cell or scalar | see limits | n2 | Count of the second sample, at least 2. |
| `variances` | numeric cell or scalar | see limits | variances | Variances, unitless: 0 pooled, 1 welch. |
| `confidence` | numeric cell or scalar | see limits | confidence | Confidence level, unitless, between 0 and 1. |

**Result:** Two-sample t test from the means, standard deviations and counts. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.T_TEST_TWO_SAMPLE_FROM_SUMMARY(5.05,0.18,6,5.72,0.27,6,1,0.95)
```

```text
[[-5.05750408585, 8.71134020619, 0.000755329519075, 0.000377664759537, 0.999622335240, -0.670000000000, 0.132476412995, -0.971203050821, -0.368796949179]]
```

**Method:** The formulas of `T_TEST_TWO_SAMPLE` with the given means, standard deviations and counts.

### t_test_two_sample

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Call:** `=STATS.T_TEST_TWO_SAMPLE(x, y, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | see limits | x | First sample in the data unit. At least two finite values. |
| `y` | numeric cell or rectangular range | see limits | y | Second sample in the data unit. At least two finite values. |
| `variances` | numeric cell or scalar | see limits | variances | Variances, unitless: 0 pooled, 1 welch. |
| `confidence` | numeric cell or scalar | see limits | confidence | Confidence level, unitless, between 0 and 1. |

**Result:** Two-sample t test of the difference of means, pooled or Welch. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.T_TEST_TWO_SAMPLE({5.1,4.9,5.3,5.0,4.8,5.2},{5.6,5.9,5.4,6.1,5.8,5.5},1,0.95)
```

```text
[[-5.04754465125, 9.01144298614, 0.000689957341219, 0.000344978670609, 0.999655021329, -0.666666666667, 0.132077418374, -0.965388720779, -0.367944612554]]
```

**Method:** Pooled or Welch t statistic with its degrees of freedom; p-values and interval from the Student t distribution.

### t_test_paired

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Call:** `=STATS.T_TEST_PAIRED(x, y, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | see limits | x | First sample in the data unit. At least two finite values. |
| `y` | numeric cell or rectangular range | see limits | y | Second sample in the data unit. Same length as x. |
| `confidence` | numeric cell or scalar | see limits | confidence | Confidence level, unitless, between 0 and 1. |

**Result:** Paired t test of the mean of the differences x minus y. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.T_TEST_PAIRED({10.2,11.1,9.8,10.5,10.9},{9.6,10.4,9.9,9.8,10.1},0.95)
```

```text
[[3.31095243322, 4.00000000000, 0.0296280308832, 0.985185984558, 0.0148140154416, 0.540000000000, 0.163095064303, 0.0871755070340, 0.992824492966]]
```

**Method:** The one-sample test of the differences x - y against 0.

### t_test_one_sample_from_summary

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Call:** `=STATS.T_TEST_ONE_SAMPLE_FROM_SUMMARY(mean, sd, n, mu0, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | numeric cell or scalar | see limits | mean | Sample mean, in the data unit. |
| `sd` | numeric cell or scalar | see limits | sd | Sample standard deviation, in the data unit, 0 or more. |
| `n` | numeric cell or scalar | see limits | n | Count of values, at least 2. |
| `mu0` | numeric cell or scalar | see limits | mu0 | Mean under the null hypothesis, in the data unit. |
| `confidence` | numeric cell or scalar | see limits | confidence | Confidence level, unitless, between 0 and 1. |

**Result:** One-sample t test from the mean, standard deviation and count. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.T_TEST_ONE_SAMPLE_FROM_SUMMARY(5.05,0.18,6,5,0.95)
```

```text
[[0.680413817440, 5.00000000000, 0.526466156304, 0.736766921848, 0.263233078152, 5.05000000000, 0.0734846922835, 4.86110158482, 5.23889841518]]
```

**Method:** The formulas of `T_TEST_ONE_SAMPLE` with the given mean, standard deviation and count.

### t_test_one_sample

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Call:** `=STATS.T_TEST_ONE_SAMPLE(x, mu0, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | see limits | x | Sample values in the data unit. At least two finite values. |
| `mu0` | numeric cell or scalar | see limits | mu0 | Mean under the null hypothesis, in the data unit. |
| `confidence` | numeric cell or scalar | see limits | confidence | Confidence level, unitless, between 0 and 1. |

**Result:** The groups given as ranges, in order; a range left out by Excel is skipped. */ function groupList(ranges: (number[][] | null | undefined)[]): number[][] { const out: number[][] = []; for (const r of ranges) { if (Array.isArray(r)) out.push(cells(r)); } return out; }  const CENTRES: readonly string[] = Object.freeze(["mean", "median", "trimmed"]);  /** One-sample Student t test of the mean against mu0, with a confidence interval. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.T_TEST_ONE_SAMPLE({5.1,4.9,5.3,5.0,4.8,5.2},5,0.95)
```

```text
[[0.654653670708, 5.00000000000, 0.541604560793, 0.729197719603, 0.270802280397, 5.05000000000, 0.0763762615826, 4.85366856930, 5.24633143070]]
```

**Method:** t = (mean - mu0) / (s / sqrt(n)) with df = n - 1; p-values from the Student t distribution.

### levene

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Call:** `=STATS.LEVENE(centre, trim, g1, g2, g3, g4, g5, g6)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `centre` | numeric cell or scalar | see limits | centre | Centre, unitless: 0 mean, 1 median, 2 trimmed. |
| `trim` | numeric cell or scalar | see limits | trim | Trimmed fraction in [0, 0.5), unitless; used for centre 2 only. |
| `g1` | numeric cell or rectangular range | see limits | g1 | Group of finite values in the data unit, one range. |
| `g2` | numeric cell or rectangular range | see limits | g2 | Group of finite values in the data unit, one range. |
| `g3` | numeric cell or rectangular range | see limits | g3 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g4` | numeric cell or rectangular range | see limits | g4 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g5` | numeric cell or rectangular range | see limits | g5 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g6` | numeric cell or rectangular range | see limits | g6 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |

**Result:** Levene test of equal variances of two to six groups; each group is one range. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.LEVENE(1,0,{4.1,4.3,3.9,4.2},{4.8,5.0,4.7,5.1},{4.4,4.6,4.5,4.3})
```

```text
[[0.473684210526, 2.00000000000, 9.00000000000, 0.637388726720]]
```

**Method:** One-way analysis of variance of the absolute deviations from the group centre.

### kruskal_wallis

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Call:** `=STATS.KRUSKAL_WALLIS(g1, g2, g3, g4, g5, g6)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g1` | numeric cell or rectangular range | see limits | g1 | Group of finite values in the data unit, one range. |
| `g2` | numeric cell or rectangular range | see limits | g2 | Group of finite values in the data unit, one range. |
| `g3` | numeric cell or rectangular range | see limits | g3 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g4` | numeric cell or rectangular range | see limits | g4 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g5` | numeric cell or rectangular range | see limits | g5 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g6` | numeric cell or rectangular range | see limits | g6 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |

**Result:** Kruskal-Wallis rank test of two to six groups; each group is one range. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.KRUSKAL_WALLIS({4.1,4.3,3.9,4.2},{4.8,5.0,4.7,5.1},{4.4,4.6,4.5,4.35})
```

```text
[[9.84615384615, 2.00000000000, 0.00727670649933, 1.00000000000]]
```

**Method:** H from the rank sums of the groups with tie correction; p-value from the chi-square distribution with k - 1 degrees of freedom.

### hedges_g

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Call:** `=STATS.HEDGES_G(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | see limits | x | First sample in the data unit. At least two finite values. |
| `y` | numeric cell or rectangular range | see limits | y | Second sample in the data unit. At least two finite values. |

**Result:** Hedges' g: Cohen's d with the small-sample correction. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.HEDGES_G({5.1,4.9,5.3,5.0,4.8,5.2},{5.6,5.9,5.4,6.1,5.8,5.5})
```

```text
-2.69003193521
```

**Method:** Cohen's d times the small-sample correction factor.

### f_test_variances

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Call:** `=STATS.F_TEST_VARIANCES(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | see limits | x | First sample in the data unit. At least two finite values. |
| `y` | numeric cell or rectangular range | see limits | y | Second sample in the data unit. At least two finite values. |

**Result:** F test of the ratio of the variances of two samples. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.F_TEST_VARIANCES({5.1,4.9,5.3,5.0,4.8,5.2},{5.6,5.9,5.4,6.1,5.8,5.5})
```

```text
[[0.502392344498, 5.00000000000, 5.00000000000, 0.234023440183, 0.765976559817, 0.468046880367]]
```

**Method:** F is the ratio of the sample variances; p-values come from the F distribution.

### cohen_d

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Call:** `=STATS.COHEN_D(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | see limits | x | First sample in the data unit. At least two finite values. |
| `y` | numeric cell or rectangular range | see limits | y | Second sample in the data unit. At least two finite values. |

**Result:** Cohen's d: difference of means over the pooled standard deviation. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.COHEN_D({5.1,4.9,5.3,5.0,4.8,5.2},{5.6,5.9,5.4,6.1,5.8,5.5})
```

```text
-2.91420126315
```

**Method:** Difference of means over the pooled standard deviation.

### brown_forsythe

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Call:** `=STATS.BROWN_FORSYTHE(g1, g2, g3, g4, g5, g6)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g1` | numeric cell or rectangular range | see limits | g1 | Group of finite values in the data unit, one range. |
| `g2` | numeric cell or rectangular range | see limits | g2 | Group of finite values in the data unit, one range. |
| `g3` | numeric cell or rectangular range | see limits | g3 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g4` | numeric cell or rectangular range | see limits | g4 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g5` | numeric cell or rectangular range | see limits | g5 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |
| `g6` | numeric cell or rectangular range | see limits | g6 | Group of finite values in the data unit, one range. Leave out when there is no such group. Optional: leave out when there is no such group. |

**Result:** Brown-Forsythe test of equal variances (Levene about the median) of two to six groups. All numbers use double precision. Office add-in only: the XLL does not have this function yet.

**Errors:** `#NUM!`: A value is not finite, a sample has fewer than 2 values, confidence is not between 0 and 1, or there is no spread (a zero standard error). Correct the stated input. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details.

**Example:** Values are in the unit of your data.

```excel
=STATS.BROWN_FORSYTHE({4.1,4.3,3.9,4.2},{4.8,5.0,4.7,5.1},{4.4,4.6,4.5,4.3})
```

```text
[[0.473684210526, 2.00000000000, 9.00000000000, 0.637388726720]]
```

**Method:** `LEVENE` with the median as the centre.

### autocorrelation_biased

**In plain words:** Measure how strongly a series resembles itself shifted by 0 to a chosen number of steps. Use this on time-ordered values; lag 0 is always 1.

**Call:** `=STATS.AUTOCORRELATION_BIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 unitless values, from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCORRELATION_BIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[1.00000000000, 0.406250000000, 0.125000000000, 0.0312500000000]]
```

**Method:** Divide the biased autocovariance at each lag by the one at lag 0.

### autocorrelation_unbiased

**In plain words:** Measure how strongly a series resembles itself shifted by 0 to a chosen number of steps, with the unbiased divisor. Use this on time-ordered values.

**Call:** `=STATS.AUTOCORRELATION_UNBIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 unitless values, from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCORRELATION_UNBIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[1.00000000000, 0.464285714286, 0.166666666667, 0.0500000000000]]
```

**Method:** Divide the unbiased autocovariance at each lag by the one at lag 0.

### autocovariance_biased

**In plain words:** Measure how much a series varies together with itself shifted by 0 to a chosen number of steps. Use this on time-ordered values.

**Call:** `=STATS.AUTOCOVARIANCE_BIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 values in U², from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCOVARIANCE_BIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[4.00000000000, 1.62500000000, 0.500000000000, 0.125000000000]]
```

**Method:** Sum the products of centred values at each lag with compensation and divide by the count n.

### autocovariance_unbiased

**In plain words:** Measure how much a series varies together with itself shifted by 0 to a chosen number of steps, with the unbiased divisor. Use this on time-ordered values.

**Call:** `=STATS.AUTOCOVARIANCE_UNBIASED(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** One row of maxLag + 1 values in U², from lag 0 to maxLag. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.AUTOCOVARIANCE_UNBIASED({2,4,4,4,5,5,7,9},3)
```

```text
[[4.00000000000, 1.85714285714, 0.666666666667, 0.200000000000]]
```

**Method:** Sum the products of centred values at each lag with compensation and divide by n minus the lag.

### bandwidth_scott

**In plain words:** Choose a smoothing width for a kernel density estimate with Scott's rule. Use it as the bandwidth argument of the kernel functions.

**Call:** `=STATS.BANDWIDTH_SCOTT(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bandwidth in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BANDWIDTH_SCOTT({2,4,4,4,5,5,7,9})
```

```text
1.41061329179
```

**Method:** Multiply the sample standard deviation by the count to the power of minus one fifth.

### bandwidth_silverman

**In plain words:** Choose a smoothing width for a kernel density estimate with Silverman's rule. Use it as the bandwidth argument of the kernel functions.

**Call:** `=STATS.BANDWIDTH_SILVERMAN(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bandwidth in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BANDWIDTH_SILVERMAN({2,4,4,4,5,5,7,9})
```

```text
1.49415522916
```

**Method:** Multiply the sample standard deviation by the count to the power of minus one fifth and by (4/3) to the power of one fifth.

### bin_width_freedman_diaconis

**In plain words:** Choose a histogram bin width from the spread of the middle half of the data. Use it when a few extreme values should not widen the bins.

**Call:** `=STATS.BIN_WIDTH_FREEDMAN_DIACONIS(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bin width in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BIN_WIDTH_FREEDMAN_DIACONIS({2,4,4,4,5,5,7,9})
```

```text
1.50000000000
```

**Method:** Divide twice the interquartile range by the cube root of the count.

### bin_width_scott

**In plain words:** Choose a histogram bin width from the standard deviation of the data.

**Call:** `=STATS.BIN_WIDTH_SCOTT(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bin width in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BIN_WIDTH_SCOTT({2,4,4,4,5,5,7,9})
```

```text
3.73185447133
```

**Method:** Divide 3.49 times the sample standard deviation by the cube root of the count.

### bin_width_sturges

**In plain words:** Choose a histogram bin width from the range of the data and a bin count based on the logarithm of the sample size.

**Call:** `=STATS.BIN_WIDTH_STURGES(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The bin width in U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in one column.

```excel
=STATS.BIN_WIDTH_STURGES({2,4,4,4,5,5,7,9})
```

```text
1.75000000000
```

**Method:** Divide the data range by the Sturges bin count, which is the base-2 logarithm of the count rounded up, plus one.

### fisher_conditional_odds_ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:** `=STATS.FISHER_CONDITIONAL_ODDS_RATIO(table)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric 2-by-2 range | none | Event and no-event counts for two groups | 2 by 2 nonnegative integer counts; total below 2^53. |

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN. All numbers use double precision.

**Errors:** `#NUM!`: The table total overflows or exceeds its permitted range. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Rows are two treatment groups. Columns count recovery and no recovery.

```excel
=STATS.FISHER_CONDITIONAL_ODDS_RATIO({8,2;3,7})
```

```text
8.15383541450
```

**Method:** Search log odds until the conditional expected count equals the observed count.

### fisher_exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:** `=STATS.FISHER_EXACT(table, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric 2-by-2 range | none | Event and no-event counts for two groups | 2 by 2 nonnegative integer counts; total below 2^53. |
| `alternative` | numeric cell or scalar | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |

**Result:** One row: statistic, then p-value. Unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero. All numbers use double precision.

**Errors:** `#NUM!`: The table total overflows or exceeds its permitted range. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Rows are two treatment groups. Columns count recovery and no recovery.

```excel
=STATS.FISHER_EXACT({8,2;3,7},0)
```

```text
[[9.33333333333, 0.0697785186949]]
```

**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### fisher_odds_ratio_interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:** `=STATS.FISHER_ODDS_RATIO_INTERVAL(table, confidence, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric 2-by-2 range | none | Event and no-event counts for two groups | 2 by 2 nonnegative integer counts; total below 2^53. |
| `confidence` | numeric cell or scalar | none | Requested coverage rate | Unitless confidence, finite and strictly between zero and one. |
| `alternative` | numeric cell or scalar | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |

**Result:** One row: lower, then upper. Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity). All numbers use double precision.

**Errors:** `#NUM!`: The table total overflows or exceeds its permitted range. Confidence is invalid. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Rows are two treatment groups. Columns count recovery and no recovery.

```excel
=STATS.FISHER_ODDS_RATIO_INTERVAL({8,2;3,7},0.95,0)
```

```text
[[0.882115186937, 127.009025324]]
```

**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### histogram_counts

**In plain words:** Count how many values fall in each bin. Use this to see the shape of a sample.

**Call:** `=STATS.HISTOGRAM_COUNTS(data, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `edges` | numeric cell or rectangular range | U | Bin edges | At least two finite values in the data unit, strictly increasing. |

**Result:** One row of edges.length − 1 whole counts, without unit. Values outside the edges are not counted. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings and three bins.

```excel
=STATS.HISTOGRAM_COUNTS({2,4,4,4,5,5,7,9},{0,3,6,9})
```

```text
[[1.00000000000, 5.00000000000, 2.00000000000]]
```

**Method:** Place each value in its bin; the last bin includes its upper edge.

### histogram_density

**In plain words:** Find the share of values per unit width in each bin. Use this to compare histograms with unequal bins.

**Call:** `=STATS.HISTOGRAM_DENSITY(data, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `edges` | numeric cell or rectangular range | U | Bin edges | At least two finite values in the data unit, strictly increasing. |

**Result:** One row of edges.length − 1 densities in 1/U. Values outside the edges are not counted. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings and three bins.

```excel
=STATS.HISTOGRAM_DENSITY({2,4,4,4,5,5,7,9},{0,3,6,9})
```

```text
[[0.0416666666667, 0.208333333333, 0.0833333333333]]
```

**Method:** Divide each bin count by the total count and the bin width.

### histogram_equal_counts

**In plain words:** Count how many values fall in each of equal-width bins between two limits.

**Call:** `=STATS.HISTOGRAM_EQUAL_COUNTS(data, lo, hi, bins)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `lo` | numeric cell | U | Lower limit of the bins | Finite, in the data unit, below hi. |
| `hi` | numeric cell | U | Upper limit of the bins | Finite, in the data unit, above lo. |
| `bins` | numeric cell | none | Number of equal bins | Whole unitless number, at least 1. |

**Result:** One row of bins whole counts, without unit. Values outside the limits are not counted. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings and five bins.

```excel
=STATS.HISTOGRAM_EQUAL_COUNTS({2,4,4,4,5,5,7,9},0,10,5)
```

```text
[[0.00000000000, 1.00000000000, 5.00000000000, 1.00000000000, 1.00000000000]]
```

**Method:** Divide the interval from lo to hi into equal bins and count each value in its bin.

### histogram_equal_density

**In plain words:** Find the share of values per unit width in each of equal-width bins between two limits.

**Call:** `=STATS.HISTOGRAM_EQUAL_DENSITY(data, lo, hi, bins)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `lo` | numeric cell | U | Lower limit of the bins | Finite, in the data unit, below hi. |
| `hi` | numeric cell | U | Upper limit of the bins | Finite, in the data unit, above lo. |
| `bins` | numeric cell | none | Number of equal bins | Whole unitless number, at least 1. |

**Result:** One row of bins densities in 1/U. Values outside the limits are not counted. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings and five bins.

```excel
=STATS.HISTOGRAM_EQUAL_DENSITY({2,4,4,4,5,5,7,9},0,10,5)
```

```text
[[0.00000000000, 0.0625000000000, 0.312500000000, 0.0625000000000, 0.0625000000000]]
```

**Method:** Divide the interval from lo to hi into equal bins, then divide each count by the total count and the bin width.

### histogram_weighted

**In plain words:** Add the weights of the values in each bin. Use this when observations count unequally.

**Call:** `=STATS.HISTOGRAM_WEIGHTED(data, weights, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as the data, positive sum. |
| `edges` | numeric cell or rectangular range | U | Bin edges | At least two finite values in the data unit, strictly increasing. |

**Result:** One row of edges.length − 1 weight sums in weight units. Values outside the edges are not counted. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings have weights.

```excel
=STATS.HISTOGRAM_WEIGHTED({2,4,4,4,5,5,7,9},{1,1,2,1,1,1,1,1},{0,3,6,9})
```

```text
[[1.00000000000, 6.00000000000, 2.00000000000]]
```

**Method:** Add the weight of each value to its bin with compensated sums.

### histogram_weighted_density

**In plain words:** Find the weighted share of values per unit width in each bin.

**Call:** `=STATS.HISTOGRAM_WEIGHTED_DENSITY(data, weights, edges)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as the data, positive sum. |
| `edges` | numeric cell or rectangular range | U | Bin edges | At least two finite values in the data unit, strictly increasing. |

**Result:** One row of edges.length − 1 densities in 1/U. Values outside the edges are not counted. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings have weights.

```excel
=STATS.HISTOGRAM_WEIGHTED_DENSITY({2,4,4,4,5,5,7,9},{1,1,2,1,1,1,1,1},{0,3,6,9})
```

```text
[[0.0370370370370, 0.222222222222, 0.0740740740741]]
```

**Method:** Divide each bin weight sum by the total weight and the bin width.

### hodges_lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:** `=STATS.HODGES_LEHMANN(data, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least n * (n + 1) / 2 cells, n = n. |

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The pair count overflows or reaches the count limit above, or scratch is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.HODGES_LEHMANN({12,14,15,19},{0,0,0,0,0,0,0,0,0,0})
```

```text
14.7500000000
```

**Method:** Build all pair midpoints in scratch and take their median.

### hodges_lehmann_shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:** `=STATS.HODGES_LEHMANN_SHIFT(x, y, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least n * m cells. |

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The difference count overflows or reaches the count limit above, a difference is nonfinite, or scratch is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.HODGES_LEHMANN_SHIFT({12,14,15,19},{10,13,16,18},{0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0})
```

```text
1.00000000000
```

**Method:** Form all cross-sample differences and take their median.

### iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:** `=STATS.IQR(data, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `kind` | numeric cell or scalar | none | Quantile rule | Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). |

**Result:** The interquartile range in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.IQR({12,14,15,19},6)
```

```text
2.50000000000
```

**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### kde_gaussian

**In plain words:** Estimate how dense the data are around one point by smoothing each value with a bell curve.

**Call:** `=STATS.KDE_GAUSSIAN(data, bandwidth, at)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `bandwidth` | numeric cell | U | Smoothing width of the kernel | Finite and positive, in the data unit. |
| `at` | numeric cell | U | Point at which to evaluate | Finite, in the data unit. |

**Result:** The density at the point in 1/U. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings and a bandwidth of 1.

```excel
=STATS.KDE_GAUSSIAN({2,4,4,4,5,5,7,9},1,4)
```

```text
0.217399073986
```

**Method:** Average the Gaussian kernels centred at the data values, scaled by the bandwidth.

### kde_gaussian_cdf

**In plain words:** Estimate the share of the population at or below one point by smoothing each value with a bell curve.

**Call:** `=STATS.KDE_GAUSSIAN_CDF(data, bandwidth, at)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `bandwidth` | numeric cell | U | Smoothing width of the kernel | Finite and positive, in the data unit. |
| `at` | numeric cell | U | Point at which to evaluate | Finite, in the data unit. |

**Result:** The cumulative probability between 0 and 1, without unit. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings and a bandwidth of 1.

```excel
=STATS.KDE_GAUSSIAN_CDF({2,4,4,4,5,5,7,9},1,4)
```

```text
0.349488820075
```

**Method:** Average the normal distribution functions centred at the data values, scaled by the bandwidth.

### kendall_tau_b

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:** `=STATS.KENDALL_TAU_B(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit; at least two finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit; finite, same length as x. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit above. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.KENDALL_TAU_B({12,14,15,19},{10,13,16,18})
```

```text
1.00000000000
```

**Method:** Compare every pair and adjust agreement counts for ties.

### kendall_tau_b_merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:** `=STATS.KENDALL_TAU_B_MERGE(x, y, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit; at least two finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit; finite, same length as x. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least 3 * n cells. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit above. Scratch is too short or its size overflows. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.KENDALL_TAU_B_MERGE({12,14,15,19},{10,13,16,18},{0,0,0,0,0,0,0,0,0,0,0,0})
```

```text
1.00000000000
```

**Method:** Sort paired values and count reversed pairs with merge sorting.

### kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:** `=STATS.KURTOSIS(data, bias)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Finite values in the data unit; at least one value, corrected four. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `bias` | numeric cell or scalar | none | Population adjustment choice | Unitless code: 0 biased, 1 corrected. |

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Zero spread prevents this result. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.KURTOSIS({12,14,15,19},1)
```

```text
1.50000000000
```

**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### linear_band

**In plain words:** Predict the response at one x value and give a confidence band for the line and a prediction band for a new observation.

**Call:** `=STATS.LINEAR_BAND(x, y, at, level)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | Explanatory values | At least two finite values; not all equal. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |
| `at` | numeric cell | U | Point at which to evaluate | Finite, in the data unit. |
| `level` | numeric cell | none | Confidence level | Unitless, strictly between 0 and 1. |

**Result:** One row of estimate, conf_lower, conf_upper, pred_lower and pred_upper, all in the unit of y. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Six measured pairs and a 95 percent level.

```excel
=STATS.LINEAR_BAND({1,2,3,4,5,6},{2.5,4.5,6.5,8,10.5,12},3.5,0.95)
```

```text
[[7.33333333333, 7.07688017571, 7.58978649096, 6.65482205533, 8.01184461134]]
```

**Method:** Fit the least-squares line and widen the estimate by Student-t quantiles of the stated level.

### linear_fit

**In plain words:** Fit a straight line to paired measurements and report how well it fits. Use this to see how y changes with x.

**Call:** `=STATS.LINEAR_FIT(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | Explanatory values | At least two finite values; not all equal. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |

**Result:** One row of slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope and df. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Six measured pairs.

```excel
=STATS.LINEAR_FIT({1,2,3,4,5,6},{2.5,4.5,6.5,8,10.5,12})
```

```text
[[1.91428571429, 0.633333333333, 0.0540848413886, 0.210630195758, -0.0102380952381, 0.996817172465, 0.226253124156, 35.3941264343, 0.00000380293431159, 4.00000000000]]
```

**Method:** Solve the least-squares problem; the p-value uses the Student-t distribution with n − 2 degrees of freedom.

### linear_fit_origin

**In plain words:** Fit a straight line that must pass through the origin. Use this when y is zero whenever x is zero.

**Call:** `=STATS.LINEAR_FIT_ORIGIN(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | Explanatory values | At least two finite values; not all equal. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |

**Result:** One row of slope, slope_se, r_squared, residual_sd, t_slope, p_slope and df. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Six measured pairs.

```excel
=STATS.LINEAR_FIT_ORIGIN({1,2,3,4,5,6},{2.5,4.5,6.5,8,10.5,12})
```

```text
[[2.06043956044, 0.0383042308966, 0.998274980833, 0.365399074324, 53.7914353640, 4.19886014658e-8, 5.00000000000]]
```

**Method:** Divide the sum of products by the sum of squares of x; the p-value uses the Student-t distribution with n − 1 degrees of freedom.

### linear_fit_weighted

**In plain words:** Fit a straight line when pairs have different weights. Use this when some measurements are more reliable.

**Call:** `=STATS.LINEAR_FIT_WEIGHTED(x, y, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | Explanatory values | At least two finite values; not all equal. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as the data, positive sum. |

**Result:** One row of slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope and df. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Six measured pairs have weights.

```excel
=STATS.LINEAR_FIT_WEIGHTED({1,2,3,4,5,6},{2.5,4.5,6.5,8,10.5,12},{1,1,2,2,1,1})
```

```text
[[1.90277777778, 0.652777777778, 0.0644001284409, 0.245228383097, -0.0145158179012, 0.995438875630, 0.273226605179, 29.5461798577, 0.00000781333746581, 4.00000000000]]
```

**Method:** Solve the weighted least-squares problem with weighted centred sums.

### ljung_box

**In plain words:** Test whether a series has any correlation with its own past. A large value points to dependence between the readings.

**Call:** `=STATS.LJUNG_BOX(data, maxLag)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or time-ordered values | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `maxLag` | numeric cell | none | Largest lag | Whole unitless number, below the number of values. |

**Result:** The Ljung-Box statistic, without unit. Data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Eight readings are in time order.

```excel
=STATS.LJUNG_BOX({2,4,4,4,5,5,7,9},3)
```

```text
2.11011904762
```

**Method:** Combine the squared autocorrelations of lags 1 to maxLag, each divided by n minus the lag.

### mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:** `=STATS.MAD(data, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least n cells. |

**Result:** A nonnegative spread in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or scratch is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.MAD({12,14,15,19},{0,0,0,0})
```

```text
1.50000000000
```

**Method:** Take the median of absolute distances from the sample median.

### mad_normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:** `=STATS.MAD_NORMAL(data, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least n cells. |

**Result:** A nonnegative spread in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or scratch is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.MAD_NORMAL({12,14,15,19},{0,0,0,0})
```

```text
2.22390332776
```

**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### mann_whitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:** `=STATS.MANN_WHITNEY(x, y, alternative, method, continuity, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit; nonempty and finite. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit; nonempty and finite. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `alternative` | numeric cell or scalar | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |
| `method` | numeric cell or scalar | none | Rank or test rule | Unitless code: 0 exact (no pooled ties, C(m+n,m) <= 2^51), 1 asymptotic. |
| `continuity` | numeric cell or scalar | none | Half-step adjustment for an approximation | Unitless flag: 0 false, 1 true; ignored for exact probabilities. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least m+n cells, exact also floor(m*n/2)+1. |

**Result:** One row: statistic, then p-value. Unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for binary32 and 53 for double. The approximation fails if rank variance is zero. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.MANN_WHITNEY({12,14,15,19},{10,13,16,18},0,0,0,{0,0,0,0,0,0,0,0,0})
```

```text
[[9.00000000000, 0.885714285714]]
```

**Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:** `=STATS.MEAN(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Finite values in the data unit; nonempty. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The arithmetic mean in U; data stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.MEAN({12,14,15,19})
```

```text
15.0000000000
```

**Method:** Sum with rounding compensation and correct the mean in a second pass.

### median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:** `=STATS.MEDIAN(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** The median in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.MEDIAN({12,14,15,19})
```

```text
14.5000000000
```

**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### multi_fit

**In plain words:** Fit a response to several terms at once. Use this for a line with extra terms or any linear model.

**Call:** `=STATS.MULTI_FIT(design, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `design` | numeric cell or rectangular range | none | One column per model term | Finite values; one row per y value; full column rank. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |

**Result:** One row of the coefficients, their standard errors, r_squared, residual_sd and df. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** The design has a column of ones and a column of x values.

```excel
=STATS.MULTI_FIT({1,1;1,2;1,3;1,4;1,5;1,6},{2.5,4.5,6.5,8,10.5,12})
```

```text
[[0.633333333333, 1.91428571429, 0.210630195758, 0.0540848413886, 0.996817172465, 0.226253124156, 4.00000000000]]
```

**Method:** Solve the least-squares problem for the design matrix and report standard errors from the residual variance.

### pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:** `=STATS.PEARSON(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit. At least two finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit. Equal length to x. At least two finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.PEARSON({12,14,15,19},{10,13,16,18})
```

```text
0.938172399720
```

**Method:** Use corrected sums of distances from the two means.

### pearson_test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:** `=STATS.PEARSON_TEST(x, y, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit. At least three finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit. Equal length to x. At least three finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `alternative` | numeric cell or scalar | none | Direction to test | Alternative, unitless: 0 two-sided, 1 less, 2 greater. |

**Result:** One row: statistic, then p-value. a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.PEARSON_TEST({12,14,15,19},{10,13,16,18},0)
```

```text
[[0.938172399720, 0.0618276002802]]
```

**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### poly_fit

**In plain words:** Fit a curve of a chosen degree to paired measurements. Use this when a straight line is too simple.

**Call:** `=STATS.POLY_FIT(x, y, degree, center)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | Explanatory values | At least two finite values; not all equal. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |
| `degree` | numeric cell | none | Polynomial degree | Whole unitless number below the number of pairs. |
| `center` | numeric cell | none | Offset subtracted from x | Finite, in the unit of x. |

**Result:** One row of degree + 1 coefficients, degree + 1 standard errors, r_squared, residual_sd and df. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Six measured pairs, degree 2 and centre 3.5.

```excel
=STATS.POLY_FIT({1,2,3,4,5,6},{2.5,4.5,6.5,8,10.5,12},2,3.5)
```

```text
[[7.35937500000, 1.91428571429, -0.00892857142857, 0.162901575692, 0.0619962693633, 0.0424459440143, 0.996863434493, 0.259349001853, 3.00000000000]]
```

**Method:** Fit powers of x minus the center by least squares and report standard errors from the residual variance.

### qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:** `=STATS.QN(data, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | At least two finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least n * (n - 1) / 2 cells, n = n. |

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or scratch is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.QN({12,14,15,19},{0,0,0,0,0,0})
```

```text
6.65743339796
```

**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:** `=STATS.QUANTILE(data, p, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `p` | numeric cell or scalar | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |
| `kind` | numeric cell or scalar | none | Quantile rule | Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). |

**Result:** A quantile in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The probability is invalid. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.QUANTILE({12,14,15,19},0.75,6)
```

```text
16.0000000000
```

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### quantile_sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:** `=STATS.QUANTILE_SORTED(sorted, p, kind)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | numeric cell or rectangular range | U | Measurements already in ascending order | Nonempty finite values in ascending order, in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `p` | numeric cell or scalar | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |
| `kind` | numeric cell or scalar | none | Quantile rule | Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). |

**Result:** A quantile in U. The input stays unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The probability is invalid. The input is not in increasing order. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.QUANTILE_SORTED({12,14,15,19},0.75,6)
```

```text
16.0000000000
```

**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `=STATS.RANK(data, method, order, out)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `method` | numeric cell or scalar | none | Rank or test rule | Unitless code: 0 average, 1 min, 2 max, 3 dense, 4 ordinal. |
| `order` | numeric cell or rectangular range | none | Workspace for sorted positions | Workspace, unitless; at least n cells. |
| `out` | numeric cell or rectangular range | none | Workspace for result ranks | Output workspace, unitless; at least n cells. |

**Result:** Ranks starting at 1, with no unit. Average shares the mean rank; Min and Max share end ranks. Dense uses consecutive group ranks. Ordinal breaks ties by input position. All numbers use double precision. Office results spill down a column; XLL results spill across one row.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Either output buffer is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.RANK({12,14,15,19},0,{0,0,0,0},{0,0,0,0})
```

```text
[[1.00000000000], [2.00000000000], [3.00000000000], [4.00000000000]]
```

**Method:** Sort input positions and assign ranks to each group of equal values.

### ratio_of_means

**In plain words:** Find the limits of the ratio of two sample means from raw samples. Use this when you want a confidence set for mean(x) / mean(y).

**Call:** `=STATS.RATIO_OF_MEANS(x, y, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | x | x | First sample in the data unit U. At least two finite values. Fewer than 2^53 values; XLL: not available. |
| `y` | numeric cell or rectangular range | V | y | y | Second sample in the data unit V. At least two finite values. Fewer than 2^53 values; XLL: not available. |
| `variances` | numeric cell or scalar | none | variances | variances | Variances, unitless: 0 pooled, 1 welch. Fewer than 2^53 values; XLL: not available. |
| `confidence` | numeric cell or scalar | none | confidence | confidence | Confidence level, unitless, between 0 and 1. Fewer than 2^53 values; XLL: not available. |

**Result:** One row of eight cells: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `status`. The last cell is the name of the status: `bounded`, `outside`, `at_most`, `at_least` or `unlimited`. A limit that does not exist is the `#N/A` error in its cell; it is never a number. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: The mean of y is zero, a value is not finite, a count is too small or the confidence is outside (0, 1). Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.RATIO_OF_MEANS({12,13.5,11.8,12.9,13.1},{6.1,5.8,6.4,6,5.7},0,0.95)
```

```text
[[2.11000000000, 8.00000000000, 2.30600413520, 1.90601996951, 2.35222300647, #N/A, #N/A, bounded]]
```

**Method:** Fieller set: the ratios that a t test does not refuse, from the roots of a quadratic in the ratio. Time N, no work memory.

### ratio_of_means_from_summary

**In plain words:** Find the limits of the ratio of two means from the means, standard deviations and counts. Use this when you do not have the samples.

**Call:** `=STATS.RATIO_OF_MEANS_FROM_SUMMARY(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean1` | numeric cell or scalar | U | mean1 | mean1 | Mean of the first sample, in the data unit U. Fewer than 2^53 values; XLL: not available. |
| `sd1` | numeric cell or scalar | U | sd1 | sd1 | Standard deviation of the first sample, in U, 0 or more. Fewer than 2^53 values; XLL: not available. |
| `n1` | numeric cell or scalar | none | n1 | n1 | Count of the first sample, at least 2. Fewer than 2^53 values; XLL: not available. |
| `mean2` | numeric cell or scalar | V | mean2 | mean2 | Mean of the second sample, in the data unit V. Not zero. Fewer than 2^53 values; XLL: not available. |
| `sd2` | numeric cell or scalar | V | sd2 | sd2 | Standard deviation of the second sample, in V, 0 or more. Fewer than 2^53 values; XLL: not available. |
| `n2` | numeric cell or scalar | none | n2 | n2 | Count of the second sample, at least 2. Fewer than 2^53 values; XLL: not available. |
| `variances` | numeric cell or scalar | none | variances | variances | Variances, unitless: 0 pooled, 1 welch. Fewer than 2^53 values; XLL: not available. |
| `confidence` | numeric cell or scalar | none | confidence | confidence | Confidence level, unitless, between 0 and 1. Fewer than 2^53 values; XLL: not available. |

**Result:** One row of eight cells: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `status`. The last cell is the name of the status: `bounded`, `outside`, `at_most`, `at_least` or `unlimited`. A limit that does not exist is the `#N/A` error in its cell; it is never a number. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: The mean of y is zero, a value is not finite, a count is too small or the confidence is outside (0, 1). Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.RATIO_OF_MEANS_FROM_SUMMARY(12.5,0.7,5,6,0.3,5,1,0.95)
```

```text
[[2.08333333333, 7.89940723042, 2.31112554865, 1.92694705308, 2.25087712244, #N/A, #N/A, bounded]]
```

**Method:** Fieller set: the ratios that a t test does not refuse, from the roots of a quadratic in the ratio. Time N, no work memory.

### ratio_of_means_paired

**In plain words:** Find the limits of the ratio of two means for paired samples. Use this when each x has one y.

**Call:** `=STATS.RATIO_OF_MEANS_PAIRED(x, y, confidence)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | x | x | First sample in the data unit U. At least two finite values. Fewer than 2^53 values; XLL: not available. |
| `y` | numeric cell or rectangular range | V | y | y | Second sample in the data unit V. Same length as x. Fewer than 2^53 values; XLL: not available. |
| `confidence` | numeric cell or scalar | none | confidence | confidence | Confidence level, unitless, between 0 and 1. Fewer than 2^53 values; XLL: not available. |

**Result:** One row of eight cells: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `status`. The last cell is the name of the status: `bounded`, `outside`, `at_most`, `at_least` or `unlimited`. A limit that does not exist is the `#N/A` error in its cell; it is never a number. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: The mean of y is zero, a value is not finite, a count is too small or the confidence is outside (0, 1). Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.RATIO_OF_MEANS_PAIRED({10,12,9.5,11,10.5,12.5},{5.2,6.1,4.6,5.8,5.1,6.4},0.95)
```

```text
[[1.97289156627, 5.00000000000, 2.57058183564, 1.90903704324, 2.04767998631, #N/A, #N/A, bounded]]
```

**Method:** Fieller set: the ratios that a t test does not refuse, from the roots of a quadratic in the ratio. Time N, no work memory.

### skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:** `=STATS.SKEWNESS(data, bias)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Finite values in the data unit; at least one value, corrected three. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `bias` | numeric cell or scalar | none | Population adjustment choice | Unitless code: 0 biased, 1 corrected. |

**Result:** Unit-free skewness; positive values indicate a longer upper side. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Zero spread prevents this result. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.SKEWNESS({12,14,15,19},1)
```

```text
0.940660920674
```

**Method:** Use scaled third and second moments, with the selected bias adjustment.

### sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:** `=STATS.SN(data, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | At least two finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least 2 * n cells. |

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The scratch size overflows or scratch is too short. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.SN({12,14,15,19},{0,0,0,0,0,0,0,0})
```

```text
3.57779565937
```

**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### sort_values

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:** `=STATS.SORT_VALUES(data)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Zero or more finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |

**Result:** Sorted values in U; negative zero precedes positive zero. Inputs stay unchanged. All numbers use double precision. Office results spill down a column; XLL results spill across one row.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.SORT_VALUES({12,14,15,19})
```

```text
[[12.0000000000], [14.0000000000], [15.0000000000], [19.0000000000]]
```

**Method:** Check the input, then sort by the total order of floating-point values.

### spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:** `=STATS.SPEARMAN(x, y, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit. At least two finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit. Equal length to x. At least two finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless, at least 3 * n cells. Inputs stay unchanged. |

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.SPEARMAN({12,14,15,19},{10,13,16,18},{0,0,0,0,0,0,0,0,0,0,0,0})
```

```text
1.00000000000
```

**Method:** Compute Pearson correlation of tie-averaged ranks.

### spearman_test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:** `=STATS.SPEARMAN_TEST(x, y, alternative, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | First sample | Sample values in the data unit. At least three finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `y` | numeric cell or rectangular range | U | Second sample | Sample values in the data unit. Equal length to x. At least three finite values. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `alternative` | numeric cell or scalar | none | Direction to test | Alternative, unitless: 0 two-sided, 1 less, 2 greater. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless, at least 3 * n cells. Inputs stay unchanged. |

**Result:** One row: statistic, then p-value. a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.SPEARMAN_TEST({12,14,15,19},{10,13,16,18},0,{0,0,0,0,0,0,0,0,0,0,0,0})
```

```text
[[1.00000000000, 0.00000000000]]
```

**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### theil_sen

**In plain words:** Fit a straight line from the median of the slopes between all pairs. Use this when a few outliers could pull a least-squares line.

**Call:** `=STATS.THEIL_SEN(x, y, level)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | Explanatory values | At least two finite values; not all equal. |
| `y` | numeric cell or rectangular range | U | Response values | Finite values, same length as x. |
| `level` | numeric cell | none | Confidence level | Unitless, strictly between 0 and 1. |

**Result:** One row of slope, intercept, slope_lower and slope_upper; the slope limits are at the stated level. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count, option or limit. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Six measured pairs and a 95 percent level.

```excel
=STATS.THEIL_SEN({1,2,3,4,5,6},{2.5,4.5,6.5,8,10.5,12},0.95)
```

```text
[[2.00000000000, 0.500000000000, 1.75000000000, 2.00000000000]]
```

**Method:** Take the median of the slopes between all pairs of points, then the median of y minus slope times x; the slope limits come from the ordered pairwise slopes at the stated level.

### trimmed_mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:** `=STATS.TRIMMED_MEAN(data, proportion)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `proportion` | numeric cell or scalar | none | Fraction cut at each tail | Unitless finite cut proportion in [0, 0.5). |

**Result:** A mean in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The cut proportion is invalid. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.TRIMMED_MEAN({12,14,15,19},0.25)
```

```text
14.5000000000
```

**Method:** Sort and remove the chosen count at each end before averaging.

### variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:** `=STATS.VARIANCE(data, bias)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Finite values in the data unit; at least one value, corrected two. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `bias` | numeric cell or scalar | none | Population adjustment choice | Unitless code: 0 biased, 1 corrected. |

**Result:** The variance in U squared; constant data give zero. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.VARIANCE({12,14,15,19},1)
```

```text
8.66666666667
```

**Method:** Use corrected two-pass squared distances from the mean.

### weighted_mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:** `=STATS.WEIGHTED_MEAN(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted mean in U. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_MEAN({12,14,15,19},{1,2,1,2})
```

```text
15.5000000000
```

**Method:** Use compensated weighted sums and a second correction pass.

### weighted_median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:** `=STATS.WEIGHTED_MEDIAN(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, matching data length; positive finite sum. |

**Result:** A selected data value in U; zero-weight values are never selected. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_MEDIAN({12,14,15,19},{1,2,1,2})
```

```text
14.0000000000
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### weighted_quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `=STATS.WEIGHTED_QUANTILE(data, weights, p)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, matching data length; positive finite sum. |
| `p` | numeric cell or scalar | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |

**Result:** A selected data value in U; zero-weight values are never selected. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The probability is invalid. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_QUANTILE({12,14,15,19},{1,2,1,2},0.75)
```

```text
19.0000000000
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_quantile_sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `=STATS.WEIGHTED_QUANTILE_SORTED(sorted, weights, p)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | numeric cell or rectangular range | U | Measurements already in ascending order | Nonempty finite values in ascending order, in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, matching sorted length; positive finite sum. |
| `p` | numeric cell or scalar | none | Fraction of the sorted distribution | Unitless finite probability in [0, 1]. |

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The probability is invalid. Values are not sorted. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_QUANTILE_SORTED({12,14,15,19},{1,2,1,2},0.75)
```

```text
19.0000000000
```

**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### weighted_variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:** `=STATS.WEIGHTED_VARIANCE(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted variance in U squared. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_VARIANCE({12,14,15,19},{1,2,1,2})
```

```text
6.91666666667
```

**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### weighted_variance_frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:** `=STATS.WEIGHTED_VARIANCE_FREQUENCY(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Total weight must exceed one. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted variance in U squared. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The total weight is at most one. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_VARIANCE_FREQUENCY({12,14,15,19},{1,2,1,2})
```

```text
8.30000000000
```

**Method:** Divide weighted squared distances by the total weight minus one.

### weighted_variance_reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:** `=STATS.WEIGHTED_VARIANCE_RELIABILITY(data, weights)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. The corrected denominator must be positive and finite. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `weights` | numeric cell or rectangular range | none | Contribution of each matching observation | Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. |

**Result:** The weighted variance in U squared. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. Weights must match the data count, be finite and nonnegative, and have a positive finite sum. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WEIGHTED_VARIANCE_RELIABILITY({12,14,15,19},{1,2,1,2})
```

```text
9.57692307692
```

**Method:** Adjust the weighted variance denominator using the sum of squared weights.

### wilcoxon

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:** `=STATS.WILCOXON(data, zero, alternative, method, continuity, scratch)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite paired differences in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `zero` | numeric cell or scalar | none | Treatment of zero differences | Unitless code: 0 wilcox, 1 pratt, 2 zsplit. |
| `alternative` | numeric cell or scalar | none | Direction to test | Unitless code: 0 two-sided, 1 less, 2 greater. |
| `method` | numeric cell or scalar | none | Rank or test rule | Unitless code: 0 exact (no ranked zeros or tied magnitudes, r < 53), 1 asymptotic. |
| `continuity` | numeric cell or scalar | none | Half-step adjustment for an approximation | Unitless code: 0 false, 1 true; applies to the approximation. |
| `scratch` | numeric cell or rectangular range | none | Workspace capacity | Workspace, unitless; at least n cells, exact also floor(r * (r + 1) / 4) + 1; r excludes zeros only for wilcox. |

**Result:** One row: statistic, then p-value. the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Inputs stay unchanged. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for binary32 or 53 for double. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Paired differences in delivery times are in days.

```excel
=STATS.WILCOXON({12,14,15,19},0,0,0,0,{0,0,0,0,0,0})
```

```text
[[10.0000000000, 0.125000000000]]
```

**Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### winsorized_mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:** `=STATS.WINSORIZED_MEAN(data, proportion)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | Measurements or paired differences | Nonempty finite values in the data unit. Fewer than 2^53 values; XLL: at most 2^22 cells per range. |
| `proportion` | numeric cell or scalar | none | Fraction cut at each tail | Unitless finite cut proportion in [0, 0.5). |

**Result:** A mean in U. All numbers use double precision.

**Errors:** `#NUM!`: The sample contains a nonfinite value or has an invalid count. The calculated result is not finite. The cut proportion is invalid. Correct the stated limit; rescale values if a calculation overflows. `#VALUE!`: supply numeric data cells and a range that can be read. The Office add-in gives a reason in the cell error details; the XLL gives only the cell error.

**Example:** Delivery times are in days.

```excel
=STATS.WINSORIZED_MEAN({12,14,15,19},0.25)
```

```text
14.5000000000
```

**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### kolmogorov_sf

**In plain words:** Find the tail probability of the Kolmogorov limit law.

**Call:** `=STATS.KOLMOGOROV_SF(x)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or scalar | none | x | Scaled distance, unitless. Zero or more and finite. Fewer than 2^53 values; XLL: not available. |

**Result:** A unit-free probability in [0, 1]; accuracy near the type epsilon. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `x` is negative, NaN or infinite. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KOLMOGOROV_SF(1.2)
```

```text
0.112249666671
```

**Method:** Sum an alternating series for x of 1 or more and the equal complementary series below 1.

### kuiper_sf

**In plain words:** Find the tail probability of the Kuiper limit law.

**Call:** `=STATS.KUIPER_SF(x)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or scalar | none | x | Scaled distance, unitless. Zero or more and finite. Fewer than 2^53 values; XLL: not available. |

**Result:** A unit-free probability in [0, 1]; accuracy near the type epsilon. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `x` is negative, NaN or infinite. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KUIPER_SF(1.2)
```

```text
0.534840635294
```

**Method:** Sum two equal series, one for x of 1 or more and one below 1.

### kolmogorov_exact_sf

**In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

**Call:** `=STATS.KOLMOGOROV_EXACT_SF(n, d)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | numeric cell or scalar | none | n | Sample size, unitless. A whole number, 1 or more. Fewer than 2^53 values; XLL: not available. |
| `d` | numeric cell or scalar | none | d | Largest gap, unitless, 0 to 1. Fewer than 2^53 values; XLL: not available. |

**Result:** A unit-free probability in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `n` is 0, `d` is not finite or is negative, or scratch is too short. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KOLMOGOROV_EXACT_SF(5,0.4)
```

```text
0.308800000000
```

**Method:** Raise a matrix of size 2k - 1 to the power n by repeated squaring with power-of-2 rescaling.

### ks_one_sample

**In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

**Call:** `=STATS.KS_ONE_SAMPLE(cdf_values, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf_values` | numeric cell or rectangular range | none | cdf values | Model distribution function values, unitless, 0 to 1. At least one value. Fewer than 2^53 values; XLL: not available. |
| `method` | numeric cell or scalar | none | method | Method, unitless: 0 exact, 1 asymptotic. Fewer than 2^53 values; XLL: not available. |

**Result:** A `TestResult`: unit-free D and a p-value in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A value is outside 0 to 1 or not finite, the slice is empty, or scratch is too short. The exact p-value has a small absolute error. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KS_ONE_SAMPLE({0.1,0.35,0.4,0.8,0.95},1)
```

```text
[[0.200000000000, 0.988261077644]]
```

**Method:** Find D+ and D-, then use the limit law or the exact matrix power.

### ks_two_sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

**Call:** `=STATS.KS_TWO_SAMPLE(x, y, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | x | Sample values in the data unit. Nonempty and finite. Fewer than 2^53 values; XLL: not available. |
| `y` | numeric cell or rectangular range | U | y | Sample values in the data unit. Nonempty and finite. Fewer than 2^53 values; XLL: not available. |
| `method` | numeric cell or scalar | none | method | Method, unitless: 0 exact, 1 asymptotic. Fewer than 2^53 values; XLL: not available. |

**Result:** A `TestResult`: unit-free D and a p-value in [0, 1]. Inputs stay unchanged. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A data rule is broken or scratch is too short. `Exact` rejects pooled ties and C(m + n, m) above 2^(precision bits - 2). Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KS_TWO_SAMPLE({1.25,2.5,4.75,8.125,9},{1,3,6,7,10},0)
```

```text
[[0.200000000000, 1.00000000000]]
```

**Method:** Walk the pooled order and compare counts; the exact method counts the paths that stay inside the band.

### kuiper_one_sample

**In plain words:** Test one sample against a fixed model with the Kuiper test.

**Call:** `=STATS.KUIPER_ONE_SAMPLE(cdf_values)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf_values` | numeric cell or rectangular range | none | cdf values | Model distribution function values, unitless, 0 to 1. At least one value. Fewer than 2^53 values; XLL: not available. |

**Result:** A `TestResult`: unit-free V and a p-value in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: The slice is empty or has a value outside 0 to 1. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KUIPER_ONE_SAMPLE({0.1,0.35,0.4,0.8,0.95})
```

```text
[[0.400000000000, 0.927588422493]]
```

**Method:** Find D+ and D-, add them and use the Kuiper limit law.

### kuiper_two_sample

**In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

**Call:** `=STATS.KUIPER_TWO_SAMPLE(x, y)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | x | Sample values in the data unit. Nonempty and finite. Fewer than 2^53 values; XLL: not available. |
| `y` | numeric cell or rectangular range | U | y | Sample values in the data unit. Nonempty and finite. Fewer than 2^53 values; XLL: not available. |

**Result:** A `TestResult`: unit-free V and a p-value in [0, 1]. Inputs stay unchanged. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A data rule is broken or scratch is too short. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KUIPER_TWO_SAMPLE({1.25,2.5,4.75,8.125,9},{1,3,6,7,10})
```

```text
[[0.400000000000, 0.999571050387]]
```

**Method:** Walk the pooled order in exact whole numbers and use the Kuiper limit law.

### anderson_darling_sf

**In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

**Call:** `=STATS.ANDERSON_DARLING_SF(x, copies)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or scalar | none | x | Statistic value, unitless. Finite. Fewer than 2^53 values; XLL: not available. |
| `copies` | numeric cell or scalar | none | copies | Number of copies of the limit law, unitless. A whole number, 1 to 1000. Fewer than 2^53 values; XLL: not available. |

**Result:** A unit-free probability in [0, 1]; the checks in `tests/ecdf_tests.rs` agree with an independent mpmath integral to 1e-8. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `x` is NaN or infinite, or `copies` is outside 1 to 1000. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.ANDERSON_DARLING_SF(2,1)
```

```text
0.0918367749413
```

**Method:** Integrate Re[exp(-s x) M(s)/s] along s = c + i y with a continuous phase for odd copies.

### anderson_darling_sf_at

**In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

**Call:** `=STATS.ANDERSON_DARLING_SF_AT(x, copies, c)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or scalar | none | x | Statistic value, unitless. Finite. Fewer than 2^53 values; XLL: not available. |
| `copies` | numeric cell or scalar | none | copies | Number of copies of the limit law, unitless. A whole number, 1 to 1000. Fewer than 2^53 values; XLL: not available. |
| `c` | numeric cell or scalar | none | c | Position of the integration contour, unitless, between 0 and 1. Fewer than 2^53 values; XLL: not available. |

**Result:** A unit-free number near a probability (not clamped). All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: An argument is outside its range. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.ANDERSON_DARLING_SF_AT(2,1,0.7)
```

```text
0.0918367749413
```

**Method:** Same as `anderson_darling_sf`.

### anderson_darling_one_sample

**In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

**Call:** `=STATS.ANDERSON_DARLING_ONE_SAMPLE(cdf_values)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf_values` | numeric cell or rectangular range | none | cdf values | Model distribution function values, unitless, strictly between 0 and 1. At least one value. Fewer than 2^53 values; XLL: not available. |

**Result:** A `TestResult`: unit-free A2 and a limit-law p-value in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: The slice is empty or has a value that is not above 0 and below 1. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.ANDERSON_DARLING_ONE_SAMPLE({0.1,0.35,0.4,0.8,0.95})
```

```text
[[0.279809763560, 0.952507436481]]
```

**Method:** Sum logarithms of the sorted values and use the limit law with copies = 1.

### anderson_darling_k_sample

**In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

**Call:** `=STATS.ANDERSON_DARLING_K_SAMPLE(data, sizes)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | numeric cell or rectangular range | U | data | All samples one after the other, in the data unit. Finite. Fewer than 2^53 values; XLL: not available. |
| `sizes` | numeric cell or rectangular range | none | sizes | Size of each sample, unitless whole numbers; at least two samples; the sizes add up to the count of data. Fewer than 2^53 values; XLL: not available. |

**Result:** An `AdKSampleResult` with unit-free `statistic`, `mean`, `variance` and `p_value`. Inputs stay unchanged. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A data rule is broken, `sizes` is wrong or scratch is too short. `NoValue` means all values are equal. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.ANDERSON_DARLING_K_SAMPLE({1.25,2.5,4.75,8.125,9,1,3,6,7,10},{5,5})
```

```text
[[0.357460317460, 1.00000000000, 0.406861210093, 0.978641356634]]
```

**Method:** Compare each sample count with the pooled count at every distinct value.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### kaplan_meier

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Call:** `=STATS.KAPLAN_MEIER(values, detected, censoring)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | numeric cell or rectangular range | U | values | Measured values in the data unit. Finite. Fewer than 2^53 values; XLL: not available. |
| `detected` | numeric cell or rectangular range | none | detected | One flag for each value: 1 if the value was measured, 0 if it is a limit. Fewer than 2^53 values; XLL: not available. |
| `censoring` | numeric cell or scalar | none | censoring | Side of the limits, unitless: 0 right, 1 left. Fewer than 2^53 values; XLL: not available. |

**Result:** A `KaplanMeier`: `steps` (the count of distinct measured values), `below_first` (the estimate of P(X < first value): 0 for `Right`) and its variance. `values` and `detected` stay unchanged. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A common data rule is broken, `detected` has another length than `values`, `order` or an output is too short, or no value is measured. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KAPLAN_MEIER({1.25,2.5,4.75,8.125,9},{1,1,0,1,1},0)
```

```text
[[4.00000000000, 0.00000000000, 0.00000000000], [1.25000000000, 0.200000000000, 0.0320000000000], [2.50000000000, 0.400000000000, 0.0480000000000], [8.12500000000, 0.700000000000, 0.0570000000000], [9.00000000000, 1.00000000000, 0.00000000000]]
```

**Method:** Take the risk set at each measured value, then the product of 1 - d/n and the sum of d/(n (n - d)). `Left` is the reflection of the `Right` case.

### kaplan_meier_at

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Call:** `=STATS.KAPLAN_MEIER_AT(t, steps_values, steps_cdf, below_first)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | numeric cell or scalar | U | t | Point in the data unit. Fewer than 2^53 values; XLL: not available. |
| `steps_values` | numeric cell or rectangular range | U | steps values | Step values from KAPLAN_MEIER, in the data unit, increasing. Fewer than 2^53 values; XLL: not available. |
| `steps_cdf` | numeric cell or rectangular range | none | steps cdf | Step estimates from KAPLAN_MEIER, unitless. One for each step value. Fewer than 2^53 values; XLL: not available. |
| `below_first` | numeric cell or scalar | none | below first | Estimate below the first step, unitless. Fewer than 2^53 values; XLL: not available. |

**Result:** The estimate at `t`, a unit-free number in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `t` is not finite, a slice is empty or not finite, the two slices differ in length, or `below_first` is not finite. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KAPLAN_MEIER_AT(2.5,{1,2,3},{0.2,0.5,0.9},0)
```

```text
0.500000000000
```

**Method:** Find the last step at or below `t` by a binary search.

### kaplan_meier_quantile

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Call:** `=STATS.KAPLAN_MEIER_QUANTILE(p, steps_values, steps_cdf, below_first)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric cell or scalar | none | p | Probability, unitless, 0 to 1. Fewer than 2^53 values; XLL: not available. |
| `steps_values` | numeric cell or rectangular range | U | steps values | Step values from KAPLAN_MEIER, in the data unit, increasing. Fewer than 2^53 values; XLL: not available. |
| `steps_cdf` | numeric cell or rectangular range | none | steps cdf | Step estimates from KAPLAN_MEIER, unitless. One for each step value. Fewer than 2^53 values; XLL: not available. |
| `below_first` | numeric cell or scalar | none | below first | Estimate below the first step, unitless. Fewer than 2^53 values; XLL: not available. |

**Result:** A value of the data in unit U. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `p` is outside (0, 1), an input is not valid, `p` is at or below `below_first`, or no estimate reaches `p`. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KAPLAN_MEIER_QUANTILE(0.4,{1,2,3},{0.2,0.5,0.9},0)
```

```text
2.00000000000
```

**Method:** Take the first step whose estimate is at least `p`.

### kaplan_meier_mean

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Call:** `=STATS.KAPLAN_MEIER_MEAN(values, detected, censoring)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | numeric cell or rectangular range | U | values | Measured values in the data unit. Finite. Fewer than 2^53 values; XLL: not available. |
| `detected` | numeric cell or rectangular range | none | detected | One flag for each value: 1 if the value was measured, 0 if it is a limit. Fewer than 2^53 values; XLL: not available. |
| `censoring` | numeric cell or scalar | none | censoring | Side of the limits, unitless: 0 right, 1 left. Fewer than 2^53 values; XLL: not available. |

**Result:** A `KaplanMeierMean`: `mean` in unit U, `variance` in unit U squared and `restricted`. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A common data rule is broken, `detected` has another length, `order` is too short, no value is measured, or a result is not finite. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KAPLAN_MEIER_MEAN({1.25,2.5,4.75,8.125,9},{1,1,0,1,1},0)
```

```text
[[5.88750000000, 2.21239062500, 0.00000000000]]
```

**Method:** Sum the survival estimate times the width of each step from the first measured value to the largest value, and the squared tail sums times the Greenwood terms for the variance.

### kaplan_meier_interval

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Call:** `=STATS.KAPLAN_MEIER_INTERVAL(cdf, variance, censoring, level)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf` | numeric cell or scalar | none | cdf | Estimate, unitless, 0 to 1. Fewer than 2^53 values; XLL: not available. |
| `variance` | numeric cell or scalar | none | variance | Variance of the estimate, unitless, 0 or more. Fewer than 2^53 values; XLL: not available. |
| `censoring` | numeric cell or scalar | none | censoring | Side of the limits, unitless: 0 right, 1 left. Fewer than 2^53 values; XLL: not available. |
| `level` | numeric cell or scalar | none | level | Confidence level, unitless, between 0 and 1. Fewer than 2^53 values; XLL: not available. |

**Result:** A `CensoredInterval` with `low` and `high`, unit-free numbers with 0 < low < cdf < high < 1 when the variance is positive. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `cdf` is outside [0, 1], `variance` is negative or not finite, `level` is outside (0, 1), or the product estimate is 0 or 1. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.KAPLAN_MEIER_INTERVAL(0.4,0.02,0,0.9)
```

```text
[[0.212699133568, 0.664169877328]]
```

**Method:** Compute u = z sqrt(variance) / (P |ln P|) and the ends P^exp(u) and P^exp(-u).

### logrank_test

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Call:** `=STATS.LOGRANK_TEST(x, x_detected, y, y_detected, censoring, weight, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | x | First sample in the data unit. Finite. Fewer than 2^53 values; XLL: not available. |
| `x_detected` | numeric cell or rectangular range | none | x detected | One flag for each value of x: 1 measured, 0 limit. Fewer than 2^53 values; XLL: not available. |
| `y` | numeric cell or rectangular range | U | y | Second sample in the data unit. Finite. Fewer than 2^53 values; XLL: not available. |
| `y_detected` | numeric cell or rectangular range | none | y detected | One flag for each value of y: 1 measured, 0 limit. Fewer than 2^53 values; XLL: not available. |
| `censoring` | numeric cell or scalar | none | censoring | Side of the limits, unitless: 0 right, 1 left. Fewer than 2^53 values; XLL: not available. |
| `weight` | numeric cell or scalar | none | weight | Weight, unitless: 0 log-rank, 1 Gehan. Fewer than 2^53 values; XLL: not available. |
| `alternative` | numeric cell or scalar | none | alternative | Alternative, unitless: 0 two-sided, 1 less, 2 greater. Fewer than 2^53 values; XLL: not available. |

**Result:** A `LogrankResult`: `score`, `variance`, `statistic` (positive when the first sample has larger values) and `p_value` in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A common data rule is broken, a flag slice has another length, `order` is too short, no value is measured, or the variance is zero. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.LOGRANK_TEST({1.25,2.5,4.75,8.125,9},{1,1,0,1,1},{1,3,6,7,10},{1,0,1,1,1},0,0,0)
```

```text
[[0.377777777778, 1.70913580247, -0.288966915182, 0.772606695855]]
```

**Method:** Sum the weighted differences and the hypergeometric variances over the measured values of the pooled data, then use the normal tail.

### generalized_kendall

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Call:** `=STATS.GENERALIZED_KENDALL(x, x_detected, x_censoring, y, y_detected, y_censoring, alternative)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | numeric cell or rectangular range | U | x | First variable in the data unit. Finite. Fewer than 2^53 values; XLL: not available. |
| `x_detected` | numeric cell or rectangular range | none | x detected | One flag for each value of x: 1 measured, 0 limit. Fewer than 2^53 values; XLL: not available. |
| `x_censoring` | numeric cell or scalar | none | x censoring | Side of the limits of x, unitless: 0 right, 1 left. Fewer than 2^53 values; XLL: not available. |
| `y` | numeric cell or rectangular range | U | y | Second variable in the data unit. Finite. Same length as x. Fewer than 2^53 values; XLL: not available. |
| `y_detected` | numeric cell or rectangular range | none | y detected | One flag for each value of y: 1 measured, 0 limit. Fewer than 2^53 values; XLL: not available. |
| `y_censoring` | numeric cell or scalar | none | y censoring | Side of the limits of y, unitless: 0 right, 1 left. Fewer than 2^53 values; XLL: not available. |
| `alternative` | numeric cell or scalar | none | alternative | Alternative, unitless: 0 two-sided, 1 less, 2 greater. Fewer than 2^53 values; XLL: not available. |

**Result:** A `CensoredKendall`: `tau` in [-1, 1], `score`, `variance`, `statistic` and `p_value` in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: A common data rule is broken, the lengths differ, fewer than three pairs are given, no order is known in one variable, or the variance is zero. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Values are in days.

```excel
=STATS.GENERALIZED_KENDALL({1.25,2.5,4.75,8.125,9},{1,1,0,1,1},0,{1,3,6,7,10},{1,0,1,1,1},0,0)
```

```text
[[0.668153104781, 10.0000000000, 39.2000000000, 1.59719141250, 0.110223046355]]
```

**Method:** Sum the products of the pair orders over all ordered pairs, with the exact variance over all pairings and the normal tail. Time N squared, no work memory.

### chi_square_gof

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:** `=STATS.CHI_SQUARE_GOF(observed, expected, estimated_parameters)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `observed` | numeric cell or rectangular range | none | observed | Counts in the classes, whole numbers. Fewer than 2^53 values; XLL: not available. |
| `expected` | numeric cell or rectangular range | none | expected | Expected counts, in the unit of the counts, above 0. Same number of cells as observed. Fewer than 2^53 values; XLL: not available. |
| `estimated_parameters` | numeric cell or scalar | none | estimated parameters | Parameters fitted from the data, unitless whole number, 0 or more. Fewer than 2^53 values; XLL: not available. |

**Result:** A row of `statistic`, `df`, `p_value` in [0, 1] and `min_expected`, all unitless. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: the ranges differ in length or are too short, an expected count is not above 0, or the degrees of freedom are below 1. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.CHI_SQUARE_GOF({6,4},{5,5},0)
```

```text
[[0.400000000000, 1.00000000000, 0.527089256866, 5.00000000000]]
```

**Method:** Sum (O - E)^2 / E over the classes and take the chi-square upper tail.

### chi_square_gof_uniform

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:** `=STATS.CHI_SQUARE_GOF_UNIFORM(observed)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `observed` | numeric cell or rectangular range | none | observed | Counts in at least two classes, whole numbers. Fewer than 2^53 values; XLL: not available. |

**Result:** A row of `statistic`, `df`, `p_value` in [0, 1] and `min_expected`, all unitless. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: there are fewer than two classes or the total is 0. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.CHI_SQUARE_GOF_UNIFORM({5,5})
```

```text
[[0.00000000000, 1.00000000000, 1.00000000000, 5.00000000000]]
```

**Method:** Use the mean count as every expected count, then run the chi-square test.

### chi_square_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:** `=STATS.CHI_SQUARE_INDEPENDENCE(table, yates)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric cell or rectangular range | none | table | Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0. Fewer than 2^53 values; XLL: not available. |
| `yates` | numeric cell or scalar | none | yates | Continuity correction, unitless: 1 applies it (2 by 2 table only), 0 does not. Fewer than 2^53 values; XLL: not available. |

**Result:** A row of `statistic`, `df`, `p_value` in [0, 1] and `min_expected`, all unitless. An independent table gives 0 and 1. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: the table has a zero row or column sum, a zero total, a count the module cannot hold (above 2^32 - 1 in total) or fewer than 2 rows or columns, or `yates` is set for a table that is not 2 by 2. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.CHI_SQUARE_INDEPENDENCE({10,20;30,40},0)
```

```text
[[0.793650793651, 1.00000000000, 0.372998483613, 12.0000000000]]
```

**Method:** Form each expected count from the integer margins, sum (O - E)^2 / E, and take the upper tail of the chi-square distribution.

### cramers_v

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:** `=STATS.CRAMERS_V(table)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric cell or rectangular range | none | table | Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0. Fewer than 2^53 values; XLL: not available. |

**Result:** A unitless number in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: the table is rejected for the reasons of `CHI_SQUARE_INDEPENDENCE`. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.CRAMERS_V({10,20;30,40})
```

```text
0.0890870806375
```

**Method:** Take the square root of chi-square / (N min(rows - 1, cols - 1)).

### expected_counts

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:** `=STATS.EXPECTED_COUNTS(table)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric cell or rectangular range | none | table | Counts, one range with a row for each group and a column for each class. Whole numbers. Fewer than 2^53 values; XLL: not available. |

**Result:** An array of the same shape as `table`: the expected counts, in the unit of the counts. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: the table is rejected for the reasons of `CHI_SQUARE_INDEPENDENCE`. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.EXPECTED_COUNTS({10,20;30,40})
```

```text
[[12.0000000000, 18.0000000000], [28.0000000000, 42.0000000000]]
```

**Method:** Each value is the row sum times the column sum divided by the total.

### g_test_gof

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `=STATS.G_TEST_GOF(observed, expected, estimated_parameters)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `observed` | numeric cell or rectangular range | none | observed | Counts in the classes, whole numbers. Fewer than 2^53 values; XLL: not available. |
| `expected` | numeric cell or rectangular range | none | expected | Expected counts, in the unit of the counts, above 0. Same number of cells as observed. Fewer than 2^53 values; XLL: not available. |
| `estimated_parameters` | numeric cell or scalar | none | estimated parameters | Parameters fitted from the data, unitless whole number, 0 or more. Fewer than 2^53 values; XLL: not available. |

**Result:** A row of `statistic`, `df`, `p_value` in [0, 1] and `min_expected`, all unitless. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: the ranges differ in length, an expected count is not above 0, or the degrees of freedom are below 1. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.G_TEST_GOF({5,5},{5,5},0)
```

```text
[[0.00000000000, 1.00000000000, 1.00000000000, 5.00000000000]]
```

**Method:** Sum 2 O ln(O / E) over the classes and take the chi-square upper tail.

### g_test_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `=STATS.G_TEST_INDEPENDENCE(table)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | numeric cell or rectangular range | none | table | Counts, one range with a row for each group and a column for each class. Whole numbers, each row and column sum above 0. Fewer than 2^53 values; XLL: not available. |

**Result:** A row of `statistic`, `df`, `p_value` in [0, 1] and `min_expected`, all unitless. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: the table is rejected for the reasons of `CHI_SQUARE_INDEPENDENCE`. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.G_TEST_INDEPENDENCE({10,20;30,40})
```

```text
[[0.804348646096, 1.00000000000, 0.369796367930, 12.0000000000]]
```

**Method:** Sum 2 O ln(O / E) over the cells and take the chi-square upper tail.

### mcnemar

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:** `=STATS.MCNEMAR(b, c, exact)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | numeric cell or scalar | none | b | Count of pairs that changed in one direction, whole number. Fewer than 2^53 values; XLL: not available. |
| `c` | numeric cell or scalar | none | c | Count of pairs that changed in the other direction, whole number. b + c is above 0. Fewer than 2^53 values; XLL: not available. |
| `exact` | numeric cell or scalar | none | exact | Form of the test, unitless: 1 exact binomial p-value, 0 chi-square form. Fewer than 2^53 values; XLL: not available. |

**Result:** A row of the unitless `statistic` and the `p_value` in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: b + c is 0, a count is negative or not a whole number, or b + c is too large. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.MCNEMAR(3,9,1)
```

```text
[[3.00000000000, 0.145996093750]]
```

**Method:** The plain form uses (b - c)^2 / (b + c) with 1 degree of freedom; the exact form sums the binomial law with probability 1/2.

### phi_coefficient

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:** `=STATS.PHI_COEFFICIENT(a, b, c, d)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | numeric cell or scalar | none | a | Count in the first row and first column, whole number. Fewer than 2^53 values; XLL: not available. |
| `b` | numeric cell or scalar | none | b | Count in the first row and second column, whole number. Fewer than 2^53 values; XLL: not available. |
| `c` | numeric cell or scalar | none | c | Count in the second row and first column, whole number. Fewer than 2^53 values; XLL: not available. |
| `d` | numeric cell or scalar | none | d | Count in the second row and second column, whole number. Fewer than 2^53 values; XLL: not available. |

**Result:** A unitless number in [-1, 1], with the sign of a d - b c. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: a row or column sum is 0, or a count is negative or not a whole number. `#VALUE!`: a count is not a whole number the module can read. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.PHI_COEFFICIENT(10,20,30,40)
```

```text
-0.0890870806375
```

**Method:** Compute (a d - b c) / sqrt((a + b)(c + d)(a + c)(b + d)) from exact integers.

### p_adjust

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Call:** `=STATS.P_ADJUST(p, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric cell or rectangular range | none | p | P-values, unitless, each 0 to 1. One range. Fewer than 2^53 values; XLL: not available. |
| `method` | numeric cell or scalar | none | method | Method, unitless: 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 Benjamini-Hochberg, 6 Benjamini-Yekutieli. Fewer than 2^53 values; XLL: not available. |

**Result:** An array of the same shape as `p`: the adjusted p-values in the input order, each in [0, 1]. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `p` is empty or holds a NaN, an infinite value or a value outside [0, 1], or `method` is not a code from 0 to 6. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.P_ADJUST({0.01,0.04;0.03,0.005},2)
```

```text
[[0.0300000000000, 0.0600000000000], [0.0600000000000, 0.0200000000000]]
```

**Method:** Bonferroni and Sidak use the count of tests; the step methods take running maxima or minima over the sorted p-values.

### reject

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Call:** `=STATS.REJECT(p, alpha, method)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric cell or rectangular range | none | p | P-values, unitless, each 0 to 1. One range. Fewer than 2^53 values; XLL: not available. |
| `alpha` | numeric cell or scalar | none | alpha | Level, unitless, above 0 and below 1. Fewer than 2^53 values; XLL: not available. |
| `method` | numeric cell or scalar | none | method | Method, unitless: 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 Benjamini-Hochberg, 6 Benjamini-Yekutieli. Fewer than 2^53 values; XLL: not available. |

**Result:** An array of the same shape as `p`: 1 for a rejected test, 0 otherwise. The sum is the number of rejections. All numbers use double precision. The XLL does not have this function.

**Errors:** `#NUM!`: `p` is empty or has a bad value, `alpha` is not in (0, 1), or `method` is not a code from 0 to 6. Correct the stated limit. `#VALUE!`: supply numeric cells and ranges that can be read.

**Example:** Counts are whole numbers; p-values are unitless.

```excel
=STATS.REJECT({0.01,0.04;0.03,0.005},0.05,5)
```

```text
[[1.00000000000, 1.00000000000], [1.00000000000, 1.00000000000]]
```

**Method:** Apply the step rule of the method at the level alpha.

### compare_paired

**In plain words:** Compare before and after values of the same items in one record.

**Call:** `=STATS.COMPARE_PAIRED({1.3,2.7,4.1,7.9,3.3,5.6},{1.9,2.2,5.3,6.1,3.7,4.4},0.93)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `before` | numeric range | data unit | Finite sample values in the data unit; at least two values. | At least two finite values |
| `after` | numeric range | data unit | Finite sample values in the data unit; at least two values. | At least two finite values |
| `confidence` | number | unitless | Confidence fraction, finite and strictly between zero and one. | 0 < confidence < 1 |

**Result:** One spilled row in this order: `count`, `mean_difference`, `sd_difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `effect_dz`, `dz_low`, `dz_high`. Counts, test statistics, degrees of freedom, probabilities and effect sizes are unitless. Means, differences, standard deviations and difference bounds use the data unit; effect-size bounds are unitless.

Paired differences are after minus before.

**Errors:** `#NUM!` names invalid input or an unavailable result. Samples must be finite, confidence must be strictly between zero and one, and paired ranges must have equal counts.

**Example:**

```excel
=STATS.COMPARE_PAIRED({1.3,2.7,4.1,7.9,3.3,5.6},{1.9,2.2,5.3,6.1,3.7,4.4},0.93)
```
```text
[[6.00000000000, -0.216666666667, 1.14963762407, -0.461643535748, 5.00000000000, 0.663725648827, -1.29491925703, 0.861585923696, -0.188465184273, -0.934714169962, 0.557783801416]]
```

**Method:** The same core method as `compare_paired`; see the function reference.

### compare_two_groups

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.

**Call:** `=STATS.COMPARE_TWO_GROUPS({1.3,2.7,4.1,7.9,3.3,5.6},{1.9,2.2,5.3,6.1,3.7,4.4},0.93)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | numeric range | data unit | Finite sample values in the data unit; at least two values. | At least two finite values |
| `y` | numeric range | data unit | Finite sample values in the data unit; at least two values. | At least two finite values |
| `confidence` | number | unitless | Confidence fraction, finite and strictly between zero and one. | 0 < confidence < 1 |

**Result:** One spilled row in this order: `count_x`, `count_y`, `mean_x`, `mean_y`, `difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `cohen_d`, `hedges_g`, `g_low`, `g_high`. Counts, test statistics, degrees of freedom, probabilities and effect sizes are unitless. Means, differences, standard deviations and difference bounds use the data unit; effect-size bounds are unitless.

Independent differences are x minus y.

**Errors:** `#NUM!` names invalid input or an unavailable result. Samples must be finite, confidence must be strictly between zero and one, and paired ranges must have equal counts.

**Example:**

```excel
=STATS.COMPARE_TWO_GROUPS({1.3,2.7,4.1,7.9,3.3,5.6},{1.9,2.2,5.3,6.1,3.7,4.4},0.93)
```
```text
[[6.00000000000, 6.00000000000, 4.15000000000, 3.93333333333, 0.216666666667, 0.185137104259, 9.07196334371, 0.857194471880, -2.18622890834, 2.61956224168, 0.106888956981, 0.0986667295210, -0.948076690609, 1.14541014965]]
```

**Method:** The same core method as `compare_two_groups`; see the function reference.

### describe_sample

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

**Call:** `=STATS.DESCRIBE_SAMPLE({1.3,2.7,4.1,7.9,3.3,5.6},0.93)`

**Inputs:**

| Name | Type and size | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `data` | numeric range | data unit | Finite sample values in the data unit; at least two values. | At least two finite values |
| `confidence` | number | unitless | Confidence fraction, finite and strictly between zero and one. | 0 < confidence < 1 |

**Result:** One spilled row in this order: `count`, `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr`, `skewness`, `kurtosis`. Counts, degrees of freedom, probabilities and effect sizes are unitless. Locations and their bounds use the data unit; variance uses its square. Undefined skewness or kurtosis gives a `#N/A` cell.

**Errors:** `#NUM!` names invalid input or an unavailable result. Samples must be finite, confidence must be strictly between zero and one, and paired ranges must have equal counts.

**Example:**

```excel
=STATS.DESCRIBE_SAMPLE({1.3,2.7,4.1,7.9,3.3,5.6},0.93)
```
```text
[[6.00000000000, 4.15000000000, 5.42300000000, 2.32873356140, 0.950701495388, 1.96586567603, 6.33413432397, 1.30000000000, 2.85000000000, 3.70000000000, 5.22500000000, 7.90000000000, 2.37500000000, 0.688216901820, 0.250214824212]]
```

**Method:** The same core method as `describe_sample`; see the function reference.


## Errors

| Condition | Cell | Message |
|---|---|---|
| Invalid input or no finite result (`invalid_input`, `no_value`) | `#NUM!` | Code, input name when present, and reason |
| Other `StatsError`, including malformed module calls | `#VALUE!` | Code, input name when present, and reason |

The runtime supplies `CustomFunctions.Error`; its message is available in the
cell's error details (hover or select the cell). For example, an invalid `p`
names `(p)` in the message. Non-`StatsError` exceptions pass through unchanged.
`#N/A` has a runtime code association but no current statistical error maps to it.
Zero spread gives no value for skewness, kurtosis and correlations. Fisher odds
ratios can legitimately return infinity or NaN at boundary tables; these are
successful module results, and are not converted to `StatsError` by this layer.

For the XLL, nonnumeric cells or failed range conversion give `#VALUE!`.
The XLL does not return the detailed reason text. Correct the input limits in the function section.

## Number types

Both add-ins use double precision (binary64), with about 16 decimal digits.
There is no single-precision formula. Counts must be nonnegative whole numbers with total below 2^53.

## Accuracy

The core results were compared with exact rational calculations, 60-digit mpmath
calculations and a second independent method. NumPy and SciPy double-precision
results were also compared where their definitions agree.
The [accuracy report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) covers each function that has reference rows; `tests/validation_report_coverage.rs` lists the functions that it leaves out, each with a reason.
Its largest error is 1.12 times epsilon times the problem scale, for double-precision kurtosis.
Epsilon is the spacing of stored numbers near one; scale uses the size and sensitivity of the inputs.
The largest single-precision error in that report is 0.844 on this scale.
The report is a measured comparison, not a bound for every possible input.
The binding replay compares results with the core at the same precision, bit for bit.

## Running statistics

The running statistics (`RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments`) are not in this add-in. They keep a state between values, and a worksheet cell holds no state: a function of a cell returns a result from its inputs only. Use the functions of this page on a range of cells instead.

## Missing: running percentiles and histograms

A worksheet formula cannot retain or pass the mutable state required by `RunningHistogram`, `QuantileSketch` or `push_slice_skipping`. Use batch histogram functions on ranges. Go and JavaScript provide the stateful interfaces.

## Release notes

### Checkout version 0.1.2

Build this integration from a checkout. It has no package-registry release.
All 93 statistics functions are available. They include weighted percentiles,
corrected weighted variances, correlation tests, odds-ratio bounds, histograms,
kernel density estimates, autocorrelation, Ljung-Box, regression fits, survival
and distribution tests.

See the [full release notes](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

## Technical notes

### Manifest validation

The localhost URLs in the manifest are sideload placeholders. They do not name a
published service. The local `check-manifest` command checks XML and resource
references; it does not replace the online `office-addin-manifest validate`
owner check. Run that validator against the manifest separately before sharing
the add-in. No online validation, HTTPS server or Excel host is needed for the
Node tests.

### How it works

The manifest starts `excel/src/functions.html` as a long-lived shared runtime.
That page loads Office.js and `register.js`. After Office is ready, registration
fetches the WebAssembly bytes, loads the wrapper, calls `setEngine`, installs the
Office error constructor and associates each function id. The manifest uses the
namespace `STATS`.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`; do not edit it
by hand. `functions-json --check` compares the generated text without writing.
The TypeScript functions flatten ranges, validate option codes and workspace
sizes, then call `wasm/js/stats.js`. The Rust `wasm/` module calls the same core
statistics as the other bindings. Scratch memory belongs to the module; Excel
workspace arguments preserve the Rust API's required capacity checks.

### Lint and tests

Install host tools outside the repository (owner setup):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The tool prefix defaults to `~/.local/share/ricemath-js-tools`;
`RICEMATH_JS_TOOLS` overrides it for the ESLint configuration. Add that prefix's
`node_modules/.bin` to `PATH` for the commands below. TypeScript is erasable and
Node 22 runs it with `--experimental-strip-types`.
An ESLint exception uses the smallest scope and a reason, for example
`// eslint-disable-next-line rule-name -- reason`. Do not weaken lint rules.

The current `tools/gate.sh` builds and replays WebAssembly and checks the example
in `docs/wasm.md`; it does not yet invoke the Excel checks. Run the project gate
and the Excel checks separately from the repository root:

```sh
nice -n 10 tools/gate.sh
node excel/tools/addin.mjs functions-json --check
node excel/tools/addin.mjs check-manifest
tsc -p excel/tsconfig.json
prettier --check excel/examples/example.ts excel/tests/docs.test.ts
RICEMATH_STATS_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm" \
RICEMATH_STATS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
node --experimental-strip-types --test excel/tests/*.test.ts
```

The existing ESLint configuration uses a source-only TypeScript project. For the
Node example and documentation test, supply a TypeScript program that resolves
Node types from the host prefix, while keeping the same lint rules:

```sh
node --input-type=module <<'JS'
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
const prefix = process.env.RICEMATH_JS_TOOLS ?? `${process.env.HOME}/.local/share/ricemath-js-tools`;
const require = createRequire(`${prefix}/node_modules/typescript/package.json`);
const ts = require('typescript');
const { ESLint } = require('eslint');
const files = ['excel/examples/example.ts', 'excel/tests/docs.test.ts'].map(p => resolve(p));
const program = ts.createProgram(files, {
  strict: true, noEmit: true, target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.NodeNext, moduleResolution: ts.ModuleResolutionKind.NodeNext,
  allowImportingTsExtensions: true, erasableSyntaxOnly: true, noUncheckedIndexedAccess: true,
  types: ['node'], typeRoots: [`${prefix}/node_modules/@types`],
});
const diagnostics = ts.getPreEmitDiagnostics(program);
for (const d of diagnostics) console.error(ts.flattenDiagnosticMessageText(d.messageText, '\n'));
const eslint = new ESLint({ cwd: resolve('excel'), overrideConfig: [{
  files: ['examples/example.ts', 'tests/docs.test.ts'],
  languageOptions: { parserOptions: { projectService: false, programs: [program] } },
}] });
const results = await eslint.lintFiles(files);
console.log(await (await eslint.loadFormatter('stylish')).format(results));
process.exitCode = diagnostics.length || results.some(r => r.errorCount || r.warningCount) ? 1 : 0;
JS
```

The gate creates the native `fixture_results.tsv` used by the Excel replay.
The tests need Node and the built module, with no Excel installation. They check
error translation, wrapper parity, all native f64 replay rows, metadata,
manifest resources, runtime registration and build layout. `docs.test.ts` runs
the example against `RICEMATH_STATS_WASM`, compares every output line and the
source block below, and checks that the function table names every metadata id.
A changed output line fails with its one-based output line number.

### Example replay

Run from the repository root with the module path as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm
```

The formulas use English Excel array and argument separators. Numeric results
show 12 significant digits. The last row deliberately makes a malformed module
call to demonstrate `#VALUE!` translation; it is a diagnostic, not a worksheet
formula. The invalid quantile is an ordinary worksheet `#NUM!` example.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits)
=STATS.MEAN({1,2,4,8}) | 3.75000000000
=STATS.QUANTILE({1,2,4,8},0.75,6) | 5.00000000000
=STATS.TRIMMED_MEAN({1,2,4,8},0.25) | 3.00000000000
=STATS.MAD_NORMAL({1,2,4,8},{0,0,0,0}) | 2.22390332776
=STATS.PEARSON({1,2,4,8},{1,3,6,7}) | 0.909103505103
=STATS.QUANTILE({1,2,4,8},2,6) | #NUM! (p): must be finite, at least 0 and at most 1
Malformed module call (diagnostic) | #VALUE!: unknown function: unknown
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/stats.js";
import { call, setEngine } from "../src/engine.ts";
import { madNormal, mean, pearson, quantile, trimmedMean } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <module.wasm>");
const loaded = await load(await readFile(modulePath));
setEngine(loaded);
const data = [[1, 2, 4, 8]];
const scratch = [[0, 0, 0, 0]];
const formulas: [string, () => number][] = [
  ["=STATS.MEAN({1,2,4,8})", (): number => mean(data)],
  ["=STATS.QUANTILE({1,2,4,8},0.75,6)", (): number => quantile(data, 0.75, 6)],
  ["=STATS.TRIMMED_MEAN({1,2,4,8},0.25)", (): number => trimmedMean(data, 0.25)],
  ["=STATS.MAD_NORMAL({1,2,4,8},{0,0,0,0})", (): number => madNormal(data, scratch)],
  ["=STATS.PEARSON({1,2,4,8},{1,3,6,7})", (): number => pearson(data, [[1, 3, 6, 7]])],
  ["=STATS.QUANTILE({1,2,4,8},2,6)", (): number => quantile(data, 2, 6)],
  [
    "Malformed module call (diagnostic)",
    (): number =>
      call((): number => {
        loaded.f64.call("unknown", []);
        throw new Error("expected a bad-call error");
      }),
  ],
];
console.log("Formula | Result (12 significant digits)");
for (const [formula, evaluate] of formulas) {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const code: unknown = Reflect.get(error, "code");
    if (code !== "#NUM!" && code !== "#VALUE!") throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
