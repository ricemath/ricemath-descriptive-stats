# Excel XLL

Use the [main Excel guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) for every function, worked formula, units and input limits.
This companion page gives the XLL installation and technical details.

## Which route

Use the [Office.js add-in](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) where supported on Excel web, Mac and
Windows. Use this XLL on Windows desktop when a native add-in without a web
server is preferred. Native calls can be faster on large sheets; no speed
benchmark is claimed here. Both routes register the same `STATS.<ID>` names:
load only one of them in Excel.

## Functions

The additional statistical functions and their output columns are documented in
[the XLL function list](../excel-xll/README.md).

All registered functions use double precision. `U` denotes the data unit;
variance has units U². Probabilities, correlations, ranks, proportions, weights
and option codes are unitless. Ranges are flattened row by row, and paired
ranges must have matching cell counts. Only numeric cells are accepted as data;
blanks, text, booleans and error cells are not silently skipped.

The XLL copies inputs, so sorting never changes worksheet cells. Workspace
contents are ignored; their cell counts provide capacity. Workspace cells
remain unchanged. Each range is limited to 2^22 cells. Array results spill
**across one row**, including sorted values and ranks. Test results are
`[statistic, p_value]`; the odds-ratio interval is `[lower, upper]`.
Leave enough empty cells to receive array results.

Arguments below are in worksheet formula order. `n` and `m` count flattened
cells, not worksheet rows. The C function column identifies the underlying
entry point; pointer lengths, result pointers and error detail are supplied by
the XLL, not by worksheet formulas. See the [C API](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) for C signatures.

