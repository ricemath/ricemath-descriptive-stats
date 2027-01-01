# ricemath for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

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

### linear_fit

```r
rm_linear_fit(x, y, single = FALSE)
```

**In plain words:** Draw the best straight line through paired points, with how sure the line is. Use this for a trend of `y` against `x`.

**Inputs:** `x`, `y`: values in X and Y; equal length, finite, at least 3 points. The result is in Y per X for the slope, and in Y for the intercept. `single = TRUE` uses the single-precision functions.

**Result:** A `LineFit` with the slope, intercept, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df` (`n - 2`).

**It fails when:** A common data rule is broken. The lengths differ. All `x` are equal. `y` is constant, so `r_squared` has no value. A result is not finite. R stops with an error that names the kind.

### linear_fit_weighted

```r
rm_linear_fit_weighted(x, y, weights, single = FALSE)
```

**In plain words:** Fit the best straight line when some points count more than others. Use this when each point has its own reliability.

**Inputs:** `x`, `y`: values in X and Y; equal length, finite, at least 3 points. `weights`: unit-free, one per point; finite and not negative, with a positive sum and at least 3 positive values. `single = TRUE` uses the single-precision functions.

**Result:** A `LineFit`, as for [`linear_fit`](#linear_fit), with `df` equal to the number of positive weights minus 2.

**It fails when:** A common data rule or a weight rule is broken. Fewer than 3 weights are positive. All `x` are equal. `y` is constant. R stops with an error that names the kind.

### linear_fit_origin

```r
rm_linear_fit_origin(x, y, single = FALSE)
```

**In plain words:** Fit a straight line that must pass through the point (0, 0). Use this when zero input must give zero output.

**Inputs:** `x`, `y`: values in X and Y; equal length, finite, at least 2 points. `single = TRUE` uses the single-precision functions.

**Result:** An `OriginFit` with `slope`, `slope_se`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df`.

**It fails when:** A common data rule is broken. All `x` are zero. All `y` are zero. A result is not finite. R stops with an error that names the kind.

### linear_band

```r
rm_linear_band(x, y, at, level = 0.95, single = FALSE)
```

**In plain words:** Give the range around the line at one `x`. Use this to show where the line, or a new observation, is likely to fall.

**Inputs:** `x`, `y`: values in X and Y; equal length, finite, at least 3 points. `at`: the `x` where the band is wanted; finite. `level`: a probability above 0 and below 1, for example 0.95. `single = TRUE` uses the single-precision functions.

**Result:** A `Band` with `estimate`, `conf_lower`, `conf_upper`, `pred_lower` and `pred_upper`, in Y.

**It fails when:** A data rule of the line is broken. `at` is not finite. `level` is outside (0, 1). R stops with an error that names the kind.

### poly_fit

```r
rm_poly_fit(x, y, degree, center = 0, single = FALSE)
```

**In plain words:** Fit a curve of chosen degree through paired points. Use this for a curved trend.

**Inputs:** `x`, `y`: finite, equal length, more than `degree + 1` points. `degree`: the highest power. `center`: finite shift of `x`. `work`, `coef`, `se`: caller slices; `work` has at least `fit_work_len(n, degree + 1)` values and `coef` and `se` have at least `degree + 1`. `single = TRUE` uses the single-precision functions.

**Result:** A `FitSummary` with `r_squared`, `residual_sd` and `df`; `coef` and `se` hold the coefficients and their standard errors.

**It fails when:** A common data rule is broken. Too few points. `center` is not finite. A slice is too short. The design is rank deficient. `y` is constant. R stops with an error that names the kind.

### multi_fit

```r
rm_multi_fit(design, y, single = FALSE)
```

**In plain words:** Fit several predictors at once. Use this when `y` depends on more than one measurement.

**Inputs:** `design`: row-major matrix with `y.len()` rows and `columns` columns; finite. `columns`: at least 1. `y`: finite, more than `columns` values. `work`, `coef`, `se`: caller slices; `work` has at least `fit_work_len(n, columns)` values. `single = TRUE` uses the single-precision functions.

**Result:** A `FitSummary`; `coef` and `se` hold the coefficients and standard errors.

**It fails when:** The design size is not `n * columns`. A data rule is broken. A slice is too short. The design is rank deficient. `y` is constant. R stops with an error that names the kind.

### theil_sen

```r
rm_theil_sen(x, y, level = 0.95, single = FALSE)
```

**In plain words:** Fit a line that outliers hardly move, with a range for the slope. Use this when some points may be wrong.

**Inputs:** `x`, `y`: finite, equal length, at least 2 points. `level`: above 0 and below 1. R makes the work space itself. `single = TRUE` uses the single-precision functions.

