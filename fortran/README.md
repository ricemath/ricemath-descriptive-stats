# Fortran package ricemath_stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

## What it does

This package describes measurements, compares groups and measures how values vary together. Each Fortran subroutine calls the Ricemath C library. A call does not stop the program: it sets `status`, and zero means success.

## Example

Build the C library with `cargo build --release -p ricemath-descriptive-stats-capi`. Then add the folder `fortran/` as a dependency in `fpm.toml` and link with `-L target/release`. A result with several values is a record, for example `rm_line_fit`. An array argument is an assumed-shape array. A function that sorts its data changes the array that you pass.

```fortran
! Delivery times in minutes: the mean, a straight-line fit, a Kolmogorov tail probability, then an error.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none
  real(c_double) :: minutes(7), res, x(5), y(5)
  type(rm_line_fit) :: fit
  type(rm_error_detail) :: detail
  real(c_double) :: edges(3), tail
  integer(c_size_t) :: counts(2), inside
  integer(c_int32_t) :: status

  minutes = [31.0_c_double, 28.0_c_double, 35.0_c_double, 29.0_c_double, 90.0_c_double, &
             33.0_c_double, 30.0_c_double]
  call rm_mean(minutes, res, status)
  print '(a,f9.4)', 'mean   ', res
  x = [1.0_c_double, 2.0_c_double, 3.0_c_double, 4.0_c_double, 5.0_c_double]
  y = [2.0_c_double, 4.0_c_double, 5.0_c_double, 4.0_c_double, 5.0_c_double]
  call rm_linear_fit(x, y, fit, status)
  print '(a,f9.4)', 'slope  ', fit%slope
  print '(a,f9.4)', 'r2     ', fit%r_squared
  call rm_kolmogorov_sf(1.0_c_double, tail, status)
  print '(a,f9.4)', 'kolmo  ', tail
  edges = [40.0_c_double, 30.0_c_double, 20.0_c_double]
  call rm_histogram_counts(minutes, edges, counts, inside, status, detail)
  print '(a,i0,a)', 'status ', rm_error_kind(status), ' '//rm_error_kind_name(status)
  print '(a)', 'field '//rm_detail_field(detail)
  print '(a)', 'reason '//rm_detail_reason(detail)
end program example
```

Output:

```text
mean     39.4286
slope     0.6000
r2        0.6000
kolmo     0.2700
status 1 invalid_input
field edges
reason must increase strictly
```

## Errors

Every subroutine ends with `status` and an optional `detail`. `rm_error_kind(status)` gives `RM_INVALID_INPUT`, `RM_NO_VALUE` and so on. `rm_error_kind_name(status)` gives its name. `rm_detail_field(detail)` names the input at fault and `rm_detail_reason(detail)` says why.

## Functions

Every function has a single-precision twin with the suffix `_f32`.

### chi_square_gof

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:** `call rm_chi_square_gof(observed, expected, estimated_parameters, res, detail, status)`

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1.

### chi_square_gof_uniform

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:** `call rm_chi_square_gof_uniform(observed, res, detail, status)`

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**It fails when:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type.

### chi_square_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:** `call rm_chi_square_independence(table, rows, cols, yates, res, detail, status)`

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**It fails when:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2.

### cramers_v

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:** `call rm_cramers_v(table, rows, cols, res, detail, status)`

**Result:** A unit-free value in [0, 1].

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

### expected_counts

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:** `call rm_expected_counts(table, rows, cols, res, detail, status)`

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**It fails when:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols.

### fisher_conditional_odds_ratio

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:** `call rm_fisher_conditional_odds_ratio(table, res, detail, status)`

**Result:** A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**It fails when:** The table total overflows or exceeds its permitted range.

### fisher_exact

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:** `call rm_fisher_exact(table, alternative, res, detail, status)`

**Result:** A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**It fails when:** The table total overflows or exceeds its permitted range.

### fisher_odds_ratio_interval

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:** `call rm_fisher_odds_ratio_interval(table, confidence, alternative, res, detail, status)`

**Result:** Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**It fails when:** The table total overflows or exceeds its permitted range. Confidence is invalid.

### generalized_kendall

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Call:** `call rm_generalized_kendall(x, x_detected, x_censoring, y, y_detected, y_censoring, alternative, res, detail, status)`

**Result:** A `CensoredKendall`: `tau` in [-1, 1], `score`, `variance`, `statistic` and `p_value` in [0, 1].