| Excel name | Arguments, units and ranges | C function (`double`) |
|---|---|---|
| `STATS.FISHER_CONDITIONAL_ODDS_RATIO` | `table`: 2 by 2 nonnegative integer counts; total below 2^53. | `rm_stats_fisher_conditional_odds_ratio` |
| `STATS.FISHER_EXACT` | `table`: 2 by 2 nonnegative integer counts; total below 2^53.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater. | `rm_stats_fisher_exact` |
| `STATS.FISHER_ODDS_RATIO_INTERVAL` | `table`: 2 by 2 nonnegative integer counts; total below 2^53.; `confidence`: Unitless confidence, finite and strictly between zero and one.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater. | `rm_stats_fisher_odds_ratio_interval` |
| `STATS.HODGES_LEHMANN` | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least n * (n + 1) / 2 cells, n = data.length. | `rm_stats_hodges_lehmann` |
| `STATS.HODGES_LEHMANN_SHIFT` | `x`: Nonempty finite values in the data unit.; `y`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least x.length * y.length cells. | `rm_stats_hodges_lehmann_shift` |
| `STATS.IQR` | `data`: Nonempty finite values in the data unit.; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `rm_stats_iqr` |
| `STATS.KENDALL_TAU_B` | `x`: Sample values in the data unit; at least two finite values.; `y`: Sample values in the data unit; finite, same length as x. | `rm_stats_kendall_tau_b` |
| `STATS.KENDALL_TAU_B_MERGE` | `x`: Sample values in the data unit; at least two finite values.; `y`: Sample values in the data unit; finite, same length as x.; `scratch`: Workspace, unitless; at least 3 * x.length cells. | `rm_stats_kendall_tau_b_merge` |
| `STATS.KURTOSIS` | `data`: Finite values in the data unit; at least one value, corrected four.; `bias`: Unitless code: 0 biased, 1 corrected. | `rm_stats_kurtosis` |
| `STATS.MAD` | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least data.length cells. | `rm_stats_mad` |
| `STATS.MAD_NORMAL` | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least data.length cells. | `rm_stats_mad_normal` |
| `STATS.MANN_WHITNEY` | `x`: Sample values in the data unit; nonempty and finite.; `y`: Sample values in the data unit; nonempty and finite.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater.; `method`: Unitless code: 0 exact (no pooled ties, C(m+n,m) <= 2^51), 1 asymptotic.; `continuity`: Unitless flag: 0 false, 1 true; ignored for exact probabilities.; `scratch`: Workspace, unitless; at least m+n cells, exact also floor(m*n/2)+1. | `rm_stats_mann_whitney` |
| `STATS.MEAN` | `data`: Finite values in the data unit; nonempty. | `rm_stats_mean` |
| `STATS.MEDIAN` | `data`: Nonempty finite values in the data unit. | `rm_stats_median` |
| `STATS.PEARSON` | `x`: Sample values in the data unit. At least two finite values.; `y`: Sample values in the data unit. Equal length to x. At least two finite values. | `rm_stats_pearson` |
| `STATS.PEARSON_TEST` | `x`: Sample values in the data unit. At least three finite values.; `y`: Sample values in the data unit. Equal length to x. At least three finite values.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater. | `rm_stats_pearson_test` |
| `STATS.QN` | `data`: At least two finite values in the data unit.; `scratch`: Workspace, unitless; at least n * (n - 1) / 2 cells, n = data.length. | `rm_stats_qn` |
| `STATS.QUANTILE` | `data`: Nonempty finite values in the data unit.; `p`: Unitless finite probability in [0, 1].; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `rm_stats_quantile` |
| `STATS.QUANTILE_SORTED` | `sorted`: Nonempty finite values in ascending order, in the data unit.; `p`: Unitless finite probability in [0, 1].; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `rm_stats_quantile_sorted` |
| `STATS.RANK` | `data`: Nonempty finite values in the data unit.; `method`: Unitless code: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.; `order`: Workspace, unitless; at least data.length cells.; `out`: Output workspace, unitless; at least data.length cells. | `rm_stats_rank` |
| `STATS.SKEWNESS` | `data`: Finite values in the data unit; at least one value, corrected three.; `bias`: Unitless code: 0 biased, 1 corrected. | `rm_stats_skewness` |
| `STATS.SN` | `data`: At least two finite values in the data unit.; `scratch`: Workspace, unitless; at least 2 * data.length cells. | `rm_stats_sn` |
| `STATS.SORT_VALUES` | `data`: Finite values in the data unit; empty is allowed. | `rm_stats_sort_values` |
| `STATS.SPEARMAN` | `x`: Sample values in the data unit. At least two finite values.; `y`: Sample values in the data unit. Equal length to x. At least two finite values.; `scratch`: Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged. | `rm_stats_spearman` |
| `STATS.SPEARMAN_TEST` | `x`: Sample values in the data unit. At least three finite values.; `y`: Sample values in the data unit. Equal length to x. At least three finite values.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater.; `scratch`: Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged. | `rm_stats_spearman_test` |
| `STATS.TRIMMED_MEAN` | `data`: Nonempty finite values in the data unit.; `proportion`: Unitless finite cut proportion in [0, 0.5). | `rm_stats_trimmed_mean` |
| `STATS.VARIANCE` | `data`: Finite values in the data unit; at least one value, corrected two.; `bias`: Unitless code: 0 biased, 1 corrected. | `rm_stats_variance` |
| `STATS.WEIGHTED_MEAN` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `rm_stats_weighted_mean` |
| `STATS.WEIGHTED_MEDIAN` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, matching data length; positive finite sum. | `rm_stats_weighted_median` |
| `STATS.WEIGHTED_QUANTILE` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, matching data length; positive finite sum.; `p`: Unitless finite probability in [0, 1]. | `rm_stats_weighted_quantile` |
| `STATS.WEIGHTED_QUANTILE_SORTED` | `sorted`: Nonempty finite values in ascending order, in the data unit.; `weights`: Unitless finite nonnegative weights, matching sorted length; positive finite sum.; `p`: Unitless finite probability in [0, 1]. | `rm_stats_weighted_quantile_sorted` |
| `STATS.WEIGHTED_VARIANCE` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `rm_stats_weighted_variance` |
| `STATS.WEIGHTED_VARIANCE_FREQUENCY` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `rm_stats_weighted_variance_frequency` |
| `STATS.WEIGHTED_VARIANCE_RELIABILITY` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `rm_stats_weighted_variance_reliability` |
| `STATS.WILCOXON` | `data`: Nonempty finite paired differences in the data unit.; `zero`: Unitless code: 0 wilcox, 1 pratt, 2 zsplit.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater.; `method`: Unitless code: 0 exact (no ranked zeros or tied magnitudes, r < 53), 1 asymptotic.; `continuity`: Unitless code: 0 false, 1 true; applies to the approximation.; `scratch`: Workspace, unitless; at least n cells, exact also floor(r * (r + 1) / 4) + 1; r excludes zeros only for wilcox. | `rm_stats_wilcoxon` |
| `STATS.WINSORIZED_MEAN` | `data`: Nonempty finite values in the data unit.; `proportion`: Unitless finite cut proportion in [0, 0.5). | `rm_stats_winsorized_mean` |
| `STATS.AUTOCORRELATION_BIASED` | `data`: finite values in the data unit; `max_lag`: whole lag, unitless. One row of max_lag + 1 unitless values. | `rm_stats_autocorrelation_biased` |
| `STATS.AUTOCORRELATION_UNBIASED` | `data`: finite values in the data unit; `max_lag`: whole lag, unitless. One row of max_lag + 1 unitless values. | `rm_stats_autocorrelation_unbiased` |
| `STATS.AUTOCOVARIANCE_BIASED` | `data`: finite values in the data unit; `max_lag`: whole lag, unitless. One row of max_lag + 1 values in squared data units. | `rm_stats_autocovariance_biased` |
| `STATS.AUTOCOVARIANCE_UNBIASED` | `data`: finite values in the data unit; `max_lag`: whole lag, unitless. One row of max_lag + 1 values in squared data units. | `rm_stats_autocovariance_unbiased` |
| `STATS.LJUNG_BOX` | `data`: finite values in the data unit; `max_lag`: whole lag, unitless. One unitless statistic. | `rm_stats_ljung_box` |
| `STATS.BANDWIDTH_SCOTT` | `data`: finite values in the data unit. Bandwidth in data units. | `rm_stats_bandwidth_scott` |
| `STATS.BANDWIDTH_SILVERMAN` | `data`: finite values in the data unit. Bandwidth in data units. | `rm_stats_bandwidth_silverman` |
| `STATS.BIN_WIDTH_STURGES` | `data`: finite values in the data unit. Width in data units. | `rm_stats_bin_width_sturges` |
| `STATS.BIN_WIDTH_SCOTT` | `data`: finite values in the data unit. Width in data units. | `rm_stats_bin_width_scott` |
| `STATS.BIN_WIDTH_FREEDMAN_DIACONIS` | `data`: finite values in the data unit. Width in data units. | `rm_stats_bin_width_freedman_diaconis` |
| `STATS.KDE_GAUSSIAN` | `data`: values in the data unit; `bandwidth`: positive, data unit; `at`: point in the data unit. Density in 1 per data unit. | `rm_stats_kde_gaussian` |
| `STATS.KDE_GAUSSIAN_CDF` | `data`: values in the data unit; `bandwidth`: positive, data unit; `at`: point in the data unit. Unitless. | `rm_stats_kde_gaussian_cdf` |
| `STATS.HISTOGRAM_COUNTS` | `data`: values; `edges`: increasing bin edges. One row of edges - 1 counts. | `rm_stats_histogram_counts` |
| `STATS.HISTOGRAM_DENSITY` | `data`: values; `edges`: increasing bin edges. One row of densities in 1 per data unit. | `rm_stats_histogram_density` |
| `STATS.HISTOGRAM_EQUAL_COUNTS` | `data`: values; `lo`, `hi`: range; `bins`: whole number of bins. One row of counts. | `rm_stats_histogram_equal_counts` |
| `STATS.HISTOGRAM_EQUAL_DENSITY` | `data`: values; `lo`, `hi`: range; `bins`: whole number of bins. One row of densities in 1 per data unit. | `rm_stats_histogram_equal_density` |
| `STATS.HISTOGRAM_WEIGHTED` | `data`: values; `weights`: nonnegative, same length; `edges`: bin edges. One row of weight sums. | `rm_stats_histogram_weighted` |
| `STATS.HISTOGRAM_WEIGHTED_DENSITY` | `data`: values; `weights`: nonnegative, same length; `edges`: bin edges. One row of densities in 1 per data unit. | `rm_stats_histogram_weighted_density` |
| `STATS.LINEAR_FIT` | `x`, `y`: equal length. One row: slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df. | `rm_stats_linear_fit` |
| `STATS.LINEAR_FIT_WEIGHTED` | `x`, `y`, `weights`: equal length. Same ten values as `STATS.LINEAR_FIT`. | `rm_stats_linear_fit_weighted` |
| `STATS.LINEAR_FIT_ORIGIN` | `x`, `y`: equal length. One row: slope, slope_se, r_squared, residual_sd, t_slope, p_slope, df. | `rm_stats_linear_fit_origin` |
| `STATS.LINEAR_BAND` | `x`, `y`: equal length; `at`: x value; `level`: confidence in (0, 1). One row: estimate, conf_lower, conf_upper, pred_lower, pred_upper in the unit of y. | `rm_stats_linear_band` |
| `STATS.THEIL_SEN` | `x`, `y`: equal length; `level`: confidence in (0, 1). One row: slope, intercept, slope_lower, slope_upper. | `rm_stats_theil_sen` |
| `STATS.POLY_FIT` | `x`, `y`: equal length; `degree`: whole number; `center`: x offset. One row: degree + 1 coefficients, degree + 1 standard errors, r_squared, residual_sd, df. | `rm_stats_poly_fit` |
| `STATS.MULTI_FIT` | `design`: one row per y, one column per term; `y`: one value per design row. One row: coefficients, standard errors, r_squared, residual_sd, df. | `rm_stats_multi_fit` |
| `STATS.KOLMOGOROV_SF` | `x`: scaled distance, zero or more. Unitless tail probability. | `rm_stats_kolmogorov_sf` |
| `STATS.KUIPER_SF` | `x`: scaled distance, zero or more. Unitless tail probability. | `rm_stats_kuiper_sf` |
| `STATS.KOLMOGOROV_EXACT_SF` | `n`: whole sample size, 1 or more; `d`: largest gap, zero or more. Unitless tail probability. | `rm_stats_kolmogorov_exact_sf` |
| `STATS.ANDERSON_DARLING_SF` | `x`: scaled distance, zero or more; `copies`: whole number, 1 to 1000. Unitless tail probability. | `rm_stats_anderson_darling_sf` |
| `STATS.ANDERSON_DARLING_SF_AT` | `x`, `copies`: as above; `c`: contour position. Unitless tail probability. | `rm_stats_anderson_darling_sf_at` |
| `STATS.KS_ONE_SAMPLE` | `cdf_values`: model distribution values in [0, 1]; `method`: 0 exact, 1 asymptotic. One row: statistic, p_value, unitless. | `rm_stats_ks_one_sample` |
| `STATS.KS_TWO_SAMPLE` | `x`, `y`: nonempty finite samples in the data unit; `method`: 0 exact, 1 asymptotic. One row: statistic, p_value, unitless. | `rm_stats_ks_two_sample` |
| `STATS.KUIPER_ONE_SAMPLE` | `cdf_values`: model distribution values in [0, 1]. One row: statistic, p_value, unitless. | `rm_stats_kuiper_one_sample` |
| `STATS.KUIPER_TWO_SAMPLE` | `x`, `y`: nonempty finite samples in the data unit. One row: statistic, p_value, unitless. | `rm_stats_kuiper_two_sample` |
| `STATS.ANDERSON_DARLING_ONE_SAMPLE` | `cdf_values`: model distribution values in [0, 1]. One row: statistic, p_value, unitless. | `rm_stats_anderson_darling_one_sample` |
| `STATS.ANDERSON_DARLING_K_SAMPLE` | `data`: all samples one after the other; `sizes`: whole size of each sample, adding up to the count of data. One row: statistic, mean, variance, p_value, unitless. | `rm_stats_anderson_darling_k_sample` |
| `STATS.KAPLAN_MEIER` | `values`: measured values or limits in the data unit; `detected`: one flag per value, 1 measured, 0 limit; `censoring`: 0 right, 1 left. First row: steps, below_first, its variance; then one row per step: value (U), cdf, variance. Three columns. | `rm_stats_kaplan_meier` |
| `STATS.KAPLAN_MEIER_AT` | `t`: point in the data unit; `steps_values`, `steps_cdf`: equal length, from KAPLAN_MEIER; `below_first`: unitless. Unitless estimate. | `rm_stats_kaplan_meier_at` |
| `STATS.KAPLAN_MEIER_QUANTILE` | `p`: probability in [0, 1]; `steps_values`, `steps_cdf`: equal length, from KAPLAN_MEIER; `below_first`: unitless. Quantile in U. | `rm_stats_kaplan_meier_quantile` |
| `STATS.KAPLAN_MEIER_MEAN` | `values`, `detected`, `censoring`: as KAPLAN_MEIER. One row: mean (U), variance (U²), restricted (0 or 1). | `rm_stats_kaplan_meier_mean` |
| `STATS.KAPLAN_MEIER_INTERVAL` | `cdf`: estimate in [0, 1]; `variance`: 0 or more; `censoring`: 0 right, 1 left; `level`: confidence in (0, 1). One row: low, high, unitless. | `rm_stats_kaplan_meier_interval` |
| `STATS.LOGRANK_TEST` | `x`, `x_detected`, `y`, `y_detected`: samples and flags of equal length each; `censoring`: 0 right, 1 left; `weight`: 0 log-rank, 1 Gehan; `alternative`: 0 two-sided, 1 less, 2 greater. One row: score, variance, statistic, p_value. | `rm_stats_logrank_test` |
| `STATS.GENERALIZED_KENDALL` | `x`, `x_detected`, `x_censoring`, `y`, `y_detected`, `y_censoring`: two variables of equal length with flags and sides; `alternative`: 0 two-sided, 1 less, 2 greater. One row: tau, score, variance, statistic, p_value. | `rm_stats_generalized_kendall` |
| `STATS.RATIO_OF_MEANS` | `x`, `y`: samples of two or more finite values; `variances`: 0 pooled, 1 Welch; `confidence`: in (0, 1). One row of eight cells: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is the `#N/A` error in its cell, never a number; the status text (`bounded`, `outside`, `at_most`, `at_least`, `unlimited`) says which limits exist. | `rm_stats_ratio_of_means` |
| `STATS.RATIO_OF_MEANS_FROM_SUMMARY` | `mean1`, `sd1`, `n1`, `mean2`, `sd2`, `n2`: means, standard deviations and counts; `variances`, `confidence`: as above. Same row of eight cells and the same `#N/A` rule. | `rm_stats_ratio_of_means_from_summary` |
| `STATS.RATIO_OF_MEANS_PAIRED` | `x`, `y`: paired samples of equal length; `confidence`: in (0, 1). Same row of eight cells and the same `#N/A` rule. | `rm_stats_ratio_of_means_paired` |
| `STATS.T_TEST_ONE_SAMPLE` | `data,mu0,confidence`: One-sample t test against mu0. | `rm_stats_t_test_one_sample` |
| `STATS.T_TEST_ONE_SAMPLE_FROM_SUMMARY` | `mean,sd,n,mu0,confidence`: One-sample t test from mean, sample standard deviation and count. | `rm_stats_t_test_one_sample_from_summary` |
| `STATS.T_TEST_PAIRED` | `x,y,confidence`: Paired t test of x minus y. | `rm_stats_t_test_paired` |
| `STATS.T_TEST_TWO_SAMPLE` | `x,y,variances,confidence`: Two-sample t test; variances 0 pooled, 1 Welch. | `rm_stats_t_test_two_sample` |
| `STATS.T_TEST_TWO_SAMPLE_FROM_SUMMARY` | `mean1,sd1,n1,mean2,sd2,n2,variances,confidence`: Two-sample t test from summaries; variances 0 pooled, 1 Welch. | `rm_stats_t_test_two_sample_from_summary` |
| `STATS.VERSION` | No arguments; C library version as text. | `rm_stats_version` |