**Result:** A list with `slope`, `intercept`, `slope_lower` and `slope_upper`.

**It fails when:** A common data rule is broken. All `x` are equal. `level` is outside (0, 1). `work` is too short. A slope is not finite. R stops with an error that names the kind.

### histogram_counts

```r
rm_histogram_counts(data, edges, single = FALSE)
```

**In plain words:** Count how many values fall in each interval you choose. Use this to see how data spread over your own bins.

**Inputs:** `data`: values in X; finite, not empty. `edges`: bin limits in X; finite, strictly increasing, at least 2. `counts`: work slice of `edges.len() - 1` whole numbers; the function overwrites it. `single = TRUE` uses the single-precision functions.

**Result:** The number of values inside the edges. `counts` holds one whole number per bin.

**It fails when:** `data` is empty or not finite. `edges` has fewer than 2 values or does not increase. `counts` is too short. R stops with an error that names the kind.

### histogram_density

```r
rm_histogram_density(data, edges, single = FALSE)
```

**In plain words:** Turn bin counts into a density that adds up to 1. Use this to compare data with a density curve.

**Inputs:** `data`: values in X; finite, not empty. `edges`: bin limits in X; finite, strictly increasing. `counts`: work slice of `edges.len() - 1` whole numbers. `density`: output slice of `edges.len() - 1` values, in 1 per X. `single = TRUE` uses the single-precision functions.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_counts` is broken, `density` is too short, or no value lies inside the edges. R stops with an error that names the kind.

### histogram_equal_counts

```r
rm_histogram_equal_counts(data, lo, hi, bins, single = FALSE)
```

**In plain words:** Count values in bins of equal width between two limits. Use this for a quick histogram of a known range.

**Inputs:** `data`: values in X; finite, not empty. `lo`, `hi`: limits in X; finite, `hi` above `lo`. `bins`: number of bins, at least 1. `counts`: work slice of at least `bins` whole numbers. `single = TRUE` uses the single-precision functions.

**Result:** The number of values inside `[lo, hi]`. `counts` holds one whole number per bin.

**It fails when:** `data` is empty or not finite. `lo` is not finite. `hi` is not above `lo`. `bins` is 0. `counts` is too short. R stops with an error that names the kind.

### histogram_equal_density

```r
rm_histogram_equal_density(data, lo, hi, bins, single = FALSE)
```

**In plain words:** Turn counts in equal bins into a density that adds up to 1. Use this to plot a density from a known range.

**Inputs:** `data`: values in X; finite, not empty. `lo`, `hi`: limits in X; finite, `hi` above `lo`. `bins`: number of bins, at least 1. `counts`: work slice of `bins` whole numbers. `density`: output slice of `bins` values. `single = TRUE` uses the single-precision functions.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_equal_counts` is broken, `density` is too short, or no value lies in `[lo, hi]`. R stops with an error that names the kind.

### histogram_weighted

```r
rm_histogram_weighted(data, weights, edges, single = FALSE)
```

**In plain words:** Add up the weights of the values in each interval. Use this when every value stands for several observations.

**Inputs:** `data`: values in X; finite, not empty. `weights`: finite, not negative, same length as `data`. `edges`: bin limits in X; finite, strictly increasing. `sums`: output slice of `edges.len() - 1` values, in the unit of the weights. `single = TRUE` uses the single-precision functions.

**Result:** The total weight inside the edges. `sums` holds one total per bin.

**It fails when:** `data`, `weights` or `edges` break an input rule, the lengths differ, or `sums` is too short. R stops with an error that names the kind.

### histogram_weighted_density

```r
rm_histogram_weighted_density(data, weights, edges, single = FALSE)
```

**In plain words:** Turn weighted bin totals into a density that adds up to 1. Use this for weighted data and a density plot.

**Inputs:** `data`: values in X; finite, not empty. `weights`: finite, not negative, same length as `data`. `edges`: bin limits in X; finite, strictly increasing. `density`: output slice of `edges.len() - 1` values. `single = TRUE` uses the single-precision functions.

**Result:** `density` holds one value per bin.

**It fails when:** An input rule of `histogram_weighted` is broken, or the weight inside the edges is 0. R stops with an error that names the kind.

### bin_width_sturges

```r
rm_bin_width_sturges(data, single = FALSE)
```

**In plain words:** Suggest a bin width from the number of values. Use this for a first look at roughly normal data.

**Inputs:** `data`: values in X; finite, not empty. The result is in X. `single = TRUE` uses the single-precision functions.

**Result:** A bin width in X.

**It fails when:** `data` is empty or not finite. All values are equal. R stops with an error that names the kind.

### bin_width_scott

