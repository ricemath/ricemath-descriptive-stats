# Fortran package ricemath_stats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

## What it does

This package describes measurements, compares groups and measures how values vary together. Each Fortran subroutine calls the Ricemath C library. A call does not stop the program: it sets `status`, and zero means success.

## Example

Build the C library with `cargo build --release -p ricemath-descriptive-stats-capi`. Then add the folder `fortran/` as a dependency in `fpm.toml` and link with `-L target/release`. A result with several values is a record, for example `rm_line_fit`. An array argument is an assumed-shape array. A function that sorts its data changes the array that you pass.

```fortran
! Delivery times in minutes: the mean, a straight-line fit, then an error.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_stats
  implicit none
  real(c_double) :: minutes(7), res, x(5), y(5)
  type(rm_line_fit) :: fit
  type(rm_error_detail) :: detail
  real(c_double) :: edges(3)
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
status 1 invalid_input
field edges
reason must increase strictly
```

## Errors

Every subroutine ends with `status` and an optional `detail`. `rm_error_kind(status)` gives `RM_INVALID_INPUT`, `RM_NO_VALUE` and so on. `rm_error_kind_name(status)` gives its name. `rm_detail_field(detail)` names the input at fault and `rm_detail_reason(detail)` says why.

## Functions

Every function has a single-precision twin with the suffix `_f32`.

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

### rank

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `call rm_rank(data, method, order, res, detail, status)`

**Result:** No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**It fails when:** A common data rule is broken. Either output buffer is too short.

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

Not in this language: abs, erfc, exp, floor, from_f64, from_number, generalized_kendall, is_finite, is_nan, kaplan_meier, kaplan_meier_at, kaplan_meier_interval, kaplan_meier_mean, kaplan_meier_quantile, ln, ln_gamma, logrank_test, max, min, mul_add, number, p_adjust, reject, sqrt, to_f64, total_cmp, bartlett, bartlett_from_summary, brown_forsythe, f_test_variances, levene, chi_square_gof, chi_square_gof_uniform, chi_square_independence, cramers_v, expected_counts, g_test_gof, g_test_independence, mcnemar, phi_coefficient, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, anova_one_way, anova_one_way_from_summary, kruskal_wallis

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