The five t-test functions return one row: statistic, df, p_two_sided, p_less,
p_greater, estimate, standard_error, ci_low, ci_high. The estimate, standard
error and interval endpoints have the data unit; the other fields are unitless.
Confidence is strictly between zero and one. Summary inputs use sample standard
deviations and whole counts below 2^53. `STATS.VERSION()` returns version text.

The 25 functions from `STATS.AUTOCORRELATION_BIASED` to `STATS.MULTI_FIT` return one row of numbers. Histogram counts return one value per bin; the count of values inside the edges is not returned. Lags, bins and degree are whole unitless numbers. Invalid input gives `#NUM!`; a text cell gives `#VALUE!`. Example: `STATS.LJUNG_BOX(data, 6)` gives one unitless number.

The 18 functions from `STATS.KOLMOGOROV_SF` to `STATS.GENERALIZED_KENDALL` are the two-sample tests and the statistics for data with limits. Each returns one number or one row, except `STATS.KAPLAN_MEIER`, which returns a block of three columns. A flag range must have the length of its value range; a flag other than 0 or 1 gives `#NUM!`. Invalid input gives `#NUM!`; a text cell gives `#VALUE!`.

Locations, quantiles and robust scales return U; variances return U².
Skewness, excess kurtosis, correlations, odds ratios and test outputs are
unitless. Sorting returns U values and ranking returns unitless ranks.
Sn and Qn use asymptotic normal consistency constants without small-sample
factors. Quantile jumps and trim counts follow the exact product of the binary
probability and sample count, which can differ from rounded products.