```r
rm_bin_width_scott(data, single = FALSE)
```

**In plain words:** Suggest a bin width from the spread of the data. Use this for smooth, roughly normal data.

**Inputs:** `data`: values in X; finite, at least 2. The result is in X. `single = TRUE` uses the single-precision functions.

**Result:** A bin width in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal. R stops with an error that names the kind.

### bin_width_freedman_diaconis

```r
rm_bin_width_freedman_diaconis(data, single = FALSE)
```

**In plain words:** Suggest a bin width from the interquartile range. Use this when outliers may be present.

**Inputs:** `data`: values in X; finite, at least 2; sorted in place. The result is in X. `single = TRUE` uses the single-precision functions.

**Result:** A bin width in X.

**It fails when:** `data` has fewer than 2 values or is not finite. The interquartile range is 0. R stops with an error that names the kind.

### bandwidth_scott

```r
rm_bandwidth_scott(data, single = FALSE)
```

**In plain words:** Choose how much to smooth a density estimate, by the rule of Scott. Use this as the default smoothing.

**Inputs:** `data`: values in X; finite, at least 2. The result is in X. `single = TRUE` uses the single-precision functions.

**Result:** A bandwidth in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal. R stops with an error that names the kind.

### bandwidth_silverman

```r
rm_bandwidth_silverman(data, single = FALSE)
```

**In plain words:** Choose how much to smooth a density estimate, by the normal-reference rule. Use this for smooth, roughly normal data.

**Inputs:** `data`: values in X; finite, at least 2. The result is in X. `single = TRUE` uses the single-precision functions.

**Result:** A bandwidth in X.

**It fails when:** `data` has fewer than 2 values or is not finite. All values are equal. R stops with an error that names the kind.

### kde_gaussian

```r
rm_kde_gaussian(data, bandwidth, at, single = FALSE)
```

**In plain words:** Estimate the density of the data at a point with a smooth bump on every value. Use this for a smooth density curve.

**Inputs:** `data`: values in X; finite, not empty. `bandwidth`: in X; finite, above 0. `at`: the point in X; finite. `single = TRUE` uses the single-precision functions.

**Result:** The density at `at`, in 1 per X.

**It fails when:** `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite. R stops with an error that names the kind.

### kde_gaussian_cdf

```r
rm_kde_gaussian_cdf(data, bandwidth, at, single = FALSE)
```

**In plain words:** Estimate the share of the data below a point, smoothed. Use this for a smooth cumulative curve.

**Inputs:** `data`: values in X; finite, not empty. `bandwidth`: in X; finite, above 0. `at`: the point in X; finite. `single = TRUE` uses the single-precision functions.

**Result:** A value in [0, 1].

**It fails when:** `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite. R stops with an error that names the kind.

### autocovariance_biased

```r
rm_autocovariance_biased(data, max_lag, single = FALSE)
```

**In plain words:** How a series moves with its own past, dividing by `n`. Use this for the usual autocovariance function.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (values in X squared). `single = TRUE` uses the single-precision functions.

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. R stops with an error that names the kind.

### autocovariance_unbiased

```r
rm_autocovariance_unbiased(data, max_lag, single = FALSE)
```

**In plain words:** How a series moves with its own past, dividing by `n - k`. Use this for short lags when bias matters more than a positive semidefinite result.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (values in X squared). `single = TRUE` uses the single-precision functions.

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. R stops with an error that names the kind.

### autocorrelation_biased

```r
rm_autocorrelation_biased(data, max_lag, single = FALSE)
```

**In plain words:** How strongly a series follows its own past, from -1 to 1. Use this for the usual autocorrelation function.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (unit-free values). `single = TRUE` uses the single-precision functions.

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. R stops with an error that names the kind.

### autocorrelation_unbiased

```r
rm_autocorrelation_unbiased(data, max_lag, single = FALSE)
```

**In plain words:** How strongly a series follows its own past, with divisor `n - k`. Use this when the lag is a large share of the length.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (unit-free values). `single = TRUE` uses the single-precision functions.

