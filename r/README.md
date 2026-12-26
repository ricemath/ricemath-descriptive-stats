# ricemath for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

ricemath describes measurements, compares groups and measures how values vary together.
It gives averages, spread, quantiles, ranks, correlations, robust estimates and tests.
The R package is named `ricemath`. It calls the ricemath C library.

## Install

You need R, a C compiler, GNU make and Rust with Cargo.
Get the source, build the C library, then install the package:

```sh
git clone https://github.com/ricemath/ricemath-descriptive-stats
cd ricemath-descriptive-stats
cargo build --release -p ricemath-descriptive-stats-capi
RICEMATH_STATS_ROOT="$PWD" R CMD INSTALL r
```

## Example

```r
library(ricemath)

minutes <- c(31, 28, 35, 29, 90, 33, 30)
rm_mean(minutes)
rm_median(minutes)
rm_quantile(minutes, 0.9)
rm_mad(minutes)
```

Output:

```text
[1] 39.42857
[1] 31
[1] 57
[1] 2
```

One slow delivery moves the mean a lot. The median does not move much.

## Read an error

A function stops with an R error when it cannot give a result. Your R process goes on.

```r
tryCatch(rm_quantile(c(1, 2, 3), 2),
         ricemath_error = function(e) cat(conditionMessage(e), sep = "\n"))
```

Output:

```text
rm_quantile: invalid_input (p): must be finite, at least 0 and at most 1
```

The message names the function, the kind of error, the input and the reason.
The error object also holds `kind`, `field` and `reason`.
The kind `invalid_input` means that an input breaks a rule.
The kind `no_value` means that the inputs are correct but no result exists.
Missing values (`NA`) and infinite values are not accepted. Remove them first.

## Functions

Every function below also takes `single = FALSE`. Set it to `TRUE` to compute in single precision.

### sort_values

```r
rm_sort_values(x, single = FALSE)
```

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** The values in ascending order, in the same unit.

### median

```r
rm_median(x, single = FALSE)
```

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### rank

```r
rm_rank(x, ties = "average", single = FALSE)
```

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Inputs:**

- `x`: numeric vector in any one unit.
- `ties`: `"average"`, `"min"`, `"max"`, `"dense"` or `"ordinal"`.

**Result:** A vector of ranks, counted from 1, without a unit.

### quantile

```r
rm_quantile(x, p, type = 7, single = FALSE)
```

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Inputs:**

- `x`: numeric vector in any one unit.
- `p`: a fraction from 0 to 1.
- `type`: a quantile rule from 1 to 9.

**Result:** A number in the unit of the data.

### quantile_sorted

```r
rm_quantile_sorted(sorted, p, type = 7, single = FALSE)
```

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Inputs:**

- `sorted`: numeric vector in ascending order.
- `p`: a fraction from 0 to 1.
- `type`: a quantile rule from 1 to 9.

**Result:** A number in the unit of the data.

### iqr

```r
rm_iqr(x, type = 7, single = FALSE)
```

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Inputs:**

- `x`: numeric vector in any one unit.
- `type`: a quantile rule from 1 to 9.

**Result:** A number in the unit of the data.

### weighted_quantile

```r
rm_weighted_quantile(x, weights, p, single = FALSE)
```

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `x`: numeric vector in any one unit. `weights`: one non-negative weight for each value.
- `p`: a fraction from 0 to 1.

**Result:** A number in the unit of the data.

### weighted_quantile_sorted

```r
rm_weighted_quantile_sorted(sorted, weights, p, single = FALSE)
```

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `sorted`: values in ascending order. `weights`: one weight for each.
- `p`: a fraction from 0 to 1.

**Result:** A number in the unit of the data.

### weighted_median

```r
rm_weighted_median(x, weights, single = FALSE)
```

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Inputs:**

- `x`: numeric vector in any one unit. `weights`: one non-negative weight for each value.

**Result:** A number in the unit of the data.

### mean

```r
rm_mean(x, single = FALSE)
```

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### variance

```r
rm_variance(x, unbiased = TRUE, single = FALSE)
```

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Inputs:**

- `x`: numeric vector in any one unit.
- `unbiased`: `TRUE` for the sample correction, `FALSE` for none.

**Result:** A number in the squared unit of the data.

### skewness