| Option | Integer codes (unitless) |
|---|---|
| `bias` (registered as `code`) | 0 biased, 1 corrected |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` (IQR registers it as `code`) | 0–8 select Hyndman-Fan types 1–9 |
| `alternative` | 0 two-sided, 1 less, 2 greater |
| rank-test `method` | 0 exact, 1 asymptotic; no automatic selection |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

Quantile types in order are inverted_cdf, averaged_inverted_cdf,
closest_observation, interpolated_inverted_cdf, hazen, weibull, linear,
median_unbiased and normal_unbiased. Codes must be finite whole numbers.
Weighted-mean and weighted-variance functions register their second range as
`y`; supply weights there. Sorted quantiles register their first range as
`data`; it must already be ascending. Frequency variance uses denominator
`sum(weights) - 1`; reliability variance uses
`sum(weights) - sum(weights²) / sum(weights)`.

## Errors

| Condition | Excel result |
|---|---|
| Invalid statistical input or no value, including bad options, insufficient workspace and zero spread for correlation | `#NUM!` |
| Failed range conversion, nonnumeric data cells, allocation failure or other boundary error | `#VALUE!` |

The XLL returns the cell error without the C API's detailed reason text.
Exact rank tests can reject ties or counts outside the exact-count range.
Fisher statistics can successfully contain infinity or NaN at boundary tables;
these are not converted into a statistical error by the XLL.