**Result:** `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short. R stops with an error that names the kind.

### ljung_box

```r
rm_ljung_box(data, max_lag, single = FALSE)
```

**In plain words:** Test whether a series has autocorrelation at any of the first lags. Use this to check that residuals look like noise.

**Inputs:** `data`: the series in X; finite, not constant. `max_lag`: the number of lags; at least 1 and below the length of `data`. `single = TRUE` uses the single-precision functions.

**Result:** The statistic `Q`; it has no unit.

**It fails when:** `data` is empty, not finite or constant. `max_lag` is 0 or not below the length. R stops with an error that names the kind.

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

### kolmogorov_sf

```r
rm_kolmogorov_sf(x, single = FALSE)
```

**In plain words:** Find the tail probability of the Kolmogorov limit law.

**Inputs:**

- `x`: a number, 0 or more, without a unit.

**Result:** A number from 0 to 1, without a unit.

**Errors:** An error stops the call when `x` is negative or not finite.

**Example:**

```r
rm_kolmogorov_sf(1.2)
```

### kuiper_sf

```r
rm_kuiper_sf(x, single = FALSE)
```

**In plain words:** Find the tail probability of the Kuiper limit law.

**Inputs:**

- `x`: a number, 0 or more, without a unit.

**Result:** A number from 0 to 1, without a unit.

**Errors:** An error stops the call when `x` is negative or not finite.

**Example:**

```r
rm_kuiper_sf(1.2)
```

### kolmogorov_exact_sf

```r
rm_kolmogorov_exact_sf(n, d, single = FALSE)
```

**In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

**Inputs:**

- `n`: the sample size, a whole number of 1 or more.
- `d`: the largest gap, a number from 0 up, without a unit.

**Result:** A number from 0 to 1, without a unit.

**Errors:** An error stops the call when `n` is 0 or `d` is negative or not finite.

**Example:**

```r
rm_kolmogorov_exact_sf(5, 0.4)
```

### ks_one_sample_work_len

```r
rm_ks_one_sample_work_len(n)
```

**In plain words:** Find the scratch length that the exact one-sample Kolmogorov-Smirnov test needs for every statistic.

**Inputs:**

- `n`: the sample size, a whole number from 0.

**Result:** A whole number of cells, without a unit.

**Errors:** An error stops the call when `n` is not a whole number from 0.

**Example:**

```r
rm_ks_one_sample_work_len(5)
```

### ks_one_sample

```r
rm_ks_one_sample(cdf_values, method = "exact", single = FALSE)
```

**In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

**Inputs:**

- `cdf_values`: model distribution function values from 0 to 1, without a unit. At least one value.
- `method`: `"exact"` or `"asymptotic"`.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

**Errors:** An error stops the call when a value is outside 0 to 1 or the vector is empty.

**Example:**

```r
rm_ks_one_sample(c(0.1, 0.35, 0.4, 0.8, 0.95))
```

### ks_two_sample

```r
rm_ks_two_sample(x, y, method = "exact", single = FALSE)
```

**In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

**Inputs:**

- `x`, `y`: two independent numeric vectors in the same unit. Each has at least one finite value.
- `method`: `"exact"` or `"asymptotic"`.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

**Errors:** An error stops the call when a vector is empty or has a value that is not finite.

**Example:**

```r
rm_ks_two_sample(c(1.25, 2.5, 4.75, 8.125, 9), c(1, 3, 6, 7, 10))
```

### kuiper_one_sample

```r
rm_kuiper_one_sample(cdf_values, single = FALSE)
```

**In plain words:** Test one sample against a fixed model with the Kuiper test.

**Inputs:**

- `cdf_values`: model distribution function values from 0 to 1, without a unit. At least one value.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

**Errors:** An error stops the call when a value is outside 0 to 1 or the vector is empty.

**Example:**

```r
rm_kuiper_one_sample(c(0.1, 0.35, 0.4, 0.8, 0.95))
```

### kuiper_two_sample

```r
rm_kuiper_two_sample(x, y, single = FALSE)
```

**In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

**Inputs:**

- `x`, `y`: two independent numeric vectors in the same unit. Each has at least one finite value.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

**Errors:** An error stops the call when a vector is empty or has a value that is not finite.

**Example:**

```r
rm_kuiper_two_sample(c(1.25, 2.5, 4.75, 8.125, 9), c(1, 3, 6, 7, 10))
```

### anderson_darling_sf

```r
rm_anderson_darling_sf(x, copies = 1, single = FALSE)
```

**In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

**Inputs:**

- `x`: a number, 0 or more, without a unit.
- `copies`: a whole number from 1 to 1000.

**Result:** A number from 0 to 1, without a unit.

**Errors:** An error stops the call when `x` is negative or `copies` is outside 1 to 1000.

**Example:**

```r
rm_anderson_darling_sf(1.5)
```

### anderson_darling_sf_at

```r
rm_anderson_darling_sf_at(x, copies, c, single = FALSE)
```

**In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

**Inputs:**

- `x`: a number, 0 or more, without a unit.
- `copies`: a whole number from 1 to 1000.
- `c`: the position of the integration contour, a number, without a unit.

**Result:** A number from 0 to 1, without a unit.

**Errors:** An error stops the call when `x` is negative, `copies` is outside 1 to 1000 or `c` is not valid.

**Example:**

```r
rm_anderson_darling_sf_at(1.5, 3, 0.5)
```

### anderson_darling_one_sample

```r
rm_anderson_darling_one_sample(cdf_values, single = FALSE)
```

**In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

**Inputs:**

- `cdf_values`: model distribution function values from 0 to 1, without a unit. At least one value.

**Result:** A list: `statistic` and `p_value` (from 0 to 1), both without a unit.

**Errors:** An error stops the call when a value is outside 0 to 1 or the vector is empty.

**Example:**

```r
rm_anderson_darling_one_sample(c(0.1, 0.35, 0.4, 0.8, 0.95))
```

### anderson_darling_k_sample

```r
rm_anderson_darling_k_sample(data, sizes, single = FALSE)
```

**In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

**Inputs:**

- `data`: all samples one after the other, in one unit.
- `sizes`: the size of each sample, whole numbers. At least two samples; the sizes add up to `length(data)`.

**Result:** A list: `statistic`, `mean`, `variance` and `p_value`, all without a unit.

**Errors:** An error stops the call when the sizes do not add up to the count of data or a value is not finite.

**Example:**

```r
rm_anderson_darling_k_sample(c(1.25, 2.5, 4.75, 8.125, 9, 1, 3, 6, 7, 10), c(5, 5))
```

### kaplan_meier

```r
rm_kaplan_meier(values, detected, censoring = "right", single = FALSE)
```

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Inputs:**

- `values`: numeric vector in one unit. A limit is also a value.
- `detected`: one flag for each value: `TRUE` (or 1) if it was measured, `FALSE` (or 0) if it is a limit.
- `censoring`: `"right"` for lower limits or `"left"` for upper limits.

**Result:** A list: `values`, `cdf` and `variance` (one entry for each distinct measured value), and `below_first` and `below_first_variance` (the estimate below the first value and its variance). `cdf` and the variances have no unit.

**Errors:** An error stops the call when `detected` has another length than `values` or no value is measured.

**Example:**

```r
rm_kaplan_meier(c(1.25, 2.5, 4.75, 8.125, 9), c(TRUE, TRUE, FALSE, TRUE, TRUE))
```

### kaplan_meier_at

```r
rm_kaplan_meier_at(t, steps_values, steps_cdf, below_first = 0, single = FALSE)
```

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Inputs:**

- `t`: a point, in the unit of the data.
- `steps_values`, `steps_cdf`: the `values` and `cdf` of `rm_kaplan_meier`, of the same length.
- `below_first`: the estimate below the first step, from 0 to 1.

**Result:** A number from 0 to 1, without a unit.

**Errors:** An error stops the call when the two vectors differ in length or the values are not increasing.

**Example:**

```r
est <- rm_kaplan_meier(c(1.25, 2.5, 4.75, 8.125, 9), c(TRUE, TRUE, FALSE, TRUE, TRUE))
rm_kaplan_meier_at(3, est$values, est$cdf, est$below_first)
```

### kaplan_meier_quantile

```r
rm_kaplan_meier_quantile(p, steps_values, steps_cdf, below_first = 0, single = FALSE)
```

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Inputs:**

- `p`: a probability from 0 to 1.
- `steps_values`, `steps_cdf`: the `values` and `cdf` of `rm_kaplan_meier`, of the same length.
- `below_first`: the estimate below the first step, from 0 to 1.

**Result:** A number in the unit of the data.

**Errors:** An error stops the call when `p` is outside 0 to 1, the vectors differ in length, or the quantile lies among the limits.

**Example:**

```r
est <- rm_kaplan_meier(c(1.25, 2.5, 4.75, 8.125, 9), c(TRUE, TRUE, FALSE, TRUE, TRUE))
rm_kaplan_meier_quantile(0.4, est$values, est$cdf, est$below_first)
```

### kaplan_meier_mean

```r
rm_kaplan_meier_mean(values, detected, censoring = "right", single = FALSE)
```

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Inputs:**

- `values`: numeric vector in one unit.
- `detected`: one flag for each value: `TRUE` (or 1) if it was measured, `FALSE` (or 0) if it is a limit.
- `censoring`: `"right"` for lower limits or `"left"` for upper limits.

**Result:** A list: `mean` (in the unit of the data), `variance` (in the unit squared) and `restricted` (`TRUE` when the largest value is a limit).

**Errors:** An error stops the call when `detected` has another length than `values`, no value is measured, or a result is not finite.

**Example:**

```r
rm_kaplan_meier_mean(c(1.25, 2.5, 4.75, 8.125, 9), c(TRUE, TRUE, FALSE, TRUE, TRUE))
```

### kaplan_meier_interval

```r
rm_kaplan_meier_interval(cdf, variance, censoring = "right", level = 0.95, single = FALSE)
```

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Inputs:**

- `cdf`: an estimate from 0 to 1.
- `variance`: its variance, 0 or more.
- `censoring`: `"right"` for lower limits or `"left"` for upper limits.
- `level`: the confidence level, between 0 and 1.

**Result:** A list: `lower` and `upper`, both without a unit.

**Errors:** An error stops the call when `cdf` is outside 0 to 1, `variance` is negative or `level` is not between 0 and 1.

**Example:**

```r
rm_kaplan_meier_interval(0.4, 0.02, "right", 0.9)
```

### logrank_test

```r
rm_logrank_test(x, x_detected, y, y_detected, censoring = "right", weight = "logrank", alternative = "two.sided", single = FALSE)
```

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Inputs:**

- `x`, `y`: the two samples, in the same unit.
- `x_detected`, `y_detected`: one flag for each value: `TRUE` (or 1) if it was measured, `FALSE` (or 0) if it is a limit.
- `censoring`: `"right"` for lower limits or `"left"` for upper limits.
- `weight`: `"logrank"` or `"gehan"`.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.

**Result:** A list: `score`, `variance`, `statistic` and `p_value` (from 0 to 1), all without a unit. The statistic is positive when the first sample has larger values.

**Errors:** An error stops the call when a flag vector has another length than its sample, or no value is measured.

**Example:**

```r
rm_logrank_test(c(1.25, 2.5, 4.75, 8.125, 9), c(TRUE, TRUE, FALSE, TRUE, TRUE),
                c(1, 3, 6, 7, 10), c(TRUE, FALSE, TRUE, TRUE, TRUE))
