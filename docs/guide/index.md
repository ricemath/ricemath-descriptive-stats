# How-to guides for ricemath-descriptive-stats

Find the guide page for the statistic you want to compute: median, percentile, mean, variance, robust location, robust scale, rank tests, Fisher's exact test or correlation. Each page has a runnable example, input ranges, errors and accuracy. See the [README](../../README.md) for the function index.

## Pages

Order and ranks:

- [Sort samples, find medians and rank ties](sort-median-and-rank-ties.md): sort, median and ranks with five tie rules.
- [Compute percentiles and interquartile ranges with Hyndman-Fan quantiles](hyndman-fan-quantiles.md): quantile types 1 to 9 and the IQR.

Moments and location:

- [Compute means, variances, skewness and excess kurtosis](mean-variance-and-moments.md): biased and corrected moments, weighted mean and variance.
- [Estimate robust location with trimmed means, winsorized means and Hodges-Lehmann](robust-location-estimators.md): centre of a sample with outliers.

Robust scale:

- [Estimate robust scale with MAD and Rousseeuw-Croux Sn and Qn](median-absolute-deviation-sn-qn.md): spread of a sample with outliers.

Tests:

- [Compare samples with Mann-Whitney U and Wilcoxon signed-rank tests](mann-whitney-and-wilcoxon-tests.md): rank tests for independent and paired samples.
- [Test contingency tables with Fisher's exact test](fisher-exact-test.md): odds ratio and p-value of a 2x2 table.
- [Give honest limits for the ratio of two means](ratio-of-means.md): treated against control, with limits that can be two half-lines or have no end.

Numbers with an uncertainty:

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): this library has no call that takes an uncertainty.

Correlation:

- [Compute Pearson, Spearman and Kendall tau-b correlations](pearson-spearman-kendall-correlations.md): linear and rank correlation of paired samples.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Sort values; order statistics | `sort_values` | [sort and rank](sort-median-and-rank-ties.md) |
| Median; middle value; 50th percentile | `median` | [sort and rank](sort-median-and-rank-ties.md) |
| Ranks; ties; average rank; dense rank | `rank` | [sort and rank](sort-median-and-rank-ties.md) |
| Percentile; quartile; quantile | `quantile`, `quantile_sorted` | [quantiles](hyndman-fan-quantiles.md) |
| Interquartile range; IQR | `iqr` | [quantiles](hyndman-fan-quantiles.md) |
| Average; arithmetic mean | `mean` | [moments](mean-variance-and-moments.md) |
| Variance; sample variance | `variance` | [moments](mean-variance-and-moments.md) |
| Skewness; excess kurtosis | `skewness`, `kurtosis` | [moments](mean-variance-and-moments.md) |
| Weighted average; weighted variance | `weighted_mean`, `weighted_variance` | [moments](mean-variance-and-moments.md) |
| Trimmed mean; truncated mean; winsorized mean | `trimmed_mean`, `winsorized_mean` | [robust location](robust-location-estimators.md) |
| Hodges-Lehmann; pseudomedian; Walsh averages | `hodges_lehmann` | [robust location](robust-location-estimators.md) |
| Median absolute deviation; MAD | `mad`, `mad_normal` | [robust scale](median-absolute-deviation-sn-qn.md) |
| Rousseeuw-Croux Sn or Qn; robust standard deviation | `sn`, `qn` | [robust scale](median-absolute-deviation-sn-qn.md) |
| Mann-Whitney U; Wilcoxon rank-sum; two independent samples | `mann_whitney` | [rank tests](mann-whitney-and-wilcoxon-tests.md) |
| Wilcoxon signed-rank; paired samples; matched pairs | `wilcoxon` | [rank tests](mann-whitney-and-wilcoxon-tests.md) |
| Fisher exact; 2x2 table; odds ratio | `fisher_exact` | [Fisher](fisher-exact-test.md) |
| Ratio of means; fold change; treated over control; Fieller | `ratio_of_means`, `ratio_of_means_from_summary`, `ratio_of_means_paired` | [ratio of means](ratio-of-means.md) |
| Pearson r; linear correlation | `pearson` | [correlations](pearson-spearman-kendall-correlations.md) |
| Spearman rho; rank correlation | `spearman` | [correlations](pearson-spearman-kendall-correlations.md) |
| Kendall tau-b; concordance | `kendall_tau_b` | [correlations](pearson-spearman-kendall-correlations.md) |

## Pages still to write

None. Every task group of the README has a page.