## Install and unblock

The XLL supports **64-bit Excel for Windows desktop only**. It is not signed
and not published. The add-in is never code-signed.

Do these steps by hand on your computer:

1. Copy `ricemath_descriptive_stats.xll` to a trusted local folder on Windows.
2. For a downloaded file, right-click the XLL, select **Properties**, tick
   **Unblock** if shown, then select **Apply** and **OK**, before adding it to
   Excel. The XLL is never signed.
3. In 64-bit Excel, select **File > Options > Add-ins**. Choose **Excel Add-ins**
   in the Manage list, select **Go**, then **Browse** to the XLL. Enable its
   checkbox. Disable the Office.js add-in using the same `STATS` names first.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Follow the
   organization's policy for trusted add-ins; Unblock does not sign the file
   or override policy. Use the Office.js route if the XLL is not permitted.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own minimal declarations of
public Excel C API interoperability facts, not Microsoft SDK code. Its source
comment records that the public reference was recalled, not fetched or copied;
no SDK header or sample was consulted. No Microsoft SDK file is in the tree
or fetched by the build. The declarations are covered by this repository's
MIT OR Apache-2.0 licence; this does not grant a licence to any Microsoft SDK.
No additional source citation or locator is asserted here.

Compile-time size checks pin the Win64 layout: eight-byte pointers,
`XLOPER12.xltype` at offset 24, and a 32-byte record. The harness checks
registration metadata and calls exports through the same declarations. This
layout is supported only on 64-bit Windows.