**It fails when:** A common data rule is broken, the lengths differ, fewer than three pairs are given, no order is known in one variable, or the variance is zero.

### g_test_gof

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `call rm_g_test_gof(observed, expected, estimated_parameters, res, detail, status)`

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The same inputs as `chi_square_gof` are rejected.

### g_test_independence

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `call rm_g_test_independence(table, rows, cols, res, detail, status)`

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`.

### hodges_lehmann

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:** `call rm_hodges_lehmann(data, scratch, res, detail, status)`

**Result:** The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**It fails when:** A common data rule is broken. The pair count overflows or reaches the common count limit, or scratch is too short.

### hodges_lehmann_shift

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:** `call rm_hodges_lehmann_shift(x, y, scratch, res, detail, status)`

**Result:** The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short.

### iqr

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:** `call rm_iqr(data, kind, res, detail, status)`

**Result:** The interquartile range in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite.

### kaplan_meier

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Call:** `call rm_kaplan_meier(values, detected, censoring, order, out_values, out_cdf, out_variance, res, detail, status)`

**Result:** A `KaplanMeier`: `steps` (the count of distinct measured values), `below_first` (the estimate of P(X < first value): 0 for `Right`) and its variance. `values` and `detected` stay unchanged.

**It fails when:** A common data rule is broken, `detected` has another length than `values`, `order` or an output is too short, or no value is measured.

### kaplan_meier_at

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Call:** `call rm_kaplan_meier_at(t, steps_values, steps_cdf, below_first, res, detail, status)`

**Result:** The estimate at `t`, a unit-free number in [0, 1].

**It fails when:** `t` is not finite, a slice is empty or not finite, the two slices differ in length, or `below_first` is not finite.

### kaplan_meier_interval

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Call:** `call rm_kaplan_meier_interval(cdf, variance, censoring, level, res, detail, status)`

**Result:** A `CensoredInterval` with `low` and `high`, unit-free numbers with 0 < low < cdf < high < 1 when the variance is positive.

**It fails when:** `cdf` is outside [0, 1], `variance` is negative or not finite, `level` is outside (0, 1), or the product estimate is 0 or 1.

### kaplan_meier_mean

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Call:** `call rm_kaplan_meier_mean(values, detected, censoring, order, res, detail, status)`

**Result:** A `KaplanMeierMean`: `mean` in unit U, `variance` in unit U squared and `restricted`.

**It fails when:** A common data rule is broken, `detected` has another length, `order` is too short, no value is measured, or a result is not finite.

### kaplan_meier_quantile

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Call:** `call rm_kaplan_meier_quantile(p, steps_values, steps_cdf, below_first, res, detail, status)`

**Result:** A value of the data in unit U.

**It fails when:** `p` is outside (0, 1), an input is not valid, `p` is at or below `below_first`, or no estimate reaches `p`.

### kendall_tau_b

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:** `call rm_kendall_tau_b(x, y, res, detail, status)`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit.

### kendall_tau_b_merge

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:** `call rm_kendall_tau_b_merge(x, y, scratch, res, detail, status)`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows.

### kurtosis

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:** `call rm_kurtosis(data, bias, res, detail, status)`

**Result:** Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

### logrank_test

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Call:** `call rm_logrank_test(x, x_detected, y, y_detected, censoring, weight, alternative, order, res, detail, status)`

**Result:** A `LogrankResult`: `score`, `variance`, `statistic` (positive when the first sample has larger values) and `p_value` in [0, 1].

**It fails when:** A common data rule is broken, a flag slice has another length, `order` is too short, no value is measured, or the variance is zero.

### mad

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:** `call rm_mad(data, scratch, res, detail, status)`

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### mad_normal

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:** `call rm_mad_normal(data, scratch, res, detail, status)`

**Result:** A nonnegative spread in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### mann_whitney

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:** `call rm_mann_whitney(x, y, alternative, method, continuity, scratch, res, detail, status)`

**Result:** A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**It fails when:** A common data rule is broken. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero.

### mcnemar

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:** `call rm_mcnemar(b, c, exact, res, detail, status)`

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**It fails when:** b + c is 0, or it overflows or is too large for the type.

### mean

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:** `call rm_mean(data, res, detail, status)`

**Result:** The arithmetic mean in U; data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

### median

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:** `call rm_median(data, res, detail, status)`

**Result:** The median in U; it sorts `data` in place.

**It fails when:** A common data rule is broken.

### p_adjust

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Call:** `call rm_p_adjust(p, method, res, work, detail, status)`

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

### pearson

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:** `call rm_pearson(x, y, res, detail, status)`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

### pearson_test

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:** `call rm_pearson_test(x, y, alternative, res, detail, status)`

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite.

### phi_coefficient

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:** `call rm_phi_coefficient(a, b, c, d, res, detail, status)`

**Result:** A unit-free value in [-1, 1].

**It fails when:** A margin of the table is 0 (no value), or a product of counts is too large.

### qn

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:** `call rm_qn(data, scratch, res, detail, status)`

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### quantile

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:** `call rm_quantile(data, p, kind, res, detail, status)`

**Result:** A quantile in U. It sorts `data` in place.

**It fails when:** A common data rule is broken. The probability is invalid.

### quantile_sorted

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:** `call rm_quantile_sorted(sorted, p, kind, res, detail, status)`

**Result:** A quantile in U. The input stays unchanged.

**It fails when:** A common data rule is broken. The probability is invalid. The input is not in increasing order.

### ratio_of_means

**In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

**Call:** `call rm_ratio_of_means(x, y, variances, confidence, res, status, detail)`

**Result:** `res` is an `rm_ratio_result` (`rm_ratio_result_f32` for the `_f32` form) with `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `kind`. `kind` is `RM_RATIO_BOUNDED`, `RM_RATIO_OUTSIDE`, `RM_RATIO_AT_MOST`, `RM_RATIO_AT_LEAST` or `RM_RATIO_UNLIMITED`. A limit that does not exist is NaN; `rm_limit_exists(limit)` is false for it.