```

### generalized_kendall

```r
rm_generalized_kendall(x, x_detected, x_censoring, y, y_detected, y_censoring, alternative = "two.sided", single = FALSE)
```

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Inputs:**

- `x`, `y`: two numeric vectors of the same length, each in its own unit.
- `x_detected`, `y_detected`: one flag for each value: `TRUE` (or 1) if it was measured, `FALSE` (or 0) if it is a limit.
- `x_censoring`, `y_censoring`: `"right"` for lower limits or `"left"` for upper limits, for each variable.
- `alternative`: `"two.sided"`, `"less"` or `"greater"`.

**Result:** A list: `tau` (from -1 to 1), `score`, `variance`, `statistic` and `p_value` (from 0 to 1), all without a unit.

**Errors:** An error stops the call when a flag vector has another length than its values, or a variance is 0.

**Example:**

```r
rm_generalized_kendall(c(1.25, 2.5, 4.75, 8.125, 9), c(TRUE, TRUE, FALSE, TRUE, TRUE), "right",
                       c(1, 3, 6, 7, 10), c(TRUE, FALSE, TRUE, TRUE, TRUE), "right")
```

### t_test_one_sample

```r
rm_t_test_one_sample(x, mu = 0, conf.level = 0.95, alternative = "two.sided", single = FALSE)
```

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Inputs:** `x`; `mu0`; `confidence`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`, `conf.int`, `estimate` and `stderr`. `p.value` follows `alternative`.