## Example

The harness calls three exported UDFs from the moments, order and correlation
modules with `data = [1, 2, 3, 4, 5]` and `y = [2, 1, 4, 3, 5]`. Worksheet
formulas are `=STATS.MEAN(A1:A5)`, `=STATS.MEDIAN(A1:A5)` and
`=STATS.PEARSON(A1:A5,B1:B5)` after entering those columns. The fourth call,
`=STATS.VARIANCE(A1:A5,2)`, uses an invalid bias code and returns `#NUM!`.
The console harness prints numeric results with 12 significant digits
(`%.12g`, omitting trailing zeros):

<!-- expected output of the XLL harness example -->
```text
STATS.MEAN = 3
STATS.MEDIAN = 3
STATS.PEARSON = 0.8
STATS.VARIANCE(data,2) = #NUM!
```

## Technical notes

### Build

Run from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require `x86_64-w64-mingw32-gcc` (mingw-w64), the installed Rust
`x86_64-pc-windows-gnu` target, and wine for the harness. Missing XLL tools cause
those steps to print `SKIPPED`; that does not prove XLL behavior. The full gate
also requires the other language toolchains it checks at startup.
The build makes the C static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-descriptive-stats-capi
```

It links `excel-xll/src/xll.c` with that static library and Rust's reported
native system libraries, using mingw-w64 and `-static-libgcc -shared`.
The output is `target/xll/ricemath_descriptive_stats.xll`; the console test host is
`target/xll/harness.exe`. The gate runs offline with two cargo jobs. There is
no signing step or certificate placeholder in the build.

### Lint and tests

The gate cross-compiles C11 at `-O2` with the following diagnostic flags:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs clang-tidy with `excel-xll/.clang-tidy` and the Windows GNU target,
and cppcheck with `--platform=win64`, `--std=c11`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1` and
`--inline-suppr`. Exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` at the smallest relevant location.

The native fixture-results generator supplies independent host core outputs.
The wine harness checks all registrations, error paths, all f64 fixture rows
and bit equality against the Windows C library. The gate compiles and lints
`excel-xll/tests/docs.c` as a separate translation unit, linked into the harness
with declarations in `excel-xll/tests/docs.h`. It requires every registered ID exactly once in the function table
and compares the example block line by line, reporting the first differing
line. The document path is relative to the repository root, where the gate
runs. After the build, rerun the harness from that folder with:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_descriptive_stats.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The wine prefix stays under `target/xll/wine`; the DLL overrides disable Mono
and HTML runtime loading. A successful full gate ends with `GATE GREEN`.

## Additional statistical functions

| Excel name | Arguments | C function |
| --- | --- | --- |
| `STATS.ANOVA_ONE_WAY` | `data,sizes`; One-way ANOVA; concatenated groups and their sizes. | `rm_stats_anova_one_way` |
| `STATS.ANOVA_ONE_WAY_FROM_SUMMARY` | `counts,means,sd`; ANOVA from equal-length counts, means and sample standard deviations. | `rm_stats_anova_one_way_from_summary` |
| `STATS.BARTLETT` | `data,sizes`; Bartlett test of equal variances. | `rm_stats_bartlett` |
| `STATS.BARTLETT_FROM_SUMMARY` | `counts,variances`; Bartlett test from equal-length counts and sample variances. | `rm_stats_bartlett_from_summary` |
| `STATS.BROWN_FORSYTHE` | `data,sizes`; Brown-Forsythe test of equal variances. | `rm_stats_brown_forsythe` |
| `STATS.LEVENE` | `data,sizes,centre,trim`; Levene test; centre 0 mean, 1 median, 2 trimmed; trim proportion. | `rm_stats_levene` |
| `STATS.KRUSKAL_WALLIS` | `data,sizes`; Kruskal-Wallis test of concatenated groups. | `rm_stats_kruskal_wallis` |
| `STATS.F_TEST_VARIANCES` | `x,y`; F test of two sample variances. | `rm_stats_f_test_variances` |
| `STATS.COHEN_D` | `x,y`; Unitless standardized difference of two sample means. | `rm_stats_cohen_d` |
| `STATS.HEDGES_G` | `x,y`; Unitless standardized difference of two sample means. | `rm_stats_hedges_g` |
| `STATS.DESCRIBE_SAMPLE` | `data,confidence`; Sample description; confidence strictly between zero and one. | `rm_stats_describe_sample` |
| `STATS.COMPARE_TWO_GROUPS` | `x,y,confidence`; Sample comparison; confidence strictly between zero and one. | `rm_stats_compare_two_groups` |
| `STATS.COMPARE_PAIRED` | `x,y,confidence`; Sample comparison; confidence strictly between zero and one. | `rm_stats_compare_paired` |
| `STATS.CHI_SQUARE_GOF` | `observed,expected,estimated_parameters`; Goodness of fit; nonnegative integer observed counts, expected counts and fitted parameter count. | `rm_stats_chi_square_gof` |
| `STATS.G_TEST_GOF` | `observed,expected,estimated_parameters`; Goodness of fit; nonnegative integer observed counts, expected counts and fitted parameter count. | `rm_stats_g_test_gof` |
| `STATS.CHI_SQUARE_GOF_UNIFORM` | `observed`; Chi-square fit to equal expected counts. | `rm_stats_chi_square_gof_uniform` |
| `STATS.CHI_SQUARE_INDEPENDENCE` | `table,yates`; Chi-square independence; rectangular count range; yates 0 or 1. | `rm_stats_chi_square_independence` |
| `STATS.G_TEST_INDEPENDENCE` | `table`; G test of independence of a rectangular count range. | `rm_stats_g_test_independence` |
| `STATS.CRAMERS_V` | `table`; Unitless association of a rectangular count range. | `rm_stats_cramers_v` |
| `STATS.EXPECTED_COUNTS` | `table`; Expected counts, flattened row by row. | `rm_stats_expected_counts` |
| `STATS.PHI_COEFFICIENT` | `table`; Phi coefficient; four counts in row order. | `rm_stats_phi_coefficient` |
| `STATS.MCNEMAR` | `discordant,exact`; McNemar test; two discordant counts; exact 0 or 1. | `rm_stats_mcnemar` |
| `STATS.P_ADJUST` | `p,method`; Adjusted p-values; method 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 BH, 6 BY. | `rm_stats_p_adjust` |
| `STATS.REJECT` | `p,alpha,method`; Rejection flags 0 or 1 in input order followed by the rejection count; alpha in [0,1], adjustment method 0 to 6. | `rm_stats_reject` |