**It fails when:** A common data rule is broken, a group has fewer than 2 values, `confidence` is outside (0, 1), or the mean of the second group is 0.

### ratio_of_means_from_summary

**In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Call:** `call rm_ratio_of_means_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence, res, status, detail)`

**Result:** `res` is an `rm_ratio_result` (`rm_ratio_result_f32` for the `_f32` form) with `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `kind`. `kind` is `RM_RATIO_BOUNDED`, `RM_RATIO_OUTSIDE`, `RM_RATIO_AT_MOST`, `RM_RATIO_AT_LEAST` or `RM_RATIO_UNLIMITED`. A limit that does not exist is NaN; `rm_limit_exists(limit)` is false for it.

**It fails when:** A common data rule is broken, a group has fewer than 2 values, `confidence` is outside (0, 1), or the mean of the second group is 0.

### ratio_of_means_paired

**In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

**Call:** `call rm_ratio_of_means_paired(x, y, confidence, res, status, detail)`

**Result:** `res` is an `rm_ratio_result` (`rm_ratio_result_f32` for the `_f32` form) with `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` and `kind`. `kind` is `RM_RATIO_BOUNDED`, `RM_RATIO_OUTSIDE`, `RM_RATIO_AT_MOST`, `RM_RATIO_AT_LEAST` or `RM_RATIO_UNLIMITED`. A limit that does not exist is NaN; `rm_limit_exists(limit)` is false for it.

**It fails when:** A common data rule is broken, a group has fewer than 2 values, `confidence` is outside (0, 1), or the mean of the second group is 0.

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `call rm_rank(data, method, order, res, detail, status)`

**Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**It fails when:** A common data rule is broken. Either output buffer is too short.

### reject

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Call:** `call rm_reject(p, alpha, method, flags, work, count, detail, status)`

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`.

### skewness

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:** `call rm_skewness(data, bias, res, detail, status)`

**Result:** Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. Zero spread prevents this result.

### sn

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:** `call rm_sn(data, scratch, res, detail, status)`

**Result:** A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**It fails when:** A common data rule is broken. The calculated result is not finite. The scratch size overflows or scratch is too short.

### sort_values

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:** `call rm_sort_values(data, detail, status)`

**Result:** No value; it sorts `data` in place, with negative zero before positive zero.

**It fails when:** A common data rule is broken.

### spearman

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:** `call rm_spearman(x, y, scratch, res, detail, status)`

**Result:** A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

### spearman_test

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:** `call rm_spearman_test(x, y, alternative, scratch, res, detail, status)`

**Result:** A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**It fails when:** A common data rule is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows.

### trimmed_mean

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:** `call rm_trimmed_mean(data, proportion, res, detail, status)`

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

### variance

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:** `call rm_variance(data, bias, res, detail, status)`

**Result:** The variance in U squared; constant data give zero. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite.