```r
rm_skewness(x, unbiased = TRUE, single = FALSE)
```

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Inputs:**

- `x`: numeric vector in any one unit.
- `unbiased`: `TRUE` for the sample correction, `FALSE` for none.

**Result:** A number without a unit.

### kurtosis

```r
rm_kurtosis(x, unbiased = TRUE, single = FALSE)
```

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Inputs:**

- `x`: numeric vector in any one unit.
- `unbiased`: `TRUE` for the sample correction, `FALSE` for none.

**Result:** Excess kurtosis, without a unit.

### weighted_mean

```r
rm_weighted_mean(x, weights, single = FALSE)
```

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Inputs:**

- `x`: numeric vector in any one unit. `weights`: one non-negative weight for each value.

**Result:** A number in the unit of the data.

### weighted_variance

```r
rm_weighted_variance(x, weights, single = FALSE)
```

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Inputs:**

- `x`: numeric vector in any one unit. `weights`: one non-negative weight for each value.

**Result:** A number in the squared unit of the data.

### weighted_variance_frequency

```r
rm_weighted_variance_frequency(x, weights, single = FALSE)
```

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Inputs:**

- `x`: numeric vector in any one unit. `weights`: one non-negative weight for each value.

**Result:** A number in the squared unit of the data.

### weighted_variance_reliability

```r
rm_weighted_variance_reliability(x, weights, single = FALSE)
```

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Inputs:**

- `x`: numeric vector in any one unit. `weights`: one non-negative weight for each value.

**Result:** A number in the squared unit of the data.

### trimmed_mean

```r
rm_trimmed_mean(x, proportion, single = FALSE)
```

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Inputs:**

- `x`: numeric vector in any one unit.
- `proportion`: the fraction cut from each end.

**Result:** A number in the unit of the data.

### winsorized_mean

```r
rm_winsorized_mean(x, proportion, single = FALSE)
```

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Inputs:**

- `x`: numeric vector in any one unit.
- `proportion`: the fraction replaced at each end.

**Result:** A number in the unit of the data.

### hodges_lehmann

```r
rm_hodges_lehmann(x, single = FALSE)
```

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### hodges_lehmann_shift

```r
rm_hodges_lehmann_shift(x, y, single = FALSE)
```

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Inputs:**

- `x`, `y`: two independent samples in the same unit.

**Result:** A number in the unit of the data.

### mad

```r
rm_mad(x, single = FALSE)
```

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### mad_normal

```r
rm_mad_normal(x, single = FALSE)
```

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### sn

```r
rm_sn(x, single = FALSE)
```

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### qn

```r
rm_qn(x, single = FALSE)
```

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Inputs:**

- `x`: numeric vector in any one unit.

**Result:** A number in the unit of the data.

### mann_whitney

```r
rm_mann_whitney(x, y, alternative = "two.sided", method = "exact", correct = FALSE, single = FALSE)
```

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Inputs:**

- `x`, `y`: two independent samples in the same unit.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.
- `method`: `"exact"` or `"asymptotic"`. `correct`: `TRUE` for the continuity correction.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

### wilcoxon

```r
rm_wilcoxon(x, zero = "wilcox", alternative = "two.sided", method = "exact", correct = FALSE, single = FALSE)
```

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Inputs:**

- `x`: paired differences.
- `zero`: `"wilcox"`, `"pratt"` or `"zsplit"`.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.
- `method`: `"exact"` or `"asymptotic"`. `correct`: `TRUE` for the continuity correction.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

### fisher_exact

```r
rm_fisher_exact(table, alternative = "two.sided", single = FALSE)
```

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Inputs:**

- `table`: a 2 by 2 matrix of whole counts.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

### fisher_conditional_odds_ratio

```r
rm_fisher_conditional_odds_ratio(table, single = FALSE)
```

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Inputs:**

- `table`: a 2 by 2 matrix of whole counts.

**Result:** A number without a unit.

### fisher_odds_ratio_interval

```r
rm_fisher_odds_ratio_interval(table, confidence = 0.95, alternative = "two.sided", single = FALSE)
```

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Inputs:**

- `table`: a 2 by 2 matrix of whole counts.
- `confidence`: a fraction between 0 and 1.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.

**Result:** A list: `lower` and `upper` odds ratios, without a unit.