**It fails when:** `x` has fewer than 2 values or a value that is not finite (name `x`). `mu0` is not finite (name `mu0`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All values of `x` are equal, so the statistic is not defined (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `t_test_one_sample`; see the function reference.

### t_test_two_sample

```r
rm_t_test_two_sample(x, y, var.equal = FALSE, conf.level = 0.95, alternative = "two.sided", single = FALSE)
```

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Inputs:** `x`; `y`; `variances`; `confidence`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`, `conf.int`, `estimate` and `stderr`. `p.value` follows `alternative`.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both groups have zero variance, so the statistic is not defined (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `t_test_two_sample`; see the function reference.

### t_test_paired

```r
rm_t_test_paired(x, y, conf.level = 0.95, alternative = "two.sided", single = FALSE)
```

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Inputs:** `x`; `y`; `confidence`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`, `conf.int`, `estimate` and `stderr`. `p.value` follows `alternative`.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All differences are equal (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `t_test_paired`; see the function reference.

### t_test_one_sample_from_summary

```r
rm_t_test_one_sample_from_summary(mean, sd, n, mu = 0, conf.level = 0.95, alternative = "two.sided", single = FALSE)
```

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Inputs:** `mean`; `sd`; `n`; `mu0`; `confidence`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`, `conf.int`, `estimate` and `stderr`. `p.value` follows `alternative`.

**It fails when:** `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`). `n` is below 2 (name `n`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). `sd` is 0 (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `t_test_one_sample_from_summary`; see the function reference.

### t_test_two_sample_from_summary

```r
rm_t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, var.equal = FALSE, conf.level = 0.95, alternative = "two.sided", single = FALSE)
```

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Inputs:** `mean1`; `sd1`; `n1`; `mean2`; `sd2`; `n2`; `variances`; `confidence`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`, `conf.int`, `estimate` and `stderr`. `p.value` follows `alternative`.

**It fails when:** A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both standard deviations are 0 (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `t_test_two_sample_from_summary`; see the function reference.

### cohen_d

```r
rm_cohen_d(x, y, single = FALSE)
```

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Inputs:** `x`; `y`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A number, unitless.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `cohen_d`; see the function reference.

### hedges_g

```r
rm_hedges_g(x, y, single = FALSE)
```

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Inputs:** `x`; `y`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A number, unitless.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `hedges_g`; see the function reference.

### anova_one_way

```r
rm_anova_one_way(groups, single = FALSE)
```

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `anova_one_way`; see the function reference.

### anova_one_way_from_summary

```r
rm_anova_one_way_from_summary(n, mean, sd, single = FALSE)
```

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Inputs:** `n`; `mean`; `sd`; `group_count`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `anova_one_way_from_summary`; see the function reference.

### kruskal_wallis

```r
rm_kruskal_wallis(groups, single = FALSE)
```

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Inputs:** `values`; `sizes`; `group_count`; `scratch`; `order`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`. `tie.correction` holds the tie correction.

**It fails when:** A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `kruskal_wallis`; see the function reference.

### f_test_variances

```r
rm_f_test_variances(x, y, alternative = "two.sided", single = FALSE)
```

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Inputs:** `x`; `y`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `f_test_variances`; see the function reference.

### levene

```r
rm_levene(groups, center = "median", trim = 0.1, single = FALSE)
```

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Inputs:** `values`; `sizes`; `group_count`; `centre`; `trim`; `work`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `levene`; see the function reference.

### brown_forsythe

```r
rm_brown_forsythe(groups, single = FALSE)
```

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Inputs:** `values`; `sizes`; `group_count`; `work`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** the inputs of `levene` are invalid. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `brown_forsythe`; see the function reference.

### bartlett

```r
rm_bartlett(groups, single = FALSE)
```

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `bartlett`; see the function reference.

### bartlett_from_summary

```r
rm_bartlett_from_summary(n, variance, single = FALSE)
```

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Inputs:** `n`; `variance`; `group_count`. Units are those of your data. Groups are a list of numeric vectors.

**Result:** A list of class "htest" with `statistic`, `parameter`, `p.value`.

**It fails when:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

**Method:** The same method as the Rust function `bartlett_from_summary`; see the function reference.

### chi_square_gof

```r
rm_chi_square_gof(observed, expected, estimated_parameters = 0, single = FALSE)
```

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Inputs:** `observed`: whole counts; `expected`: expected counts of the same length; `estimated_parameters`: parameters that you estimated from the data.

**Result:** A list with `statistic`, `df`, `p_value` and `min_expected`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### chi_square_gof_uniform

```r
rm_chi_square_gof_uniform(observed, single = FALSE)
```

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Inputs:** `observed`: whole counts.

**Result:** A list with `statistic`, `df`, `p_value` and `min_expected`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### chi_square_independence

```r
rm_chi_square_independence(table, yates = TRUE, single = FALSE)
```

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Inputs:** `table`: a matrix of whole counts; `yates`: `TRUE` to apply the Yates correction.

**Result:** A list with `statistic`, `df`, `p_value` and `min_expected`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### g_test_gof

```r
rm_g_test_gof(observed, expected, estimated_parameters = 0, single = FALSE)
```

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Inputs:** `observed`: whole counts; `expected`: expected counts of the same length; `estimated_parameters`: parameters that you estimated from the data.

**Result:** A list with `statistic`, `df`, `p_value` and `min_expected`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### g_test_independence

```r
rm_g_test_independence(table, single = FALSE)
```

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Inputs:** `table`: a matrix of whole counts.

**Result:** A list with `statistic`, `df`, `p_value` and `min_expected`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### expected_counts

```r
rm_expected_counts(table, single = FALSE)
```

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Inputs:** `table`: a matrix of whole counts.

**Result:** A matrix of the same size with the expected counts.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### cramers_v

```r
rm_cramers_v(table, single = FALSE)
```

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Inputs:** `table`: a matrix of whole counts.

**Result:** A number from 0 to 1, without a unit.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### phi_coefficient

```r
rm_phi_coefficient(a, b, c, d, single = FALSE)
```

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Inputs:** `a`, `b`, `c`, `d`: the four counts of a 2 by 2 table.

**Result:** A number without a unit.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### mcnemar

```r
rm_mcnemar(b, c, exact = TRUE, single = FALSE)
```

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Inputs:** `b`, `c`: the discordant counts; `exact`: `TRUE` for the exact test.

**Result:** A list with `statistic` and `p_value`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### p_adjust

```r
rm_p_adjust(p, method = "holm", single = FALSE)
```

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Inputs:** `p`: p-values; `method`: `"bonferroni"`, `"sidak"`, `"holm"`, `"holm-sidak"`, `"hochberg"`, `"bh"` or `"by"`.

**Result:** A vector of adjusted p-values in the order of `p`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### reject

```r
rm_reject(p, alpha = 0.05, method = "holm", single = FALSE)
```

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Inputs:** `p`: p-values; `alpha`: the level; `method`: as in `rm_p_adjust`.

**Result:** A logical vector, `TRUE` where the hypothesis is rejected.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### describe_sample

```r
rm_describe_sample(x, confidence = 0.95, single = FALSE)
```

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

**Inputs:** `x`: numeric vector in any one unit; `confidence`: a fraction.

**Result:** A list with `count`, `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr`, `skewness`, `has_skewness`, `kurtosis` and `has_kurtosis`. A shape field is `NaN` when its flag is `FALSE`.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### compare_two_groups

```r
rm_compare_two_groups(x, y, confidence = 0.95, single = FALSE)
```

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.

**Inputs:** `x`, `y`: numeric vectors in one unit; `confidence`: a fraction.

**Result:** A list with the counts, means, difference, Welch `t`, `df`, `p_two_sided`, the interval, `cohen_d`, `hedges_g` and its interval.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

### compare_paired

```r
rm_compare_paired(before, after, confidence = 0.95, single = FALSE)
```

**In plain words:** Compare before and after values of the same items in one record.

**Inputs:** `before`, `after`: numeric vectors of the same length; `confidence`: a fraction.

**Result:** A list with `count`, the mean and sd of the differences, `t`, `df`, `p_two_sided`, the interval, `effect_dz` and its interval.

**It fails when:** an input breaks a rule of the function. The function stops with an error of class `ricemath_invalid_input` or `ricemath_no_value`.

## Running histogram and quantile sketch

- `rm_running_histogram(edges, single = FALSE)` makes a histogram with fixed bin edges (strictly increasing).
- `rm_quantile_sketch(relative_error, min_abs, length = 2048, single = FALSE)` makes a sketch of percentiles with a stated relative error.
- Both objects have `push_array(x)` (one call for a whole vector), `push_array_skipping(x)` (adds the finite values and returns how many were skipped) and `merge(other)`. The histogram has `quantile_bins(q)` (the two edges of the bin that holds the quantile) and `counts()`. The sketch has `quantile(q)` (a list with `value` and `bound_holds`).
- The state lives in C memory behind the object, because it points to its count buffers. A bad input raises the same error classes as the other functions.

## Library information

- `rm_version()` gives the version of the C library.
- `rm_error_kind(code)` gives the error kind number of a C library code.
- `rm_error_kind_name(code)` gives the name of that kind.

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp

## Running statistics

The constructors return mutable objects. Every constructor takes `single = FALSE`;
set it to `TRUE` for single precision. The constructor is the C `init` operation.

| Constructor | Methods |
| --- | --- |
| `rm_running_moments()` | `push(x)`, `push_array(x)`, `merge(other)`, `count()`, `mean()`, `variance()`, `variance_population()`, `standard_deviation()`, `standard_error()`, `min()`, `max()`, `skewness(unbiased = TRUE)`, `kurtosis(unbiased = TRUE)` |
| `rm_running_weighted()` | `push(x, y)`, `push_array(x, y)`, `merge(other)`, `count()`, `sum_of_weights()`, `mean()`, `variance()` |
| `rm_running_covariance()` | `push(x, y)`, `push_array(x, y)`, `merge(other)`, `count()`, `covariance()`, `correlation()`, `slope()`, `intercept()` |
| `rm_exponential_moments(alpha)` | `push(x)`, `push_array(x)`, `count()`, `mean()`, `variance()`, `standard_deviation()` |

For weighted objects, `y` supplies the non-negative weights. `count()` counts values
with positive weights; `variance()` divides by the sum of weights. For moments,
`variance()` is sample variance and `variance_population()` divides by the count.
The shape methods give skewness and excess kurtosis, with an optional sample correction.

`push`, `push_array` and `merge` return the receiving object invisibly so calls can
be chained. Merge objects of the same kind and precision; the source object stays
unchanged. Invalid inputs and undefined results use the error classes described above.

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