### weighted_mean

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:** `call rm_weighted_mean(data, weights, res, detail, status)`

**Result:** The weighted mean in U. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

### weighted_median

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:** `call rm_weighted_median(data, weights, res, detail, status)`

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken.

### weighted_quantile

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `call rm_weighted_quantile(data, weights, p, res, detail, status)`

**Result:** A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid.

### weighted_quantile_sorted

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `call rm_weighted_quantile_sorted(sorted, weights, p, res, detail, status)`

**Result:** A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**It fails when:** A common data rule is broken. A weight rule is broken. The probability is invalid. Values are not sorted.

### weighted_variance

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:** `call rm_weighted_variance(data, weights, res, detail, status)`

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken.

### weighted_variance_frequency

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:** `call rm_weighted_variance_frequency(data, weights, res, detail, status)`

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one.

### weighted_variance_reliability

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:** `call rm_weighted_variance_reliability(data, weights, res, detail, status)`

**Result:** The weighted variance in U squared. Data stay unchanged.

**It fails when:** A common data rule is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero.

### wilcoxon

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:** `call rm_wilcoxon(data, zero, alternative, method, continuity, scratch, res, detail, status)`

**Result:** A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**It fails when:** A common data rule is broken. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero.

### winsorized_mean

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:** `call rm_winsorized_mean(data, proportion, res, detail, status)`

**Result:** A mean in U; it sorts `data` in place.

**It fails when:** A common data rule is broken. The calculated result is not finite. The cut proportion is invalid.

## Not in this language

Not in this language: abs, anova_one_way, anova_one_way_from_summary, bartlett, bartlett_from_summary, brown_forsythe, cohen_d, erfc, exp, f_test_variances, floor, from_f64, from_number, hedges_g, is_finite, is_nan, kruskal_wallis, levene, ln, ln_gamma, max, min, mul_add, number, sqrt, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, to_f64, total_cmp

The reason: the C library does not export these. They are Rust helpers or need a Rust type, so a program in this language cannot call them.

## Running statistics for values that arrive one at a time

The module `ricemath_stats_streaming` holds four derived types, each with an `_f32` twin: `rm_moments`, `rm_weighted`, `rm_covariance` and `rm_exponential`. A type is a plain record of 64 bytes that you own. There is no handle and no allocation. The code of the module is written by `fortran/gen/gen_streaming.py`.

Start a state with `call rm_moments_init(m)`. Add values with `rm_moments_push(m, x)` or `rm_moments_push_array(m, xs)`. Join two states with `rm_moments_merge(m, other)` (not for `rm_exponential`, which also takes `alpha` in its `init`). Each result has a getter: `rm_moments_mean(m)`, `rm_moments_variance(m)`, `rm_moments_skewness(m, bias)` and so on, with the names of the Rust methods. Results are in the unit of the data. A subroutine or getter takes an optional `stat`. A bad value (not finite) or an empty state gives a nonzero `stat`, and a getter then returns NaN. The count is `rm_moments_count(m)`.

```fortran
type(rm_moments) :: m
call rm_moments_init(m)
call rm_moments_push_array(m, [1d0, 2d0, 4d0])
print *, rm_moments_mean(m)
```

The test `fortran/test/test_streaming.f90` replays `tests/data/streaming.tsv` and tests invalid input.

## Running percentiles and histograms

The types `rm_histogram` and `rm_sketch` (and the `_f32` twins) are plain records that you own, like the types above. The state keeps the address of your edge and count arrays: they must be contiguous variables that stay unchanged until the last call. One call adds a whole array.

```fortran
type(rm_histogram) :: h
integer(c_int64_t) :: counts(2)
call rm_histogram_init(h, [0d0, 1d0, 2d0], counts)
call rm_histogram_push_array(h, [0.5d0, 1.5d0, 1.7d0])
```

Use `rm_histogram_push_array_skipping(h, xs, skipped)` to skip values that are not finite, `rm_histogram_merge(h, other)` to join two histograms with equal edges and `rm_histogram_quantile_bins(h, q, lower, upper)` for the bin that holds a quantile. The sketch has `rm_sketch_init(s, relative_error, min_abs, pos, neg)` with two count arrays of equal size, the same push, skip and merge calls, and `rm_sketch_quantile(s, q, holds)`. A bad argument gives a nonzero `stat`; the result is then NaN. The test `fortran/test/test_running_quantiles.f90` covers these calls.

## Release notes

The series, histogram, kernel and regression functions are new in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