### pearson

```r
rm_pearson(x, y, single = FALSE)
```

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.

**Result:** A number from -1 to 1, without a unit.

### spearman

```r
rm_spearman(x, y, single = FALSE)
```

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.

**Result:** A number from -1 to 1, without a unit.

### kendall_tau_b

```r
rm_kendall_tau_b(x, y, single = FALSE)
```

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.

**Result:** A number from -1 to 1, without a unit.

### kendall_tau_b_merge

```r
rm_kendall_tau_b_merge(x, y, single = FALSE)
```

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.

**Result:** A number from -1 to 1, without a unit.

### pearson_test

```r
rm_pearson_test(x, y, alternative = "two.sided", single = FALSE)
```

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

### spearman_test

```r
rm_spearman_test(x, y, alternative = "two.sided", single = FALSE)
```

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

### ratio_of_means

```r
rm_ratio_of_means(x, y, variances = "pooled", confidence = 0.95, single = FALSE)
```

**In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

**Inputs:**

- `x`, `y`: numeric vectors of at least 2 finite values each.
- `variances`: `"pooled"` or `"welch"`.
- `confidence`: above 0 and below 1.

**Result:** A list: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `kind` (`"bounded"`, `"outside"`, `"at_most"`, `"at_least"` or `"unlimited"`). A limit that does not exist is `NA`, never a number. `bounded` gives `lower` and `upper`; `outside` gives the half-lines `up_to` and `from`.

### ratio_of_means_from_summary

```r
rm_ratio_of_means_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances = "pooled", confidence = 0.95, single = FALSE)
```

**In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Inputs:**

- `mean1`, `sd1`, `n1`, `mean2`, `sd2`, `n2`: mean, standard deviation and count of each group.
- `variances`: `"pooled"` or `"welch"`.
- `confidence`: above 0 and below 1.

**Result:** A list: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `kind` (`"bounded"`, `"outside"`, `"at_most"`, `"at_least"` or `"unlimited"`). A limit that does not exist is `NA`, never a number. `bounded` gives `lower` and `upper`; `outside` gives the half-lines `up_to` and `from`.

### ratio_of_means_paired

```r
rm_ratio_of_means_paired(x, y, confidence = 0.95, single = FALSE)
```

**In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

**Inputs:**

- `x`, `y`: numeric vectors of the same length, at least 2 pairs.
- `confidence`: above 0 and below 1.

**Result:** A list: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `kind` (`"bounded"`, `"outside"`, `"at_most"`, `"at_least"` or `"unlimited"`). A limit that does not exist is `NA`, never a number. `bounded` gives `lower` and `upper`; `outside` gives the half-lines `up_to` and `from`.

## Running histogram and quantile sketch

- `rm_running_histogram(edges, single = FALSE)` makes a histogram with fixed bin edges (strictly increasing).
- `rm_quantile_sketch(relative_error, min_abs, length = 2048, single = FALSE)` makes a sketch of percentiles with a stated relative error.
- Both objects have `push_array(x)` (one call for a whole vector), `push_array_skipping(x)` (adds the finite values and returns how many were skipped) and `merge(other)`. The histogram has `quantile_bins(q)` (the two edges of the bin that holds the quantile) and `counts()`. The sketch has `quantile(q)` (a list with `value` and `bound_holds`).
- The state lives in C memory behind the object, because it points to its count buffers. A bad input raises the same error classes as the other functions.

## Library information

- `rm_version()` gives the version of the C library.
- `rm_error_kind(code)` gives the error kind number of a C library code.
- `rm_error_kind_name(code)` gives the name of that kind.

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall, p_adjust, reject, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary, chi_square_independence, expected_counts, chi_square_gof, chi_square_gof_uniform, g_test_gof, g_test_independence, cramers_v, phi_coefficient, mcnemar, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, anova_one_way, anova_one_way_from_summary, kruskal_wallis

## Missing: running percentiles and histograms

This language does not have `RunningHistogram`, `QuantileSketch` or `push_slice_skipping` yet. Go and JavaScript have them.

## Release notes

### 0.1.1

- First R package: all the calculations of the C library, in double and single precision.

## Source

The source is in [the r folder](https://github.com/ricemath/ricemath-descriptive-stats/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
