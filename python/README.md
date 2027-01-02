# pyrmathstats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

`pyrmathstats` is the Python package of this library. You need no knowledge of Rust to use it. The package has 61 functions. Each function has a twin with the ending `_f32`.

## Install

```sh
pip install pyrmathstats
```

- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and aarch64) and Windows (x64).
- The wheel has no dependency.
- What exists for each platform:

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows | wheel (abi3, Python 3.11 or later) | on PyPI |
| Other systems with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheel for Linux, macOS and Windows | built by the wheels workflow, not on PyPI yet |

- Import the package with this line:

```python
import pyrmathstats as stats
```

More help is in the [install guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-notes.md). The [Python guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python.md) gives the technical details.

Try it in a notebook: [first steps](https://colab.research.google.com/github/ricemath/ricemath-stats/blob/main/notebooks/first_steps.ipynb).

## Quick start

This program finds a mean, a quantile, a median absolute deviation and a Fisher exact test.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(f"mean: {stats.mean(data)}")
print(f"quantile: {stats.quantile(data, 0.75, 6)}")
print(f"mad: {stats.mad(data, [0.0] * len(data))}")
result = stats.fisher_exact([[1, 9], [11, 3]], stats.Alternative.TWO_SIDED)
print(f"fisher p_value: {result.p_value:.6g}")
```

The program prints these lines:

```text
mean: 2.5
quantile: 3.25
mad: 1.0
fisher p_value: 0.00275946
```

This program shows an error. The quantile code 9 is not valid, so the call raises `InvalidInputError`.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
try:
    stats.quantile(data, 0.75, 9)
except stats.InvalidInputError as error:
    print(f"error in argument {error.name}: {error.reason}")
```

The program prints this line:

```text
error in argument kind: is not a valid code
```

## Functions

Each function has a section with its plain description, its call, its inputs, its result, its errors, an example and its method. Each function has a twin with the ending `_f32`. The twin takes the same arguments. It rounds the inputs to 32-bit floats (`f32`) and gives a result that Python holds as a `float`. Use the plain form unless you need the `f32` rounding.

Some functions need work space. The argument `scratch` is a list that you create. Only its length matters; the contents do not matter. The function copies it and does not change your list. The option arguments are integers. `Alternative`, `Bias` and `Method` are integer enums that you can pass instead.

The unit `U` means the unit of your data, for example seconds. A table gives the unit of each input.

**Index**

- Order and ranks: [`sort_values`](#sort_values), [`median`](#median), [`rank`](#rank)
- Quantiles and middle spread: [`quantile`](#quantile), [`quantile_sorted`](#quantile_sorted), [`iqr`](#iqr), [`weighted_quantile`](#weighted_quantile), [`weighted_quantile_sorted`](#weighted_quantile_sorted), [`weighted_median`](#weighted_median)
- One call for a whole task: [`describe_sample`](#describe_sample), [`compare_two_groups`](#compare_two_groups), [`compare_paired`](#compare_paired)
- Ratio of two means: [`ratio_of_means`](#ratio_of_means), [`ratio_of_means_from_summary`](#ratio_of_means_from_summary), [`ratio_of_means_paired`](#ratio_of_means_paired)
- Means and moments: [`mean`](#mean), [`variance`](#variance), [`skewness`](#skewness), [`kurtosis`](#kurtosis), [`weighted_mean`](#weighted_mean), [`weighted_variance`](#weighted_variance), [`weighted_variance_frequency`](#weighted_variance_frequency), [`weighted_variance_reliability`](#weighted_variance_reliability)
- Typical values with less influence from extremes: [`trimmed_mean`](#trimmed_mean), [`winsorized_mean`](#winsorized_mean), [`hodges_lehmann`](#hodges_lehmann), [`hodges_lehmann_shift`](#hodges_lehmann_shift)
- Spread with less influence from extremes: [`mad`](#mad), [`mad_normal`](#mad_normal), [`sn`](#sn), [`qn`](#qn)
- Compare groups and paired changes: [`mann_whitney`](#mann_whitney), [`wilcoxon`](#wilcoxon)
- Tables of counts and odds: [`fisher_exact`](#fisher_exact), [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio), [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval)
- Association between paired measurements: [`pearson`](#pearson), [`spearman`](#spearman), [`kendall_tau_b`](#kendall_tau_b), [`kendall_tau_b_merge`](#kendall_tau_b_merge), [`pearson_test`](#pearson_test), [`spearman_test`](#spearman_test)
- Autocorrelation and serial dependence: [`autocovariance_biased`](#autocovariance_biased), [`autocovariance_unbiased`](#autocovariance_unbiased), [`autocorrelation_biased`](#autocorrelation_biased), [`autocorrelation_unbiased`](#autocorrelation_unbiased), [`ljung_box`](#ljung_box)
- Histograms and bin widths: [`bin_width_sturges`](#bin_width_sturges), [`bin_width_scott`](#bin_width_scott), [`bin_width_freedman_diaconis`](#bin_width_freedman_diaconis), [`bandwidth_scott`](#bandwidth_scott), [`bandwidth_silverman`](#bandwidth_silverman), [`histogram_counts`](#histogram_counts), [`histogram_density`](#histogram_density), [`histogram_equal_counts`](#histogram_equal_counts), [`histogram_equal_density`](#histogram_equal_density), [`histogram_weighted`](#histogram_weighted), [`histogram_weighted_density`](#histogram_weighted_density)
- Kernel density estimates: [`kde_gaussian`](#kde_gaussian), [`kde_gaussian_cdf`](#kde_gaussian_cdf)
- t tests and effect sizes: [`t_test_one_sample`](#t_test_one_sample), [`t_test_two_sample`](#t_test_two_sample), [`t_test_paired`](#t_test_paired), [`t_test_one_sample_from_summary`](#t_test_one_sample_from_summary), [`t_test_two_sample_from_summary`](#t_test_two_sample_from_summary), [`cohen_d`](#cohen_d), [`hedges_g`](#hedges_g)
- Analysis of variance and Kruskal-Wallis: [`anova_one_way`](#anova_one_way), [`anova_one_way_from_summary`](#anova_one_way_from_summary), [`kruskal_wallis`](#kruskal_wallis)
- Tests of equal variances: [`f_test_variances`](#f_test_variances), [`levene`](#levene), [`brown_forsythe`](#brown_forsythe), [`bartlett`](#bartlett), [`bartlett_from_summary`](#bartlett_from_summary)
- Sample tests and data with limits: [`kolmogorov_sf`](#kolmogorov_sf), [`kuiper_sf`](#kuiper_sf), [`kolmogorov_exact_sf`](#kolmogorov_exact_sf), [`anderson_darling_sf`](#anderson_darling_sf), [`anderson_darling_sf_at`](#anderson_darling_sf_at), [`kuiper_one_sample`](#kuiper_one_sample), [`anderson_darling_one_sample`](#anderson_darling_one_sample), [`ks_one_sample`](#ks_one_sample), [`ks_two_sample`](#ks_two_sample), [`kuiper_two_sample`](#kuiper_two_sample), [`anderson_darling_k_sample`](#anderson_darling_k_sample), [`kaplan_meier`](#kaplan_meier), [`kaplan_meier_at`](#kaplan_meier_at), [`kaplan_meier_quantile`](#kaplan_meier_quantile), [`kaplan_meier_mean`](#kaplan_meier_mean), [`kaplan_meier_interval`](#kaplan_meier_interval), [`logrank_test`](#logrank_test), [`generalized_kendall`](#generalized_kendall)
- Chi-square, G and McNemar tests for counts: [`chi_square_gof`](#chi_square_gof), [`chi_square_gof_uniform`](#chi_square_gof_uniform), [`chi_square_independence`](#chi_square_independence), [`expected_counts`](#expected_counts), [`g_test_gof`](#g_test_gof), [`g_test_independence`](#g_test_independence), [`cramers_v`](#cramers_v), [`phi_coefficient`](#phi_coefficient), [`mcnemar`](#mcnemar)
- Corrections for many tests: [`p_adjust`](#p_adjust), [`reject`](#reject)
- Fit lines and curves: [`linear_fit`](#linear_fit), [`linear_fit_origin`](#linear_fit_origin), [`linear_fit_weighted`](#linear_fit_weighted), [`linear_band`](#linear_band), [`poly_fit`](#poly_fit), [`multi_fit`](#multi_fit), [`theil_sen`](#theil_sen)

The Rust library also has helper functions for its own float types. Python does not need them.

Not in this language: from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, total_cmp, is_nan, is_finite, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, anova_one_way, anova_one_way_from_summary, kruskal_wallis, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall

### Result classes

- `TestResult(statistic, p_value)`: a frozen dataclass. `statistic` is a `float` with the value of the test statistic. `p_value` is a `float` from 0 to 1.
- `Interval(lower, upper)`: a frozen dataclass. `lower` and `upper` are `float` bounds.
- `LineFit`, `OriginFit`, `Band` and `TheilSen`: frozen dataclasses of the fit results; the fields are listed in each function section.
- `PolyFit(coef, se, r_squared, residual_sd, df)`: a frozen dataclass; `coef` and `se` are lists with one value per coefficient.
- `HistogramCounts(counts, inside)`, `HistogramDensity(counts, density)` and `WeightedHistogram(sums, total)`: frozen dataclasses of the histogram results.
- `TTestResult`, `AnovaResult`, `KruskalWallisResult`, `FTestResult`, `LeveneResult` and `BartlettResult`: frozen dataclasses of the test results; the fields are listed in each function section. Groups are a list of sequences; they cross to C as one flat array of values and an array of group sizes.
- `Alternative`: `TWO_SIDED` (0) checks both directions. `LESS` (1) checks that the first sample is lower, or that the association is negative. `GREATER` (2) checks that the first sample is higher, or that the association is positive.
- `Bias`: `BIASED` (0) describes the sample. `CORRECTED` (1) adjusts for estimating a population.
- `Method`: `EXACT` (0) counts all possible outcomes. `ASYMPTOTIC` (1) uses a normal approximation.

### `sort_values`

- **In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

- **Call:** `stats.sort_values(data: Sequence[float]) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; zero or more values; fewer than 2**53 values (2**24 for `_f32`) |

- **Result:** `list[float]`, in the unit of the data: a new list, smallest first. Your list does not change.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.sort_values(data))
  ```

  The program prints:

  ```text
  [9.8, 9.9, 10.4, 11.2, 12.5, 13.0, 14.1]
  ```

- **Method:** Check the input, then sort by the total order of floating-point values.
- **Twin:** `stats.sort_values_f32` takes the same arguments.

### `median`

- **In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

- **Call:** `stats.median(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |

- **Result:** `float`, in the unit of the data: the middle value.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.median(data))
  ```

  The program prints:

  ```text
  11.2
  ```

- **Method:** Sort the data and select the middle value or the midpoint of the two middle values.
- **Twin:** `stats.median_f32` takes the same arguments.

### `rank`

- **In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

- **Call:** `stats.rank(data: Sequence[float], method: int, order: Sequence[int], out: Sequence[float]) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `method` | `int` | none | How to calculate the p-value: `Method.EXACT` (0) or `Method.ASYMPTOTIC` (1). | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
  | `order` | `Sequence[int]` | none | Work space for sorted positions. Its length must be at least the length of `data`. The contents do not matter. | at least `len(data)` elements |
  | `out` | `Sequence[float]` | none | Work space for the ranks. Its length must be at least the length of `data`. The contents do not matter. | at least `len(data)` elements |

- **Result:** `list[float]`, no unit: a new list with the copy of `out`. Its first `len(data)` items are the ranks, starting at 1. Your lists do not change.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `order` or `out` has fewer elements than `data`. Correct it: Pass `order` and `out` as long as `data`.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [10.0, 20.0, 20.0, 30.0]
  print(stats.rank(data, 0, [0] * 4, [0.0] * 4))
  ```

  The program prints:

  ```text
  [1.0, 2.5, 2.5, 4.0]
  ```

- **Method:** Sort input positions and assign ranks to each group of equal values.
- **Twin:** `stats.rank_f32` takes the same arguments.

### `quantile`

- **In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

- **Call:** `stats.quantile(data: Sequence[float], p: float, kind: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `p` | `float` | none | The fraction of the sample below the answer. | finite, from 0 to 1 |
  | `kind` | `int` | none | The quantile rule. Code 0 to 8 gives Hyndman-Fan type 1 to 9. | integer from 0 to 8 |

- **Result:** `float`, in the unit of the data: the quantile.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `p` is not a finite number from 0 to 1. Correct it: Pass `p` from 0 to 1.
  - `InvalidInputError` (also `ValueError`): `kind` is not a code from 0 to 8. Correct it: Pass a code from 0 to 8.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.quantile(data, 0.9, 6))
  ```

  The program prints:

  ```text
  13.44
  ```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.
- **Twin:** `stats.quantile_f32` takes the same arguments.

### `quantile_sorted`

- **In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

- **Call:** `stats.quantile_sorted(sorted: Sequence[float], p: float, kind: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sorted` | `Sequence[float]` | unit of the data | The sample, already in increasing order. | finite values; at least 1 value; increasing order; fewer than 2**53 values (2**24 for `_f32`) |
  | `p` | `float` | none | The fraction of the sample below the answer. | finite, from 0 to 1 |
  | `kind` | `int` | none | The quantile rule. Code 0 to 8 gives Hyndman-Fan type 1 to 9. | integer from 0 to 8 |

- **Result:** `float`, in the unit of the data: the quantile.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `p` is not a finite number from 0 to 1. Correct it: Pass `p` from 0 to 1.
  - `InvalidInputError` (also `ValueError`): `kind` is not a code from 0 to 8. Correct it: Pass a code from 0 to 8.
  - `InvalidInputError` (also `ValueError`): `sorted` is not in increasing order. Correct it: Sort the values first, or call the function without `_sorted`.
- **Example:**

  ```python
  import pyrmathstats as stats

  sorted_data = [9.8, 9.9, 10.4, 11.2, 12.5, 13.0, 14.1]
  print(stats.quantile_sorted(sorted_data, 0.25, 6))
  ```

  The program prints:

  ```text
  10.15
  ```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.
- **Twin:** `stats.quantile_sorted_f32` takes the same arguments.

### `iqr`

- **In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

- **Call:** `stats.iqr(data: Sequence[float], kind: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `kind` | `int` | none | The quantile rule. Code 0 to 8 gives Hyndman-Fan type 1 to 9. | integer from 0 to 8 |

- **Result:** `float`, in the unit of the data: the interquartile range (the quantile at 0.75 minus the quantile at 0.25).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `kind` is not a code from 0 to 8. Correct it: Pass a code from 0 to 8.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.iqr(data, 6))
  ```

  The program prints:

  ```text
  2.5999999999999996
  ```

- **Method:** Subtract the lower quartile from the upper quartile using the chosen rule.
- **Twin:** `stats.iqr_f32` takes the same arguments.

### `weighted_quantile`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `stats.weighted_quantile(data: Sequence[float], weights: Sequence[float], p: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |
  | `p` | `float` | none | The fraction of the total weight below the answer. | finite, from 0 to 1 |

- **Result:** `float`, in the unit of the data: one of the data values. A value with weight 0 is never the answer.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `p` is not a finite number from 0 to 1. Correct it: Pass `p` from 0 to 1.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_quantile(data, weights, 0.5))
  ```

  The program prints:

  ```text
  4.0
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.
- **Twin:** `stats.weighted_quantile_f32` takes the same arguments.

### `weighted_quantile_sorted`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `stats.weighted_quantile_sorted(sorted: Sequence[float], weights: Sequence[float], p: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sorted` | `Sequence[float]` | unit of the data | The sample, already in increasing order. | finite values; at least 1 value; increasing order; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |
  | `p` | `float` | none | The fraction of the total weight below the answer. | finite, from 0 to 1 |

- **Result:** `float`, in the unit of the data: one of the data values. A value with weight 0 is never the answer.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `p` is not a finite number from 0 to 1. Correct it: Pass `p` from 0 to 1.
  - `InvalidInputError` (also `ValueError`): `sorted` is not in increasing order. Correct it: Sort the values first, or call the function without `_sorted`.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
- **Example:**

  ```python
  import pyrmathstats as stats

  sorted_data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_quantile_sorted(sorted_data, weights, 0.5))
  ```

  The program prints:

  ```text
  4.0
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.
- **Twin:** `stats.weighted_quantile_sorted_f32` takes the same arguments.

### `weighted_median`

- **In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

- **Call:** `stats.weighted_median(data: Sequence[float], weights: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |

- **Result:** `float`, in the unit of the data: one of the data values. A value with weight 0 is never the answer.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_median(data, weights))
  ```

  The program prints:

  ```text
  4.0
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.
- **Twin:** `stats.weighted_median_f32` takes the same arguments.

### `mean`

- **In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

- **Call:** `stats.mean(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |

- **Result:** `float`, in the unit of the data: the mean.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.mean(data))
  ```

  The program prints:

  ```text
  11.557142857142857
  ```

- **Method:** Sum with rounding compensation and correct the mean in a second pass.
- **Twin:** `stats.mean_f32` takes the same arguments.

### `variance`

- **In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

- **Call:** `stats.variance(data: Sequence[float], bias: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; with `Bias.CORRECTED` at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `bias` | `int` | none | `Bias.BIASED` (0) describes the sample. `Bias.CORRECTED` (1) adjusts for estimating a population. | 0 or 1 |

- **Result:** `float`, in the unit of the data squared. Constant data give 0.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `bias` is not 0 or 1. Correct it: Pass `Bias.BIASED` or `Bias.CORRECTED`.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.variance(data, stats.Bias.CORRECTED))
  ```

  The program prints:

  ```text
  2.7895238095238084
  ```

- **Method:** Use corrected two-pass squared distances from the mean.
- **Twin:** `stats.variance_f32` takes the same arguments.

### `skewness`

- **In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

- **Call:** `stats.skewness(data: Sequence[float], bias: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; with `Bias.CORRECTED` at least 3 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `bias` | `int` | none | `Bias.BIASED` (0) describes the sample. `Bias.CORRECTED` (1) adjusts for estimating a population. | 0 or 1 |

- **Result:** `float`, no unit. A positive value means the upper side is longer.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `bias` is not 0 or 1. Correct it: Pass `Bias.BIASED` or `Bias.CORRECTED`.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `NoValueError` (also `ArithmeticError`): All values are equal, so the spread is zero. Correct it: Use data that vary.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.skewness(data, stats.Bias.BIASED))
  ```

  The program prints:

  ```text
  0.33668064094679495
  ```

- **Method:** Use scaled third and second moments, with the selected bias adjustment.
- **Twin:** `stats.skewness_f32` takes the same arguments.

### `kurtosis`

- **In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

- **Call:** `stats.kurtosis(data: Sequence[float], bias: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; with `Bias.CORRECTED` at least 4 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `bias` | `int` | none | `Bias.BIASED` (0) describes the sample. `Bias.CORRECTED` (1) adjusts for estimating a population. | 0 or 1 |

- **Result:** `float`, no unit: the excess kurtosis. A normal distribution gives 0.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `bias` is not 0 or 1. Correct it: Pass `Bias.BIASED` or `Bias.CORRECTED`.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `NoValueError` (also `ArithmeticError`): All values are equal, so the spread is zero. Correct it: Use data that vary.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.kurtosis(data, stats.Bias.BIASED))
  ```

  The program prints:

  ```text
  -1.355315967134322
  ```

- **Method:** Use scaled fourth and second moments, with the selected bias adjustment.
- **Twin:** `stats.kurtosis_f32` takes the same arguments.

### `weighted_mean`

- **In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

- **Call:** `stats.weighted_mean(data: Sequence[float], weights: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |

- **Result:** `float`, in the unit of the data: the weighted mean.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_mean(data, weights))
  ```

  The program prints:

  ```text
  5.5
  ```

- **Method:** Use compensated weighted sums and a second correction pass.
- **Twin:** `stats.weighted_mean_f32` takes the same arguments.

### `weighted_variance`

- **In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

- **Call:** `stats.weighted_variance(data: Sequence[float], weights: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |

- **Result:** `float`, in the unit of the data squared: the weighted variance.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_variance(data, weights))
  ```

  The program prints:

  ```text
  6.75
  ```

- **Method:** Divide the weighted squared distances from the weighted mean by the total weight.
- **Twin:** `stats.weighted_variance_f32` takes the same arguments.

### `weighted_variance_frequency`

- **In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

- **Call:** `stats.weighted_variance_frequency(data: Sequence[float], weights: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |

- **Result:** `float`, in the unit of the data squared: the weighted variance with frequency weights.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
  - `NoValueError` (also `ArithmeticError`): The corrected weight denominator is not positive and finite. This happens when the weights sum to 1 or less (frequency weights), or when only one weight is not zero (reliability weights). Correct it: Use larger weights, or give more than one value a weight above zero.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_variance_frequency(data, weights))
  ```

  The program prints:

  ```text
  9.0
  ```

- **Method:** Divide weighted squared distances by the total weight minus one.
- **Twin:** `stats.weighted_variance_frequency_f32` takes the same arguments.

### `weighted_variance_reliability`

- **In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

- **Call:** `stats.weighted_variance_reliability(data: Sequence[float], weights: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `weights` | `Sequence[float]` | none | One weight for each value in `data`. | finite and not negative; same length as `data`; the sum must be positive |

- **Result:** `float`, in the unit of the data squared: the weighted variance with reliability weights.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): A weight is negative or not finite, the lengths differ, or the weights sum to zero. Correct it: Pass one finite, nonnegative weight for each value. At least one must be positive.
  - `NoValueError` (also `ArithmeticError`): The corrected weight denominator is not positive and finite. This happens when the weights sum to 1 or less (frequency weights), or when only one weight is not zero (reliability weights). Correct it: Use larger weights, or give more than one value a weight above zero.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [2.0, 4.0, 8.0]
  weights = [1.0, 1.0, 2.0]
  print(stats.weighted_variance_reliability(data, weights))
  ```

  The program prints:

  ```text
  10.8
  ```

- **Method:** Adjust the weighted variance denominator using the sum of squared weights.
- **Twin:** `stats.weighted_variance_reliability_f32` takes the same arguments.

### `trimmed_mean`

- **In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

- **Call:** `stats.trimmed_mean(data: Sequence[float], proportion: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `proportion` | `float` | none | The fraction to cut from each end of the sorted sample. | finite, at least 0 and below 0.5 |

- **Result:** `float`, in the unit of the data: the trimmed mean.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `proportion` is not a finite number from 0 up to, but not including, 0.5. Correct it: Pass a proportion below 0.5.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 100.0]
  print(stats.trimmed_mean(data, 0.1))
  ```

  The program prints:

  ```text
  5.499999999999999
  ```

- **Method:** Sort and remove the chosen count at each end before averaging.
- **Twin:** `stats.trimmed_mean_f32` takes the same arguments.

### `winsorized_mean`

- **In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

- **Call:** `stats.winsorized_mean(data: Sequence[float], proportion: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `proportion` | `float` | none | The fraction to cut from each end of the sorted sample. | finite, at least 0 and below 0.5 |

- **Result:** `float`, in the unit of the data: the winsorized mean.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `proportion` is not a finite number from 0 up to, but not including, 0.5. Correct it: Pass a proportion below 0.5.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 100.0]
  print(stats.winsorized_mean(data, 0.1))
  ```

  The program prints:

  ```text
  5.499999999999999
  ```

- **Method:** Sort and replace each tail value by the nearest retained value before averaging.
- **Twin:** `stats.winsorized_mean_f32` takes the same arguments.

### `hodges_lehmann`

- **In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

- **Call:** `stats.hodges_lehmann(data: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `n * (n + 1) // 2` elements |

- **Result:** `float`, in the unit of the data: the median of all pair midpoints, with each value also paired with itself.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [1.0, 2.0, 4.0, 8.0, 100.0]
  print(stats.hodges_lehmann(data, [0.0] * 15))
  ```

  The program prints:

  ```text
  5.0
  ```

- **Method:** Build all pair midpoints in scratch and take their median.
- **Twin:** `stats.hodges_lehmann_f32` takes the same arguments.

### `hodges_lehmann_shift`

- **In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

- **Call:** `stats.hodges_lehmann_shift(x: Sequence[float], y: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of the data | The first sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of the data | The second sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `len(x) * len(y)` elements |

- **Result:** `float`, in the unit of the data: the median of `x - y`. A positive value puts `x` above `y`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.1, 9.8, 11.4, 10.2]
  y = [13.5, 14.2, 12.9, 15.0, 11.9]
  print(stats.hodges_lehmann_shift(x, y, [0.0] * 20))
  ```

  The program prints:

  ```text
  -2.75
  ```

- **Method:** Form all cross-sample differences and take their median.
- **Twin:** `stats.hodges_lehmann_shift_f32` takes the same arguments.

### `mad`

- **In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

- **Call:** `stats.mad(data: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `n` elements |

- **Result:** `float`, in the unit of the data: the median absolute deviation. It is not negative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.mad(data, [0.0] * len(data)))
  ```

  The program prints:

  ```text
  1.3000000000000007
  ```

- **Method:** Take the median of absolute distances from the sample median.
- **Twin:** `stats.mad_f32` takes the same arguments.

### `mad_normal`

- **In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

- **Call:** `stats.mad_normal(data: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `n` elements |

- **Result:** `float`, in the unit of the data: the median absolute deviation, scaled to match the standard deviation of a normal distribution. It is not negative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.mad_normal(data, [0.0] * len(data)))
  ```

  The program prints:

  ```text
  1.9273828840572833
  ```

- **Method:** Multiply the median absolute deviation by MAD_NORMAL.
- **Twin:** `stats.mad_normal_f32` takes the same arguments.

### `sn`

- **In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

- **Call:** `stats.sn(data: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `2 * n` elements |

- **Result:** `float`, in the unit of the data: the Sn scale. It is not negative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.sn(data, [0.0] * (2 * len(data))))
  ```

  The program prints:

  ```text
  1.66963797437249
  ```

- **Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.
- **Twin:** `stats.sn_f32` takes the same arguments.

### `qn`

- **In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

- **Call:** `stats.qn(data: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The sample. | finite values; at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `n * (n - 1) // 2` elements |

- **Result:** `float`, in the unit of the data: the Qn scale. It is not negative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `NoValueError` (also `ArithmeticError`): The result overflows, so it is not a finite number. Correct it: Scale the data to smaller numbers.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  print(stats.qn(data, [0.0] * 21))
  ```

  The program prints:

  ```text
  2.441058912583583
  ```

- **Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.
- **Twin:** `stats.qn_f32` takes the same arguments.

### `mann_whitney`

- **In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

- **Call:** `stats.mann_whitney(x: Sequence[float], y: Sequence[float], alternative: int, method: int, continuity: int, scratch: Sequence[float]) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of the data | The first sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of the data | The second sample. | finite values; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `alternative` | `int` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |
  | `method` | `int` | none | How to calculate the p-value: `Method.EXACT` (0) or `Method.ASYMPTOTIC` (1). | 0 or 1 |
  | `continuity` | `int` | none | 0 or 1. 1 applies the half-step correction to an approximation. | 0 or 1; exact tests ignore it |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `len(x) + len(y)` elements; with `Method.EXACT` also `len(x) * len(y) // 2 + 1` elements |

- **Result:** `TestResult`: `statistic` is the U statistic of `x` (no unit). `p_value` is the p-value, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
  - `InvalidInputError` (also `ValueError`): With `Method.EXACT`, the pooled samples have equal values, or the number of rank outcomes is too large (more than 2**51 for `f64`, 2**22 for `_f32`). Correct it: Use `Method.ASYMPTOTIC`, or remove the ties.
  - `NoValueError` (also `ArithmeticError`): With `Method.ASYMPTOTIC`, the pooled ranks have zero variance. Correct it: Use data that vary.
  - `InvalidInputError` (also `ValueError`): `alternative` is not 0, 1 or 2. Correct it: Pass `Alternative.TWO_SIDED`, `LESS` or `GREATER`.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.1, 9.8, 11.4, 10.2]
  y = [13.5, 14.2, 12.9, 15.0, 11.9]
  print(stats.mann_whitney(x, y, stats.Alternative.TWO_SIDED, stats.Method.EXACT, 0, [0.0] * 20))
  ```

  The program prints:

  ```text
  TestResult(statistic=1.0, p_value=0.031746031746031744)
  ```

- **Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.
- **Twin:** `stats.mann_whitney_f32` takes the same arguments.

### `wilcoxon`

- **In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

- **Call:** `stats.wilcoxon(data: Sequence[float], zero: int, alternative: int, method: int, continuity: int, scratch: Sequence[float]) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | unit of the data | The paired differences. | finite differences; at least 1 value; fewer than 2**53 values (2**24 for `_f32`) |
  | `zero` | `int` | none | How to treat zero differences: 0 Wilcox drops them, 1 Pratt ranks then drops them, 2 Zsplit shares their ranks between both signs. | 0, 1 or 2 |
  | `alternative` | `int` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |
  | `method` | `int` | none | How to calculate the p-value: `Method.EXACT` (0) or `Method.ASYMPTOTIC` (1). | 0 or 1 |
  | `continuity` | `int` | none | 0 or 1. 1 applies the half-step correction to an approximation. | 0 or 1; exact tests ignore it |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `len(data)` elements; with exact tests also `r * (r + 1) // 4 + 1`, where `r` is the number of ranked differences |

- **Result:** `TestResult`: `statistic` is the sum of the positive ranks, T+ (no unit). `p_value` is the p-value, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
  - `InvalidInputError` (also `ValueError`): With `Method.EXACT`, the ranked differences contain zeros or equal absolute values, or there are 53 or more of them (24 for `_f32`). Correct it: Use `Method.ASYMPTOTIC`, or remove the ties.
  - `NoValueError` (also `ArithmeticError`): All differences are zero (`zero` 0), or the approximation has zero variance. Correct it: Use differences that vary.
  - `InvalidInputError` (also `ValueError`): `alternative` is not 0, 1 or 2. Correct it: Pass `Alternative.TWO_SIDED`, `LESS` or `GREATER`.
- **Example:**

  ```python
  import pyrmathstats as stats

  diffs = [1.5, -0.4, 2.2, 0.9, -1.1, 3.0]
  print(stats.wilcoxon(diffs, 0, stats.Alternative.TWO_SIDED, stats.Method.EXACT, 0, [0.0] * 50))
  ```

  The program prints:

  ```text
  TestResult(statistic=17.0, p_value=0.21875)
  ```

- **Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.
- **Twin:** `stats.wilcoxon_f32` takes the same arguments.

### `fisher_exact`

- **In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

- **Call:** `stats.fisher_exact(table: Sequence[Sequence[int]], alternative: int) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | Two rows of two counts: `[[a, b], [c, d]]`. | four integer counts, each from 0 to 2**64 - 1; the total is below 2**53 (2**24 for `_f32`) |
  | `alternative` | `int` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |

- **Result:** `TestResult`: `statistic` is the sample odds ratio (no unit). It is `inf` when only the denominator is 0, and `nan` when both products are 0. `p_value` is the p-value, from 0 to 1. A zero margin gives 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The table total is too large. Correct it: Use smaller counts.
  - `InvalidInputError` (also `ValueError`): `alternative` is not 0, 1 or 2. Correct it: Pass `Alternative.TWO_SIDED`, `LESS` or `GREATER`.
- **Example:**

  ```python
  import pyrmathstats as stats

  table = [[8, 2], [1, 5]]
  print(stats.fisher_exact(table, stats.Alternative.TWO_SIDED))
  ```

  The program prints:

  ```text
  TestResult(statistic=20.0, p_value=0.03496503496503496)
  ```

- **Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).
- **Twin:** `stats.fisher_exact_f32` takes the same arguments.

### `fisher_conditional_odds_ratio`

- **In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

- **Call:** `stats.fisher_conditional_odds_ratio(table: Sequence[Sequence[int]]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | Two rows of two counts: `[[a, b], [c, d]]`. | four integer counts, each from 0 to 2**64 - 1; the total is below 2**53 (2**24 for `_f32`) |

- **Result:** `float`, no unit: the conditional odds ratio. A table at an end gives 0 or `inf`. A zero margin gives `nan`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The table total is too large. Correct it: Use smaller counts.
- **Example:**

  ```python
  import pyrmathstats as stats

  table = [[8, 2], [1, 5]]
  print(stats.fisher_conditional_odds_ratio(table))
  ```

  The program prints:

  ```text
  15.465819716920985
  ```

- **Method:** Search log odds until the conditional expected count equals the observed count.
- **Twin:** `stats.fisher_conditional_odds_ratio_f32` takes the same arguments.

### `fisher_odds_ratio_interval`

- **In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

- **Call:** `stats.fisher_odds_ratio_interval(table: Sequence[Sequence[int]], confidence: float, alternative: int) -> Interval`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | Two rows of two counts: `[[a, b], [c, d]]`. | four integer counts, each from 0 to 2**64 - 1; the total is below 2**53 (2**24 for `_f32`) |
  | `confidence` | `float` | none | The confidence level of the interval. | finite, above 0 and below 1 |
  | `alternative` | `int` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |

- **Result:** `Interval`: `lower` and `upper` are the bounds of the odds ratio (no unit). `LESS` gives `lower` = 0, `GREATER` gives `upper` = `inf`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): The table total is too large. Correct it: Use smaller counts.
  - `InvalidInputError` (also `ValueError`): `confidence` is not a finite number above 0 and below 1. Correct it: Pass a level such as 0.95.
  - `InvalidInputError` (also `ValueError`): `alternative` is not 0, 1 or 2. Correct it: Pass `Alternative.TWO_SIDED`, `LESS` or `GREATER`.
- **Example:**

  ```python
  import pyrmathstats as stats

  table = [[8, 2], [1, 5]]
  print(stats.fisher_odds_ratio_interval(table, 0.95, stats.Alternative.TWO_SIDED))
  ```

  The program prints:

  ```text
  Interval(lower=1.0088492079476907, upper=1059.6394950862812)
  ```

- **Method:** Invert inclusive fixed-margin probability tails by searching log odds.
- **Twin:** `stats.fisher_odds_ratio_interval_f32` takes the same arguments.

### `pearson`

- **In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

- **Call:** `stats.pearson(x: Sequence[float], y: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of x | The first sample. | finite values; at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of y | The second sample. | finite values; at least 2 values; same length as `x`; fewer than 2**53 values (2**24 for `_f32`) |

- **Result:** `float`, no unit: the coefficient, from -1 to 1. A positive value means the two move together.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `x` and `y` have different lengths. Correct it: Pass two sequences of equal length.
  - `NoValueError` (also `ArithmeticError`): An input has no spread: all its values are equal. Correct it: Use data that vary.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [1.0, 2.0, 3.0, 4.0, 5.0]
  y = [2.1, 3.9, 6.2, 7.8, 10.1]
  print(stats.pearson(x, y))
  ```

  The program prints:

  ```text
  0.9986517555689655
  ```

- **Method:** Use corrected sums of distances from the two means.
- **Twin:** `stats.pearson_f32` takes the same arguments.

### `spearman`

- **In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

- **Call:** `stats.spearman(x: Sequence[float], y: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of x | The first sample. | finite values; at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of y | The second sample. | finite values; at least 2 values; same length as `x`; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `3 * n` elements |

- **Result:** `float`, no unit: the rank coefficient, from -1 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `x` and `y` have different lengths. Correct it: Pass two sequences of equal length.
  - `NoValueError` (also `ArithmeticError`): An input has no spread: all its values are equal. Correct it: Use data that vary.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [1.0, 2.0, 3.0, 4.0, 5.0]
  y = [2.1, 3.9, 6.2, 7.8, 10.1]
  print(stats.spearman(x, y, [0.0] * 15))
  ```

  The program prints:

  ```text
  1.0
  ```

- **Method:** Compute Pearson correlation of tie-averaged ranks.
- **Twin:** `stats.spearman_f32` takes the same arguments.

### `kendall_tau_b`

- **In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

- **Call:** `stats.kendall_tau_b(x: Sequence[float], y: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of x | The first sample. | finite values; at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of y | The second sample. | finite values; at least 2 values; same length as `x`; fewer than 2**53 values (2**24 for `_f32`) |

- **Result:** `float`, no unit: the coefficient, from -1 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `x` and `y` have different lengths. Correct it: Pass two sequences of equal length.
  - `NoValueError` (also `ArithmeticError`): An input has no spread: all its values are equal. Correct it: Use data that vary.
  - `InvalidInputError` (also `ValueError`): The pair count `n * (n - 1) / 2` reaches the count limit. Correct it: Use fewer values.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [1.0, 2.0, 3.0, 4.0, 5.0]
  y = [2.1, 3.9, 6.2, 7.8, 10.1]
  print(stats.kendall_tau_b(x, y))
  ```

  The program prints:

  ```text
  1.0
  ```

- **Method:** Compare every pair and adjust agreement counts for ties.
- **Twin:** `stats.kendall_tau_b_f32` takes the same arguments.

### `kendall_tau_b_merge`

- **In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

- **Call:** `stats.kendall_tau_b_merge(x: Sequence[float], y: Sequence[float], scratch: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of x | The first sample. | finite values; at least 2 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of y | The second sample. | finite values; at least 2 values; same length as `x`; fewer than 2**53 values (2**24 for `_f32`) |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `3 * n` elements |

- **Result:** `float`, no unit: the coefficient, from -1 to 1. It equals `kendall_tau_b`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `x` and `y` have different lengths. Correct it: Pass two sequences of equal length.
  - `NoValueError` (also `ArithmeticError`): An input has no spread: all its values are equal. Correct it: Use data that vary.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
  - `InvalidInputError` (also `ValueError`): The pair count `n * (n - 1) / 2` reaches the count limit. Correct it: Use fewer values.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [1.0, 2.0, 3.0, 4.0, 5.0]
  y = [2.1, 3.9, 6.2, 7.8, 10.1]
  print(stats.kendall_tau_b_merge(x, y, [0.0] * 15))
  ```

  The program prints:

  ```text
  1.0
  ```

- **Method:** Sort paired values and count reversed pairs with merge sorting.
- **Twin:** `stats.kendall_tau_b_merge_f32` takes the same arguments.

### `pearson_test`

- **In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

- **Call:** `stats.pearson_test(x: Sequence[float], y: Sequence[float], alternative: int) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of x | The first sample. | finite values; at least 3 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of y | The second sample. | finite values; at least 3 values; same length as `x`; fewer than 2**53 values (2**24 for `_f32`) |
  | `alternative` | `int` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |

- **Result:** `TestResult`: `statistic` is the coefficient, from -1 to 1 (no unit). `p_value` is the p-value, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `x` and `y` have different lengths. Correct it: Pass two sequences of equal length.
  - `NoValueError` (also `ArithmeticError`): An input has no spread: all its values are equal. Correct it: Use data that vary.
  - `InvalidInputError` (also `ValueError`): `alternative` is not 0, 1 or 2. Correct it: Pass `Alternative.TWO_SIDED`, `LESS` or `GREATER`.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [1.0, 2.0, 3.0, 4.0, 5.0]
  y = [2.1, 3.9, 6.2, 7.8, 10.1]
  print(stats.pearson_test(x, y, stats.Alternative.TWO_SIDED))
  ```

  The program prints:

  ```text
  TestResult(statistic=0.9986517555689655, p_value=5.941539111756671e-05)
  ```

- **Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.
- **Twin:** `stats.pearson_test_f32` takes the same arguments.

### `spearman_test`

- **In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

- **Call:** `stats.spearman_test(x: Sequence[float], y: Sequence[float], alternative: int, scratch: Sequence[float]) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | unit of x | The first sample. | finite values; at least 3 values; fewer than 2**53 values (2**24 for `_f32`) |
  | `y` | `Sequence[float]` | unit of y | The second sample. | finite values; at least 3 values; same length as `x`; fewer than 2**53 values (2**24 for `_f32`) |
  | `alternative` | `int` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |
  | `scratch` | `Sequence[float]` | none | Work space. Only its length matters. The contents do not matter. | at least `3 * n` elements |

- **Result:** `TestResult`: `statistic` is the rank coefficient, from -1 to 1 (no unit). `p_value` is the p-value, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A value is NaN or infinite, the sequence has too few values, or it has too many values. Correct it: Remove the bad values. Pass enough values, and fewer than the limit.
  - `InvalidInputError` (also `ValueError`): `x` and `y` have different lengths. Correct it: Pass two sequences of equal length.
  - `NoValueError` (also `ArithmeticError`): An input has no spread: all its values are equal. Correct it: Use data that vary.
  - `InvalidInputError` (also `ValueError`): `scratch` has fewer elements than the function needs. Correct it: Pass a longer `scratch`. See Inputs.
  - `InvalidInputError` (also `ValueError`): `alternative` is not 0, 1 or 2. Correct it: Pass `Alternative.TWO_SIDED`, `LESS` or `GREATER`.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [1.0, 2.0, 3.0, 4.0, 5.0]
  y = [2.1, 3.9, 6.2, 7.8, 10.1]
  print(stats.spearman_test(x, y, stats.Alternative.TWO_SIDED, [0.0] * 15))
  ```

  The program prints:

  ```text
  TestResult(statistic=1.0, p_value=0.0)
  ```

- **Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.
- **Twin:** `stats.spearman_test_f32` takes the same arguments.

### `autocovariance_biased`

- **In plain words:** Measure how a series moves together with its own past. Use this to see lagged dependence in the unit of the data squared.

- **Call:** `stats.autocovariance_biased(data: Sequence[float], max_lag: int) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `max_lag` | `int` | none | The largest lag; less than the number of values. | see Meaning |

- **Result:** `list[float]`: one value per lag (or bin). Unit: U squared.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.autocovariance_biased([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 3))
  ```

  The program prints:

  ```text
  [4.9375, 3.1640625, 1.40625, -0.1328125]
  ```

- **Method:** Biased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.
- **Twin:** `stats.autocovariance_biased_f32` takes the same arguments.

### `autocovariance_unbiased`

- **In plain words:** Measure how a series moves together with its own past, with the divisor n minus the lag.

- **Call:** `stats.autocovariance_unbiased(data: Sequence[float], max_lag: int) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `max_lag` | `int` | none | The largest lag; less than the number of values. | see Meaning |

- **Result:** `list[float]`: one value per lag (or bin). Unit: U squared.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.autocovariance_unbiased([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 3))
  ```

  The program prints:

  ```text
  [4.9375, 3.6160714285714284, 1.875, -0.2125]
  ```

- **Method:** Unbiased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.
- **Twin:** `stats.autocovariance_unbiased_f32` takes the same arguments.

### `autocorrelation_biased`

- **In plain words:** Scale the biased autocovariance so lag 0 is 1. Use this to compare series of different units.

- **Call:** `stats.autocorrelation_biased(data: Sequence[float], max_lag: int) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `max_lag` | `int` | none | The largest lag; less than the number of values. | see Meaning |

- **Result:** `list[float]`: one value per lag (or bin). Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.autocorrelation_biased([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 3))
  ```

  The program prints:

  ```text
  [1.0, 0.6408227848101266, 0.2848101265822785, -0.02689873417721519]
  ```

- **Method:** Biased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.
- **Twin:** `stats.autocorrelation_biased_f32` takes the same arguments.

### `autocorrelation_unbiased`

- **In plain words:** Scale the unbiased autocovariance so lag 0 is 1. Use this to compare series of different units.

- **Call:** `stats.autocorrelation_unbiased(data: Sequence[float], max_lag: int) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `max_lag` | `int` | none | The largest lag; less than the number of values. | see Meaning |

- **Result:** `list[float]`: one value per lag (or bin). Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.autocorrelation_unbiased([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 3))
  ```

  The program prints:

  ```text
  [1.0, 0.7323688969258589, 0.379746835443038, -0.043037974683544304]
  ```

- **Method:** Unbiased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.
- **Twin:** `stats.autocorrelation_unbiased_f32` takes the same arguments.

### `ljung_box`

- **In plain words:** Test whether a series has serial correlation up to a lag. A large value points to dependence.

- **Call:** `stats.ljung_box(data: Sequence[float], max_lag: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `max_lag` | `int` | none | The largest lag; less than the number of values. | see Meaning |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.ljung_box([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 3))
  ```

  The program prints:

  ```text
  5.786320873486392
  ```

- **Method:** Sum of squared biased autocorrelations at lags 1 to max_lag, each weighted by n(n+2)/(n minus lag).
- **Twin:** `stats.ljung_box_f32` takes the same arguments.

### `bin_width_sturges`

- **In plain words:** Choose a histogram bin width from the count of values.

- **Call:** `stats.bin_width_sturges(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `float`. Unit: U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.bin_width_sturges([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0]))
  ```

  The program prints:

  ```text
  1.625
  ```

- **Method:** Range divided by 1 plus log2 of n.
- **Twin:** `stats.bin_width_sturges_f32` takes the same arguments.

### `bin_width_scott`

- **In plain words:** Choose a histogram bin width from the spread of the data.

- **Call:** `stats.bin_width_scott(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `float`. Unit: U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.bin_width_scott([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0]))
  ```

  The program prints:

  ```text
  4.146181009783861
  ```

- **Method:** 3.49 times the standard deviation, divided by the cube root of n.
- **Twin:** `stats.bin_width_scott_f32` takes the same arguments.

### `bin_width_freedman_diaconis`

- **In plain words:** Choose a histogram bin width that resists outliers. The C function sorts a copy, so your list stays unchanged.

- **Call:** `stats.bin_width_freedman_diaconis(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `float`. Unit: U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.bin_width_freedman_diaconis([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0]))
  ```

  The program prints:

  ```text
  3.5
  ```

- **Method:** 2 times the interquartile range, divided by the cube root of n.
- **Twin:** `stats.bin_width_freedman_diaconis_f32` takes the same arguments.

### `bandwidth_scott`

- **In plain words:** Choose a kernel bandwidth for a density estimate from the spread of the data.

- **Call:** `stats.bandwidth_scott(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `float`. Unit: U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.bandwidth_scott([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0]))
  ```

  The program prints:

  ```text
  1.567225648130135
  ```

- **Method:** Scott's rule: standard deviation times n to the power minus one fifth.
- **Twin:** `stats.bandwidth_scott_f32` takes the same arguments.

### `bandwidth_silverman`

- **In plain words:** Choose a kernel bandwidth for a density estimate that resists outliers.

- **Call:** `stats.bandwidth_silverman(data: Sequence[float]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `float`. Unit: U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.bandwidth_silverman([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0]))
  ```

  The program prints:

  ```text
  1.6600427708026158
  ```

- **Method:** Silverman's rule of thumb from the standard deviation and the interquartile range.
- **Twin:** `stats.bandwidth_silverman_f32` takes the same arguments.

### `kde_gaussian`

- **In plain words:** Estimate the density of the data at one point with a Gaussian kernel.

- **Call:** `stats.kde_gaussian(data: Sequence[float], bandwidth: float, at: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `bandwidth` | `float` | U | The kernel bandwidth, above 0. | see Meaning |
  | `at` | `float` | U | The point where the estimate is made. | see Meaning |

- **Result:** `float`. Unit: 1 per U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kde_gaussian([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 1.5, 4.0))
  ```

  The program prints:

  ```text
  0.12528640196236007
  ```

- **Method:** Mean of Gaussian bumps of the given bandwidth centred on each value.
- **Twin:** `stats.kde_gaussian_f32` takes the same arguments.

### `kde_gaussian_cdf`

- **In plain words:** Estimate the cumulative distribution of the data at one point with a Gaussian kernel.

- **Call:** `stats.kde_gaussian_cdf(data: Sequence[float], bandwidth: float, at: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `bandwidth` | `float` | U | The kernel bandwidth, above 0. | see Meaning |
  | `at` | `float` | U | The point where the estimate is made. | see Meaning |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kde_gaussian_cdf([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 1.5, 4.0))
  ```

  The program prints:

  ```text
  0.4130717548877957
  ```

- **Method:** Mean of Gaussian cumulative distributions of the given bandwidth centred on each value.
- **Twin:** `stats.kde_gaussian_cdf_f32` takes the same arguments.

### `histogram_counts`

- **In plain words:** Count how many values fall in each bin. Use this for a plain histogram with your own bin edges.

- **Call:** `stats.histogram_counts(data: Sequence[float], edges: Sequence[float]) -> HistogramCounts`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `edges` | `Sequence[float]` | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `HistogramCounts`: `counts` (list of int, one per bin) and `inside` (int, the number of values inside the edges). Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.histogram_counts([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], [0.0, 3.0, 6.0, 9.0]))
  ```

  The program prints:

  ```text
  HistogramCounts(counts=[2, 3, 3], inside=8)
  ```

- **Method:** Each bin is half open, lower edge included; the last bin includes its upper edge. Values outside the edges are not counted.
- **Twin:** `stats.histogram_counts_f32` takes the same arguments.

### `histogram_density`

- **In plain words:** Scale bin counts so the histogram has area 1. Use this to compare data sets of different sizes.

- **Call:** `stats.histogram_density(data: Sequence[float], edges: Sequence[float]) -> HistogramDensity`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `edges` | `Sequence[float]` | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `HistogramDensity`: `counts` (list of int) and `density` (list of float, 1 per U). Unit: 1 per U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.histogram_density([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], [0.0, 3.0, 6.0, 9.0]))
  ```

  The program prints:

  ```text
  HistogramDensity(counts=[2, 3, 3], density=[0.08333333333333333, 0.125, 0.125])
  ```

- **Method:** Count in a bin divided by the count inside the edges and by the bin width.
- **Twin:** `stats.histogram_density_f32` takes the same arguments.

### `histogram_equal_counts`

- **In plain words:** Count values in equal-width bins from lo to hi.

- **Call:** `stats.histogram_equal_counts(data: Sequence[float], lo: float, hi: float, bins: int) -> HistogramCounts`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `lo` | `float` | U | The lower end of the binned range. | see Meaning |
  | `hi` | `float` | U | The upper end of the binned range; above lo. | see Meaning |
  | `bins` | `int` | none | The number of equal bins; at least 1. | see Meaning |

- **Result:** `HistogramCounts`: `counts` (list of int, one per bin) and `inside` (int, the number of values inside the edges). Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.histogram_equal_counts([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 0.0, 9.0, 3))
  ```

  The program prints:

  ```text
  HistogramCounts(counts=[2, 3, 3], inside=8)
  ```

- **Method:** Bins of width (hi minus lo) divided by bins; same edge rule as histogram_counts.
- **Twin:** `stats.histogram_equal_counts_f32` takes the same arguments.

### `histogram_equal_density`

- **In plain words:** Scale counts in equal-width bins so the histogram has area 1.

- **Call:** `stats.histogram_equal_density(data: Sequence[float], lo: float, hi: float, bins: int) -> HistogramDensity`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `lo` | `float` | U | The lower end of the binned range. | see Meaning |
  | `hi` | `float` | U | The upper end of the binned range; above lo. | see Meaning |
  | `bins` | `int` | none | The number of equal bins; at least 1. | see Meaning |

- **Result:** `HistogramDensity`: `counts` (list of int) and `density` (list of float, 1 per U). Unit: 1 per U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.histogram_equal_density([1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0], 0.0, 9.0, 3))
  ```

  The program prints:

  ```text
  HistogramDensity(counts=[2, 3, 3], density=[0.08333333333333333, 0.125, 0.125])
  ```

- **Method:** Count divided by the count inside and by the bin width.
- **Twin:** `stats.histogram_equal_density_f32` takes the same arguments.

### `histogram_weighted`

- **In plain words:** Add up the weights of the values in each bin.

- **Call:** `stats.histogram_weighted(data: Sequence[float], weights: Sequence[float], edges: Sequence[float]) -> WeightedHistogram`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `weights` | `Sequence[float]` | weight | One weight per value; not negative. | finite values; a broken rule raises `InvalidInputError` |
  | `edges` | `Sequence[float]` | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `WeightedHistogram`: `sums` (list of float, one per bin) and `total` (float, the weight inside the edges). Unit: weight.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.histogram_weighted(
          [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0],
          [1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 2.0],
          [0.0, 3.0, 6.0, 9.0],
      )
  )
  ```

  The program prints:

  ```text
  WeightedHistogram(sums=[1.5, 4.0, 3.5], total=9.0)
  ```

- **Method:** Sum of the weights of the values in each bin; total is the weight inside the edges.
- **Twin:** `stats.histogram_weighted_f32` takes the same arguments.

### `histogram_weighted_density`

- **In plain words:** Scale weighted bin sums so the histogram has area 1.

- **Call:** `stats.histogram_weighted_density(data: Sequence[float], weights: Sequence[float], edges: Sequence[float]) -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The sample. | finite values; a broken rule raises `InvalidInputError` |
  | `weights` | `Sequence[float]` | weight | One weight per value; not negative. | finite values; a broken rule raises `InvalidInputError` |
  | `edges` | `Sequence[float]` | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `list[float]`: one value per lag (or bin). Unit: 1 per U.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.histogram_weighted_density(
          [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0],
          [1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 2.0],
          [0.0, 3.0, 6.0, 9.0],
      )
  )
  ```

  The program prints:

  ```text
  [0.05555555555555555, 0.14814814814814814, 0.12962962962962962]
  ```

- **Method:** Weight in a bin divided by the total weight inside and by the bin width.
- **Twin:** `stats.histogram_weighted_density_f32` takes the same arguments.

### `linear_fit`

- **In plain words:** Fit a straight line to y against x. Use this for a plain trend with error estimates and a slope test.

- **Call:** `stats.linear_fit(x: Sequence[float], y: Sequence[float]) -> LineFit`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | X | The x values. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `LineFit`: `slope`, `intercept`, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope`, `df`. Unit: Y per X.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.linear_fit([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1]))
  ```

  The program prints:

  ```text
  LineFit(slope=1.9899999999999998, intercept=0.05000000000000071, slope_se=0.05972157622389642, intercept_se=0.19807406022327448, covariance=-0.010700000000000012, r_squared=0.9973053289009771, residual_sd=0.18885620632287067, t_slope=33.32129065950105, p_slope=5.941539111755359e-05, df=3.0)
  ```

- **Method:** Ordinary least squares; the slope test uses Student's t with n minus 2 degrees of freedom.
- **Twin:** `stats.linear_fit_f32` takes the same arguments.

### `linear_fit_origin`

- **In plain words:** Fit a straight line through the origin. Use this only when y must be 0 at x = 0.

- **Call:** `stats.linear_fit_origin(x: Sequence[float], y: Sequence[float]) -> OriginFit`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | X | The x values. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `OriginFit`: `slope`, `slope_se`, `r_squared`, `residual_sd`, `t_slope`, `p_slope`, `df`. Unit: Y per X.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.linear_fit_origin([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1]))
  ```

  The program prints:

  ```text
  OriginFit(slope=2.003636363636364, slope_se=0.022286637585693218, r_squared=0.9995053518298279, residual_sd=0.16528212794546737, t_slope=89.90303521257002, p_slope=9.176893742344425e-08, df=4.0)
  ```

- **Method:** Least squares with no intercept; n minus 1 degrees of freedom.
- **Twin:** `stats.linear_fit_origin_f32` takes the same arguments.

### `linear_fit_weighted`

- **In plain words:** Fit a straight line where some points count more than others. Weights are not negative.

- **Call:** `stats.linear_fit_weighted(x: Sequence[float], y: Sequence[float], weights: Sequence[float]) -> LineFit`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | X | The x values. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |
  | `weights` | `Sequence[float]` | weight | One weight per value; not negative. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `LineFit`: `slope`, `intercept`, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope`, `df`. Unit: Y per X.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.linear_fit_weighted(
          [1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], [1.0, 1.0, 2.0, 2.0, 1.0]
      )
  )
  ```

  The program prints:

  ```text
  LineFit(slope=1.9710526315789472, intercept=0.10526315789473717, slope_se=0.07423043157207031, intercept_se=0.2509446602938769, covariance=-0.017317636195752554, r_squared=0.9957631330450772, residual_sd=0.24459059958123663, t_slope=26.553161416894802, p_slope=0.00011719498356642827, df=3.0)
  ```

- **Method:** Weighted least squares; points of weight 0 are dropped from the degrees of freedom.
- **Twin:** `stats.linear_fit_weighted_f32` takes the same arguments.

### `linear_band`

- **In plain words:** Give the fitted value at one x with confidence and prediction limits.

- **Call:** `stats.linear_band(x: Sequence[float], y: Sequence[float], at: float, level: float) -> Band`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | X | The x values. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |
  | `at` | `float` | U | The point where the estimate is made. | see Meaning |
  | `level` | `float` | none | The confidence level, between 0 and 1, not including 0 or 1. | see Meaning |

- **Result:** `Band`: `estimate`, `conf_lower`, `conf_upper`, `pred_lower`, `pred_upper`, all in the unit of y. Unit: Y.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.linear_band([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], 3.5, 0.95))
  ```

  The program prints:

  ```text
  Band(estimate=7.015, conf_lower=6.729908935600812, conf_upper=7.300091064399187, pred_lower=6.349787516401895, pred_upper=7.680212483598105)
  ```

- **Method:** Fitted value plus or minus a Student's t quantile times the standard error of the mean (confidence) or of a new point (prediction).
- **Twin:** `stats.linear_band_f32` takes the same arguments.

### `poly_fit`

- **In plain words:** Fit a polynomial in powers of x minus a center. Use a center near the middle of x for better numeric stability.

- **Call:** `stats.poly_fit(x: Sequence[float], y: Sequence[float], degree: int, center: float) -> PolyFit`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | X | The x values. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |
  | `degree` | `int` | none | The polynomial degree. | see Meaning |
  | `center` | `float` | X | The center subtracted from x; finite. | see Meaning |

- **Result:** `PolyFit`: `coef` and `se` (lists, one per coefficient), `r_squared`, `residual_sd`, `df`. Unit: Y.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.poly_fit([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], 2, 3.0))
  ```

  The program prints:

  ```text
  PolyFit(coef=[5.977142857142857, 1.9899999999999998, 0.021428571428571304], se=[0.1562833637848838, 0.07091242083423342, 0.059931934181151496], r_squared=0.9974672250284218, residual_sd=0.22424476423255515, df=2.0)
  ```

- **Method:** QR least squares; coef[k] multiplies (x minus center) to the power k.
- **Twin:** `stats.poly_fit_f32` takes the same arguments.

### `multi_fit`

- **In plain words:** Fit y on several columns of a design matrix. Include a column of ones for an intercept.

- **Call:** `stats.multi_fit(design: Sequence[Sequence[float]], y: Sequence[float]) -> PolyFit`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `design` | `Sequence[Sequence[float]]` | mixed | Rows of the design matrix; every row has the same length. | see Meaning |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `PolyFit`: `coef` and `se` (lists, one per coefficient), `r_squared`, `residual_sd`, `df`. Unit: Y.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.multi_fit(
          [[1.0, 1.0], [1.0, 2.0], [1.0, 3.0], [1.0, 4.0], [1.0, 5.0]], [2.1, 3.9, 6.2, 7.8, 10.1]
      )
  )
  ```

  The program prints:

  ```text
  PolyFit(coef=[0.05000000000000342, 1.9899999999999993], se=[0.19807406022327448, 0.059721576223896414], r_squared=0.9973053289009771, residual_sd=0.18885620632287073, df=3.0)
  ```

- **Method:** QR least squares on the row-major design matrix.
- **Twin:** `stats.multi_fit_f32` takes the same arguments.

### `theil_sen`

- **In plain words:** Fit a line that resists outliers by taking the median of pairwise slopes, with a slope range.

- **Call:** `stats.theil_sen(x: Sequence[float], y: Sequence[float], level: float) -> TheilSen`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | X | The x values. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | Y | The y values, one per x. | finite values; a broken rule raises `InvalidInputError` |
  | `level` | `float` | none | The confidence level, between 0 and 1, not including 0 or 1. | see Meaning |

- **Result:** `TheilSen`: `slope`, `intercept`, `slope_lower`, `slope_upper`. Unit: Y per X.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.theil_sen([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], 0.9))
  ```

  The program prints:

  ```text
  TheilSen(slope=1.975, intercept=0.125, slope_lower=1.7999999999999998, slope_upper=2.3)
  ```

- **Method:** Median of all pairwise slopes; the range comes from order statistics of the slopes.
- **Twin:** `stats.theil_sen_f32` takes the same arguments.

### `t_test_one_sample`

- **In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

- **Call:** `stats.t_test_one_sample(x: Sequence[float], mu0: float, confidence: float = 0.95) -> TTestResult`
- **Inputs:** `x` is the sample (finite, at least 2 values); `mu0` is the target in the unit of the data; `confidence` is a fraction between 0 and 1 for the interval.
- **Result:** `TTestResult(statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high)`. The estimate and the interval are in the unit of the data; the other fields have no unit.
- **Errors:** `InvalidInputError` names the bad argument (`x`, `mu0` or `confidence`). `NoValueError` when the sample has zero variance.
- **Example:**

  ```python
  import pyrmathstats as stats

  data = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  r = stats.t_test_one_sample(data, 10.0)
  print(round(r.statistic, 4), round(r.p_two_sided, 4))
  ```

  The program prints:

  ```text
  2.4667 0.0487
  ```

- **Method:** Student t statistic with n - 1 degrees of freedom; the tails come from the regularized incomplete beta function.
- **Twin:** `stats.t_test_one_sample_f32` takes the same arguments.

### `t_test_two_sample`

- **In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

- **Call:** `stats.t_test_two_sample(x: Sequence[float], y: Sequence[float], variances: str = "welch", confidence: float = 0.95) -> TTestResult`
- **Inputs:** `x` and `y` are the samples (finite, at least 2 values each); `variances` is `"pooled"` or `"welch"` (or the code 0 or 1); `confidence` is a fraction.
- **Result:** `TTestResult`; the estimate is `mean(x) - mean(y)`, in the unit of the data.
- **Errors:** `InvalidInputError` names the bad argument; a `variances` name that is not known raises `ValueError`. `NoValueError` when both samples have zero variance.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  y = [11.9, 12.4, 13.8, 15.0, 12.2, 14.6, 13.1]
  r = stats.t_test_two_sample(x, y)
  print(round(r.statistic, 4), round(r.df, 4), round(r.p_two_sided, 4))
  ```

  The program prints:

  ```text
  -2.2147 10.9583 0.0489
  ```

- **Method:** Welch statistic with the Welch degrees of freedom, or the pooled statistic with n1 + n2 - 2.
- **Twin:** `stats.t_test_two_sample_f32` takes the same arguments.

### `t_test_paired`

- **In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

- **Call:** `stats.t_test_paired(x: Sequence[float], y: Sequence[float], confidence: float = 0.95) -> TTestResult`
- **Inputs:** `x` and `y` are samples of the same length (finite, at least 2 pairs); `confidence` is a fraction.
- **Result:** `TTestResult`; the estimate is the mean difference, in the unit of the data.
- **Errors:** `InvalidInputError` names the bad argument. `NoValueError` when all differences are equal.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  y = [11.9, 12.4, 13.8, 15.0, 12.2, 14.6, 13.1]
  r = stats.t_test_paired(x, y)
  print(round(r.statistic, 4), round(r.p_two_sided, 4))
  ```

  The program prints:

  ```text
  -3.5759 0.0117
  ```

- **Method:** One-sample t test of the differences.
- **Twin:** `stats.t_test_paired_f32` takes the same arguments.

### `t_test_one_sample_from_summary`

- **In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

- **Call:** `stats.t_test_one_sample_from_summary(summary: tuple[float, float, int], mu0: float, confidence: float = 0.95) -> TTestResult`
- **Inputs:** `summary` is `(mean, sd, n)` with a finite mean, a standard deviation of 0 or more, and `n` of at least 2; `mu0` and `confidence` as in `t_test_one_sample`.
- **Result:** `TTestResult`.
- **Errors:** `InvalidInputError` names the bad argument (`mean`, `sd`, `n`, `mu0` or `confidence`). `NoValueError` when `sd` is 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  r = stats.t_test_one_sample_from_summary((11.557142857142857, 1.8, 7), 10.0)
  print(round(r.statistic, 4), round(r.p_two_sided, 4))
  ```

  The program prints:

  ```text
  2.2888 0.062
  ```

- **Method:** The same formulas as the raw form, from the summary numbers.
- **Twin:** `stats.t_test_one_sample_from_summary_f32` takes the same arguments.

### `t_test_two_sample_from_summary`

- **In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

- **Call:** `stats.t_test_two_sample_from_summary(first: tuple[float, float, int], second: tuple[float, float, int], variances: str = "welch", confidence: float = 0.95) -> TTestResult`
- **Inputs:** `first` and `second` are `(mean, sd, n)`; `variances` and `confidence` as in `t_test_two_sample`.
- **Result:** `TTestResult`; the estimate is `mean1 - mean2`.
- **Errors:** `InvalidInputError` names the bad argument (`mean1`, `sd1`, `n1`, `mean2`, `sd2`, `n2` or `confidence`). `NoValueError` when both `sd` are 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  r = stats.t_test_two_sample_from_summary((11.5, 1.8, 7), (13.3, 1.1, 7))
  print(round(r.statistic, 4), round(r.df, 4), round(r.p_two_sided, 4))
  ```

  The program prints:

  ```text
  -2.2576 9.933 0.0477
  ```

- **Method:** The same formulas as the raw form, from the summary numbers.
- **Twin:** `stats.t_test_two_sample_from_summary_f32` takes the same arguments.

### `cohen_d`

- **In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

- **Call:** `stats.cohen_d(x: Sequence[float], y: Sequence[float]) -> float`
- **Inputs:** `x` and `y` are the samples (finite, at least 2 values each).
- **Result:** `float`, no unit: `(mean(x) - mean(y)) / sp`.
- **Errors:** `InvalidInputError` names the bad argument. `NoValueError` when the pooled standard deviation is 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  y = [11.9, 12.4, 13.8, 15.0, 12.2, 14.6, 13.1]
  print(round(stats.cohen_d(x, y), 4))
  ```

  The program prints:

  ```text
  -1.1838
  ```

- **Method:** Difference of means divided by the pooled standard deviation.
- **Twin:** `stats.cohen_d_f32` takes the same arguments.

### `hedges_g`

- **In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

- **Call:** `stats.hedges_g(x: Sequence[float], y: Sequence[float]) -> float`
- **Inputs:** `x` and `y` are the samples (finite, at least 2 values each).
- **Result:** `float`, no unit: `cohen_d` times the small-sample factor.
- **Errors:** `InvalidInputError` names the bad argument. `NoValueError` when the pooled standard deviation is 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  y = [11.9, 12.4, 13.8, 15.0, 12.2, 14.6, 13.1]
  print(round(stats.hedges_g(x, y), 4))
  ```

  The program prints:

  ```text
  -1.1082
  ```

- **Method:** `cohen_d` times the bias-correction factor of the degrees of freedom.
- **Twin:** `stats.hedges_g_f32` takes the same arguments.

### `anova_one_way`

- **In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

- **Call:** `stats.anova_one_way(groups: Sequence[Sequence[float]]) -> AnovaResult`
- **Inputs:** `groups` is a list of sequences, at least 2 groups and at least 1 finite value in each (not every group of one value). At most 256 groups.
- **Result:** `AnovaResult(ss_between, ss_within, ss_total, df_between, df_within, ms_between, ms_within, f, p_value, eta_squared, omega_squared)`.
- **Errors:** `InvalidInputError` names `groups`. `NoValueError` when all values are equal.
- **Example:**

  ```python
  import pyrmathstats as stats

  groups = [[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]]
  r = stats.anova_one_way(groups)
  print(round(r.f, 4), round(r.p_value, 4))
  ```

  The program prints:

  ```text
  9.5911 0.0032
  ```

- **Method:** Sums of squares between and within groups; F tail from the regularized incomplete beta function.
- **Twin:** `stats.anova_one_way_f32` takes the same arguments.

### `anova_one_way_from_summary`

- **In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

- **Call:** `stats.anova_one_way_from_summary(n: Sequence[int], mean: Sequence[float], sd: Sequence[float]) -> AnovaResult`
- **Inputs:** three sequences of the same length (at least 2 groups); each count is at least 1.
- **Result:** `AnovaResult`.
- **Errors:** `InvalidInputError` names `n`, `mean` or `sd`.
- **Example:**

  ```python
  import pyrmathstats as stats

  r = stats.anova_one_way_from_summary([5, 5, 5], [5.34, 7.72, 8.56], [0.9, 1.1, 1.5])
  print(round(r.f, 4), round(r.p_value, 4))
  ```

  The program prints:

  ```text
  9.8 0.003
  ```

- **Method:** The same formulas as the raw form, from the summary numbers.
- **Twin:** `stats.anova_one_way_from_summary_f32` takes the same arguments.

### `kruskal_wallis`

- **In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

- **Call:** `stats.kruskal_wallis(groups: Sequence[Sequence[float]]) -> KruskalWallisResult`
- **Inputs:** `groups` is a list of sequences, at least 2 groups with at least 1 finite value each. At most 256 groups.
- **Result:** `KruskalWallisResult(h, df, p_value, tie_correction)`.
- **Errors:** `InvalidInputError` names `groups`. `NoValueError` when all values are equal.
- **Example:**

  ```python
  import pyrmathstats as stats

  groups = [[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]]
  r = stats.kruskal_wallis(groups)
  print(round(r.h, 4), round(r.p_value, 4))
  ```

  The program prints:

  ```text
  8.39 0.0151
  ```

- **Method:** H statistic from mid-ranks with the tie correction; chi-square tail with k - 1 degrees of freedom. The approximation is poor for groups of fewer than 5 values.
- **Twin:** `stats.kruskal_wallis_f32` takes the same arguments.

### `f_test_variances`

- **In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

- **Call:** `stats.f_test_variances(x: Sequence[float], y: Sequence[float]) -> FTestResult`
- **Inputs:** `x` and `y` are the samples (finite, at least 2 values each).
- **Result:** `FTestResult(statistic, df1, df2, p_less, p_greater, p_two_sided)`.
- **Errors:** `InvalidInputError` names the bad argument. `NoValueError` when a variance is 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  x = [12.5, 9.8, 11.2, 14.1, 10.4, 13.0, 9.9]
  y = [11.9, 12.4, 13.8, 15.0, 12.2, 14.6, 13.1]
  r = stats.f_test_variances(x, y)
  print(round(r.statistic, 4), round(r.p_two_sided, 4))
  ```

  The program prints:

  ```text
  1.8915 0.4575
  ```

- **Method:** The ratio of the two sample variances; the tails of the F distribution.
- **Twin:** `stats.f_test_variances_f32` takes the same arguments.

### `levene`

- **In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

- **Call:** `stats.levene(groups: Sequence[Sequence[float]], centre: str = "mean", trim: float = 0.0) -> LeveneResult`
- **Inputs:** `groups` is a list of sequences (at least 2 groups, at least 2 values each); `centre` is `"mean"`, `"median"` or `"trimmed"` (or the code 0, 1 or 2); `trim` is the cut fraction at each end for `"trimmed"`, from 0 up to below 0.5.
- **Result:** `LeveneResult(statistic, df1, df2, p)`.
- **Errors:** `InvalidInputError` names the bad argument; an unknown `centre` name raises `ValueError`. `NoValueError` when all deviations are 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  groups = [[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]]
  r = stats.levene(groups)
  print(round(r.statistic, 4), round(r.p, 4))
  ```

  The program prints:

  ```text
  0.2288 0.7989
  ```

- **Method:** One-way ANOVA of the absolute deviations from the centre of each group.
- **Twin:** `stats.levene_f32` takes the same arguments.

### `brown_forsythe`

- **In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

- **Call:** `stats.brown_forsythe(groups: Sequence[Sequence[float]]) -> LeveneResult`
- **Inputs:** `groups` as in `levene`.
- **Result:** `LeveneResult(statistic, df1, df2, p)`.
- **Errors:** The same as `levene`.
- **Example:**

  ```python
  import pyrmathstats as stats

  groups = [[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]]
  r = stats.brown_forsythe(groups)
  print(round(r.statistic, 4), round(r.p, 4))
  ```

  The program prints:

  ```text
  0.0664 0.9361
  ```

- **Method:** `levene` with the median as the centre.
- **Twin:** `stats.brown_forsythe_f32` takes the same arguments.

### `bartlett`

- **In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

- **Call:** `stats.bartlett(groups: Sequence[Sequence[float]]) -> BartlettResult`
- **Inputs:** `groups` is a list of sequences (at least 2 groups, at least 2 values each).
- **Result:** `BartlettResult(statistic, df, p)`.
- **Errors:** `InvalidInputError` names `groups`. `NoValueError` when a variance is 0.
- **Example:**

  ```python
  import pyrmathstats as stats

  groups = [[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]]
  r = stats.bartlett(groups)
  print(round(r.statistic, 4), round(r.p, 4))
  ```

  The program prints:

  ```text
  0.2337 0.8897
  ```

- **Method:** The Bartlett statistic with the correction factor; chi-square tail with k - 1 degrees of freedom.
- **Twin:** `stats.bartlett_f32` takes the same arguments.

### `bartlett_from_summary`

- **In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

- **Call:** `stats.bartlett_from_summary(n: Sequence[int], variance: Sequence[float]) -> BartlettResult`
- **Inputs:** two sequences of the same length (at least 2 groups); each count is at least 2; each variance is above 0.
- **Result:** `BartlettResult`.
- **Errors:** `InvalidInputError` names `n` or `variance`.
- **Example:**

  ```python
  import pyrmathstats as stats

  r = stats.bartlett_from_summary([5, 5, 5], [0.81, 1.21, 2.25])
  print(round(r.statistic, 4), round(r.p, 4))
  ```

  The program prints:

  ```text
  0.9654 0.6171
  ```

- **Method:** The same formulas as the raw form, from the summary numbers.
- **Twin:** `stats.bartlett_from_summary_f32` takes the same arguments.

### `chi_square_gof`

- **In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

- **Call:** `stats.chi_square_gof(observed: Sequence[int], expected: Sequence[float], estimated_parameters: int = 0) -> CategoricalTest`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed` | `Sequence[int]` | none (counts) | The count in each category. | at least 2 counts, each from 0 to 2**64 - 1 |
  | `expected` | `Sequence[float]` | none (counts) | The expected count in each category. | same length as `observed`; each above 0 and finite; the sum is close to the sum of `observed` |
  | `estimated_parameters` | `int` | none | How many parameters of the model were estimated from the data. | 0 or more; the degrees of freedom must stay at least 1 |

- **Result:** `CategoricalTest`: `statistic` is the statistic (no unit), `df` the degrees of freedom, `p_value` the upper-tail p-value from 0 to 1, and `min_expected` the smallest expected count. A value under 5 means the approximation is weak.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.chi_square_gof([20, 30, 50], [25.0, 25.0, 50.0]))
  ```

  The program prints:

  ```text
  CategoricalTest(statistic=2.0, df=2.0, p_value=0.3678794411714422, min_expected=25.0)
  ```

- **Method:** Sum (O - E)^2 / E over the categories. The degrees of freedom are the number of categories minus 1 minus `estimated_parameters`. The p-value is the upper tail of the chi-square distribution.
- **Twin:** `stats.chi_square_gof_f32` takes the same arguments.

### `chi_square_gof_uniform`

- **In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

- **Call:** `stats.chi_square_gof_uniform(observed: Sequence[int]) -> CategoricalTest`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed` | `Sequence[int]` | none (counts) | The count in each category. | at least 2 counts, each from 0 to 2**64 - 1; the sum is above 0 |

- **Result:** `CategoricalTest`: `statistic` is the statistic (no unit), `df` the degrees of freedom, `p_value` the upper-tail p-value from 0 to 1, and `min_expected` the smallest expected count. A value under 5 means the approximation is weak.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.chi_square_gof_uniform([10, 20, 30]))
  ```

  The program prints:

  ```text
  CategoricalTest(statistic=10.0, df=2.0, p_value=0.006737946999085467, min_expected=20.0)
  ```

- **Method:** Chi-square goodness of fit with the same expected count, the total divided by the number of categories, in every category.
- **Twin:** `stats.chi_square_gof_uniform_f32` takes the same arguments.

### `chi_square_independence`

- **In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

- **Call:** `stats.chi_square_independence(table: Sequence[Sequence[int]], *, yates: bool = False) -> CategoricalTest`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | The rows of the table; every row has the same length. | at least 2 rows and 2 columns; each count from 0 to 2**64 - 1; no empty row or column |
  | `yates` | `bool` | none | Apply the Yates continuity correction. Use it for a 2 by 2 table only. | keyword only; `False` by default |

- **Result:** `CategoricalTest`: `statistic` is the statistic (no unit), `df` the degrees of freedom, `p_value` the upper-tail p-value from 0 to 1, and `min_expected` the smallest expected count. A value under 5 means the approximation is weak.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.chi_square_independence([[12, 5], [7, 16]]))
  ```

  The program prints:

  ```text
  CategoricalTest(statistic=6.3198918011140375, df=1.0, p_value=0.01193909137791228, min_expected=8.075)
  ```

- **Method:** Compare each count with its expected count, row total times column total over the grand total, with the Pearson statistic. The degrees of freedom are (rows - 1)(columns - 1).
- **Twin:** `stats.chi_square_independence_f32` takes the same arguments.

### `expected_counts`

- **In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

- **Call:** `stats.expected_counts(table: Sequence[Sequence[int]]) -> list[list[float]]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | The rows of the table; every row has the same length. | at least 2 rows and 2 columns; each count from 0 to 2**64 - 1 |

- **Result:** A list of rows of expected counts, with the shape of the table.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.expected_counts([[10, 20], [30, 40]]))
  ```

  The program prints:

  ```text
  [[12.0, 18.0], [28.0, 42.0]]
  ```

- **Method:** Each cell is the row total times the column total, divided by the grand total.
- **Twin:** `stats.expected_counts_f32` takes the same arguments.

### `g_test_gof`

- **In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

- **Call:** `stats.g_test_gof(observed: Sequence[int], expected: Sequence[float], estimated_parameters: int = 0) -> CategoricalTest`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `observed` | `Sequence[int]` | none (counts) | The count in each category. | at least 2 counts, each from 0 to 2**64 - 1 |
  | `expected` | `Sequence[float]` | none (counts) | The expected count in each category. | same length as `observed`; each above 0 and finite; the sum is close to the sum of `observed` |
  | `estimated_parameters` | `int` | none | How many parameters of the model were estimated from the data. | 0 or more; the degrees of freedom must stay at least 1 |

- **Result:** `CategoricalTest`: `statistic` is the statistic (no unit), `df` the degrees of freedom, `p_value` the upper-tail p-value from 0 to 1, and `min_expected` the smallest expected count. A value under 5 means the approximation is weak.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.g_test_gof([20, 30, 50], [25.0, 25.0, 50.0]))
  ```

  The program prints:

  ```text
  CategoricalTest(statistic=2.0135513550688877, df=2.0, p_value=0.36539523430296217, min_expected=25.0)
  ```

- **Method:** G is 2 times the sum of O ln(O / E). A zero count adds 0. The p-value is the upper tail of the chi-square distribution.
- **Twin:** `stats.g_test_gof_f32` takes the same arguments.

### `g_test_independence`

- **In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

- **Call:** `stats.g_test_independence(table: Sequence[Sequence[int]]) -> CategoricalTest`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | The rows of the table; every row has the same length. | at least 2 rows and 2 columns; each count from 0 to 2**64 - 1; no empty row or column |

- **Result:** `CategoricalTest`: `statistic` is the statistic (no unit), `df` the degrees of freedom, `p_value` the upper-tail p-value from 0 to 1, and `min_expected` the smallest expected count. A value under 5 means the approximation is weak.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.g_test_independence([[12, 5], [7, 16]]))
  ```

  The program prints:

  ```text
  CategoricalTest(statistic=6.487465023454563, df=1.0, p_value=0.010863778553999429, min_expected=8.075)
  ```

- **Method:** G is 2 times the sum of O ln(O / E) against the expected counts of independence.
- **Twin:** `stats.g_test_independence_f32` takes the same arguments.

### `cramers_v`

- **In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

- **Call:** `stats.cramers_v(table: Sequence[Sequence[int]]) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Sequence[Sequence[int]]` | none (counts) | The rows of the table; every row has the same length. | at least 2 rows and 2 columns; each count from 0 to 2**64 - 1; no empty row or column |

- **Result:** A `float`, with no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.cramers_v([[12, 5], [7, 16]]))
  ```

  The program prints:

  ```text
  0.39748873572448684
  ```

- **Method:** The square root of the Pearson statistic divided by the total and by the smaller of rows - 1 and columns - 1.
- **Twin:** `stats.cramers_v_f32` takes the same arguments.

### `phi_coefficient`

- **In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

- **Call:** `stats.phi_coefficient(a: int, b: int, c: int, d: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `int` | none (counts) | The count in cell a of `[[a, b], [c, d]]`. | from 0 to 2**64 - 1; no empty row or column |
  | `b` | `int` | none (counts) | The count in cell b of `[[a, b], [c, d]]`. | from 0 to 2**64 - 1; no empty row or column |
  | `c` | `int` | none (counts) | The count in cell c of `[[a, b], [c, d]]`. | from 0 to 2**64 - 1; no empty row or column |
  | `d` | `int` | none (counts) | The count in cell d of `[[a, b], [c, d]]`. | from 0 to 2**64 - 1; no empty row or column |

- **Result:** A `float`, with no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.phi_coefficient(12, 5, 7, 16))
  ```

  The program prints:

  ```text
  0.3974887357244869
  ```

- **Method:** (ad - bc) divided by the square root of the product of the four margins.
- **Twin:** `stats.phi_coefficient_f32` takes the same arguments.

### `mcnemar`

- **In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

- **Call:** `stats.mcnemar(b: int, c: int, *, exact: bool = False) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `b` | `int` | none (counts) | Pairs that changed from yes to no. | from 0 to 2**64 - 1; `b + c` is above 0 |
  | `c` | `int` | none (counts) | Pairs that changed from no to yes. | from 0 to 2**64 - 1 |
  | `exact` | `bool` | none | Use the exact binomial test instead of the chi-square approximation. | keyword only; `False` by default |

- **Result:** `TestResult`: `statistic` is the test statistic (no unit) and `p_value` is the p-value from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.mcnemar(3, 12, exact=True))
  ```

  The program prints:

  ```text
  TestResult(statistic=3.0, p_value=0.03515625)
  ```

- **Method:** The statistic is (b - c)^2 / (b + c), or min(b, c) when `exact`. The exact p-value is min(1, 2 P(X <= min(b, c))) for a binomial with n = b + c and p = 1/2.
- **Twin:** `stats.mcnemar_f32` takes the same arguments.

### `p_adjust`

- **In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

- **Call:** `stats.p_adjust(p: Sequence[float], method: str = "holm") -> list[float]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `Sequence[float]` | none | The p-values. | at least 1 value; each from 0 to 1 |
  | `method` | `str` | none | The correction: `"bonferroni"`, `"sidak"`, `"holm"`, `"holm-sidak"`, `"hochberg"`, `"bh"` or `"by"`. Capitals and `_` for `-` are accepted. | one of these names |

- **Result:** A list of adjusted p-values, from 0 to 1, in the order of the input.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.p_adjust([0.01, 0.04, 0.03, 0.005], "holm"))
  ```

  The program prints:

  ```text
  [0.03, 0.06, 0.06, 0.02]
  ```

- **Method:** Bonferroni and Sidak scale each value. Holm and Holm-Sidak step down, Hochberg steps up, and Benjamini-Hochberg and Benjamini-Yekutieli control the false discovery rate. Each result is at most 1.
- **Twin:** `stats.p_adjust_f32` takes the same arguments.

### `reject`

- **In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

- **Call:** `stats.reject(p: Sequence[float], alpha: float, method: str = "holm") -> list[bool]`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `Sequence[float]` | none | The p-values. | at least 1 value; each from 0 to 1 |
  | `alpha` | `float` | none | The level. | above 0 and below 1 |
  | `method` | `str` | none | The correction, as for `p_adjust`. | one of the names of `p_adjust` |

- **Result:** A list of flags in the order of the input; `True` means the test is rejected.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is outside its limits. Correct it: Use the limits in the table.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.reject([0.01, 0.04, 0.03, 0.005], 0.05, "holm"))
  ```

  The program prints:

  ```text
  [True, False, False, True]
  ```

- **Method:** A test is rejected when its adjusted p-value is at most alpha; the step rule gives the same set.
- **Twin:** `stats.reject_f32` takes the same arguments.

### `kolmogorov_sf`

- **In plain words:** Find the tail probability of the Kolmogorov limit law.

- **Call:** `stats.kolmogorov_sf(x: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | The distance, scaled by the square root of the count. | 0 or more |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kolmogorov_sf(1.0))
  ```

  The program prints:

  ```text
  0.26999967167735456
  ```

- **Method:** Sum of the alternating series, or its theta-function form for small x.
- **Twin:** `stats.kolmogorov_sf_f32` takes the same arguments.

### `kuiper_sf`

- **In plain words:** Find the tail probability of the Kuiper limit law.

- **Call:** `stats.kuiper_sf(x: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | The statistic, scaled by the square root of the count. | 0 or more |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kuiper_sf(1.0))
  ```

  The program prints:

  ```text
  0.8220766443569294
  ```

- **Method:** Series of the limit law of the range of the empirical process.
- **Twin:** `stats.kuiper_sf_f32` takes the same arguments.

### `kolmogorov_exact_sf`

- **In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

- **Call:** `stats.kolmogorov_exact_sf(n: int, d: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int` | none | The count of values. | 1 or more |
  | `d` | `float` | none | The distance. | 0 to 1 |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kolmogorov_exact_sf(5, 0.5))
  ```

  The program prints:

  ```text
  0.1120000000000001
  ```

- **Method:** Exact count of ordered paths inside the band.
- **Twin:** `stats.kolmogorov_exact_sf_f32` takes the same arguments.

### `anderson_darling_sf`

- **In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

- **Call:** `stats.anderson_darling_sf(x: float, copies: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | The statistic. | 0 or more |
  | `copies` | `int` | none | The number of independent copies of the law. | 1 to 1000 |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.anderson_darling_sf(1.5, 1))
  ```

  The program prints:

  ```text
  0.17647537284204984
  ```

- **Method:** Contour integral of the Laplace transform of the limit law.
- **Twin:** `stats.anderson_darling_sf_f32` takes the same arguments.

### `anderson_darling_sf_at`

- **In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

- **Call:** `stats.anderson_darling_sf_at(x: float, copies: int, c: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | The statistic. | 0 or more |
  | `copies` | `int` | none | The number of independent copies of the law. | 1 to 1000 |
  | `c` | `float` | none | The contour position. | above 0 |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.anderson_darling_sf_at(1.5, 1, 0.5))
  ```

  The program prints:

  ```text
  0.17647537284204948
  ```

- **Method:** As anderson_darling_sf, with the contour on the line c.
- **Twin:** `stats.anderson_darling_sf_at_f32` takes the same arguments.

### `kuiper_one_sample`

- **In plain words:** Test one sample against a fixed model with the Kuiper test.

- **Call:** `stats.kuiper_one_sample(cdf_values: Sequence[float]) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cdf_values` | `Sequence[float]` | none | Values of a fitted cumulative distribution at the data; each in 0 to 1. | 0 to 1 |

- **Result:** `TestResult` with `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kuiper_one_sample([0.1, 0.4, 0.8, 0.95]))
  ```

  The program prints:

  ```text
  TestResult(statistic=0.45000000000000007, p_value=0.9233011448977057)
  ```

- **Method:** Sum of the largest gaps above and below the empirical function; the input copy is reordered.
- **Twin:** `stats.kuiper_one_sample_f32` takes the same arguments.

### `anderson_darling_one_sample`

- **In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

- **Call:** `stats.anderson_darling_one_sample(cdf_values: Sequence[float]) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cdf_values` | `Sequence[float]` | none | Values of a fitted cumulative distribution at the data; each in 0 to 1. | 0 to 1 |

- **Result:** `TestResult` with `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.anderson_darling_one_sample([0.1, 0.4, 0.8, 0.95]))
  ```

  The program prints:

  ```text
  TestResult(statistic=0.41048146129786023, p_value=0.8382728733846496)
  ```

- **Method:** Weighted squared distance between the empirical and fitted functions; the input copy is reordered.
- **Twin:** `stats.anderson_darling_one_sample_f32` takes the same arguments.

### `ks_one_sample`

- **In plain words:** Find the scratch length that the exact one-sample Kolmogorov-Smirnov test needs for every statistic.

- **Call:** `stats.ks_one_sample(cdf_values: Sequence[float], method: int) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cdf_values` | `Sequence[float]` | none | Values of a fitted cumulative distribution at the data; each in 0 to 1. | 0 to 1 |
  | `method` | `int` | none | 0 exact, 1 asymptotic (`stats.Method`). | 0 or 1 |

- **Result:** `TestResult` with `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.ks_one_sample([0.1, 0.4, 0.8, 0.95], 1))
  ```

  The program prints:

  ```text
  TestResult(statistic=0.30000000000000004, p_value=0.8642827790506042)
  ```

- **Method:** Largest distance between the empirical and fitted functions; the input copy is reordered.
- **Twin:** `stats.ks_one_sample_f32` takes the same arguments.

### `ks_two_sample`

- **In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

- **Call:** `stats.ks_two_sample(x: Sequence[float], y: Sequence[float], method: int) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first sample. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | U | The second sample. | finite values; a broken rule raises `InvalidInputError` |
  | `method` | `int` | none | 0 exact, 1 asymptotic (`stats.Method`). | 0 or 1 |

- **Result:** `TestResult` with `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.ks_two_sample([1.0, 2.0, 2.5], [3.0, 4.0, 0.5, 2.2], 1))
  ```

  The program prints:

  ```text
  TestResult(statistic=0.5, p_value=0.7847698059228019)
  ```

- **Method:** Largest distance between the two empirical functions.
- **Twin:** `stats.ks_two_sample_f32` takes the same arguments.

### `kuiper_two_sample`

- **In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

- **Call:** `stats.kuiper_two_sample(x: Sequence[float], y: Sequence[float]) -> TestResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first sample. | finite values; a broken rule raises `InvalidInputError` |
  | `y` | `Sequence[float]` | U | The second sample. | finite values; a broken rule raises `InvalidInputError` |

- **Result:** `TestResult` with `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kuiper_two_sample([1.0, 2.0, 2.5], [3.0, 4.0, 0.5, 2.2]))
  ```

  The program prints:

  ```text
  TestResult(statistic=0.75, p_value=0.843487910273151)
  ```

- **Method:** Sum of the largest gaps of the two empirical functions.
- **Twin:** `stats.kuiper_two_sample_f32` takes the same arguments.

### `anderson_darling_k_sample`

- **In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

- **Call:** `stats.anderson_darling_k_sample(data: Sequence[float], sizes: Sequence[int]) -> AdKSample`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | All samples, one after the other. | finite values; a broken rule raises `InvalidInputError` |
  | `sizes` | `Sequence[int]` | none | The length of each sample, in order; they add up to the length of `data`. | each 1 or more; at least two |

- **Result:** `AdKSample` with `statistic`, `mean`, `variance` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.anderson_darling_k_sample([1.0, 2.0, 3.5, 4.0, 5.0, 0.2, 6.0], [3, 4]))
  ```

  The program prints:

  ```text
  AdKSample(statistic=1.2944444444444445, mean=1.0, variance=0.34750771604938296, p_value=0.20782627499676554)
  ```

- **Method:** Rank-based statistic with its permutation mean and variance, and a p-value by fitted approximation.
- **Twin:** `stats.anderson_darling_k_sample_f32` takes the same arguments.

### `kaplan_meier`

- **In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

- **Call:** `stats.kaplan_meier(values: Sequence[float], detected: Sequence[int], censoring: int) -> KaplanMeier`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | U | The values and the limits. | finite values; a broken rule raises `InvalidInputError` |
  | `detected` | `Sequence[int]` | none | One flag per value of `values`: 1 measured, 0 limit. | each 0 or 1 |
  | `censoring` | `int` | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |

- **Result:** `KaplanMeier` with the lists `values`, `cdf` and `variance` (one entry per step), and `below_first` and `below_first_variance`. Unit: `values` in U, the rest none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kaplan_meier([1.0, 2.0, 2.0, 3.0, 4.0], [1, 1, 0, 1, 0], 0))
  ```

  The program prints:

  ```text
  KaplanMeier(values=[1.0, 2.0, 3.0], cdf=[0.19999999999999996, 0.3999999999999999, 0.7], variance=[0.03200000000000001, 0.048000000000000015, 0.057000000000000016], below_first=0.0, below_first_variance=0.0)
  ```

- **Method:** Product of the survival fractions at each measured value; Greenwood variance.
- **Twin:** `stats.kaplan_meier_f32` takes the same arguments.

### `kaplan_meier_at`

- **In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

- **Call:** `stats.kaplan_meier_at(t: float, steps_values: Sequence[float], steps_cdf: Sequence[float], below_first: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | U | The point. | finite |
  | `steps_values` | `Sequence[float]` | U | The step values, increasing. | finite values; a broken rule raises `InvalidInputError` |
  | `steps_cdf` | `Sequence[float]` | U | The estimate after each step. | finite values; a broken rule raises `InvalidInputError` |
  | `below_first` | `float` | none | The estimate below the first step. | 0 to 1 |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kaplan_meier_at(1.5, [1.0, 2.0], [0.2, 0.5], 0.0))
  ```

  The program prints:

  ```text
  0.2
  ```

- **Method:** Estimate of P(X < t) read from the steps.
- **Twin:** `stats.kaplan_meier_at_f32` takes the same arguments.

### `kaplan_meier_quantile`

- **In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

- **Call:** `stats.kaplan_meier_quantile(p: float, steps_values: Sequence[float], steps_cdf: Sequence[float], below_first: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | none | The probability. | 0 to 1 |
  | `steps_values` | `Sequence[float]` | U | The step values, increasing. | finite values; a broken rule raises `InvalidInputError` |
  | `steps_cdf` | `Sequence[float]` | U | The estimate after each step. | finite values; a broken rule raises `InvalidInputError` |
  | `below_first` | `float` | none | The estimate below the first step. | 0 to 1 |

- **Result:** `float`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kaplan_meier_quantile(0.3, [1.0, 2.0], [0.2, 0.5], 0.0))
  ```

  The program prints:

  ```text
  2.0
  ```

- **Method:** Smallest step value whose estimate reaches p.
- **Twin:** `stats.kaplan_meier_quantile_f32` takes the same arguments.

### `kaplan_meier_mean`

- **In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

- **Call:** `stats.kaplan_meier_mean(values: Sequence[float], detected: Sequence[int], censoring: int) -> KaplanMeierMean`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `values` | `Sequence[float]` | U | The values and the limits. | finite values; a broken rule raises `InvalidInputError` |
  | `detected` | `Sequence[int]` | none | One flag per value of `values`: 1 measured, 0 limit. | each 0 or 1 |
  | `censoring` | `int` | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |

- **Result:** `KaplanMeierMean` with `mean` (U), `variance` (U squared) and `restricted` (bool).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kaplan_meier_mean([1.0, 2.0, 2.0, 3.0, 4.0], [1, 1, 0, 1, 0], 0))
  ```

  The program prints:

  ```text
  KaplanMeierMean(mean=2.7, variance=0.25700000000000006, restricted=True)
  ```

- **Method:** Area under the estimate; `restricted` is true when the largest value is a limit.
- **Twin:** `stats.kaplan_meier_mean_f32` takes the same arguments.

### `kaplan_meier_interval`

- **In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

- **Call:** `stats.kaplan_meier_interval(cdf: float, variance: float, censoring: int, level: float) -> Interval`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cdf` | `float` | none | The estimate. | 0 to 1 |
  | `variance` | `float` | none | Its Greenwood variance. | 0 or more |
  | `censoring` | `int` | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
  | `level` | `float` | none | The confidence level. | above 0 and below 1 |

- **Result:** `Interval` with `lower` and `upper`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.kaplan_meier_interval(0.4, 0.02, 0, 0.5))
  ```

  The program prints:

  ```text
  Interval(lower=0.31216546762102004, upper=0.5020831403414452)
  ```

- **Method:** Normal interval on a transformed scale, kept inside 0 to 1.
- **Twin:** `stats.kaplan_meier_interval_f32` takes the same arguments.

### `logrank_test`

- **In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

- **Call:** `stats.logrank_test(x: Sequence[float], x_detected: Sequence[int], y: Sequence[float], y_detected: Sequence[int], censoring: int, weight: int, alternative: int) -> LogrankResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first sample. | finite values; a broken rule raises `InvalidInputError` |
  | `x_detected` | `Sequence[int]` | none | One flag per value of `x`: 1 measured, 0 limit. | each 0 or 1 |
  | `y` | `Sequence[float]` | U | The second sample. | finite values; a broken rule raises `InvalidInputError` |
  | `y_detected` | `Sequence[int]` | none | One flag per value of `y`: 1 measured, 0 limit. | each 0 or 1 |
  | `censoring` | `int` | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
  | `weight` | `int` | none | 0 log-rank, 1 Gehan (`stats.CensoredWeight`). | 0 or 1 |
  | `alternative` | `int` | none | 0 two-sided, 1 less, 2 greater (`stats.Alternative`). | 0 to 2 |

- **Result:** `LogrankResult` with `score`, `variance`, `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.logrank_test(
          [2.0, 3.0, 3.0, 5.0, 7.0],
          [1, 1, 0, 1, 0],
          [4.0, 6.0, 6.0, 8.0, 9.0, 10.0],
          [1, 1, 0, 1, 1, 0],
          0,
          0,
          0,
      )
  )
  ```

  The program prints:

  ```text
  LogrankResult(score=1.443073593073593, variance=1.0184044058394708, statistic=-1.4299746706718686, p_value=0.1527242889528355)
  ```

- **Method:** Weighted sum of observed minus expected events of the first sample, scaled by its variance.
- **Twin:** `stats.logrank_test_f32` takes the same arguments.

### `ratio_of_means`

- **In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

- **Call:** `stats.ratio_of_means(x: Sequence[float], y: Sequence[float], variances: int, confidence: float) -> RatioResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first group; its mean is the numerator. | finite values, at least 2 |
  | `y` | `Sequence[float]` | U | The second group; its mean is below the line. | finite values, at least 2 |
  | `variances` | `int` | none | 0 for pooled variance, 1 for Welch (`stats.Variances`). | 0 or 1 |
  | `confidence` | `float` | none | The level of the limits. | finite, above 0 and below 1 |

- **Result:** `RatioResult` with `ratio`, `df`, `t_quantile`, `kind`, `lower`, `upper`, `up_to` and `from_`. The shape of the limits is `kind`: `bounded` (`lower` to `upper`), `outside` (the two half-lines `r <= up_to` and `r >= from`), `at_most` (only an upper limit), `at_least` (only a lower limit) or `unlimited` (every ratio is accepted). A limit that does not exist is absent, never a number. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A sample has fewer than 2 values or a value that is not finite, the samples of the paired form differ in length, or `confidence` is not above 0 and below 1. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The mean of the second sample is 0. Correct it: Use data whose second mean is not zero.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.ratio_of_means(
          [12.1, 13.4, 11.8, 12.9, 13.1, 12.5], [6.1, 5.8, 6.4, 6.0, 5.7, 6.2], 0, 0.95
      )
  )
  ```

  The program prints:

  ```text
  RatioResult(ratio=2.0939226519337013, df=10.0, t_quantile=2.228138851986274, kind='bounded', lower=1.9393842556960528, upper=2.26957307211262, up_to=None, from_=None)
  ```

- **Method:** Fieller's method: the limits are the ratios r for which the t test of mean(x) - r mean(y) = 0 is not refused.
- **Twin:** `stats.ratio_of_means_f32` takes the same arguments.

### `ratio_of_means_from_summary`

- **In plain words:** Give honest limits for the ratio of two means when you have only each group's mean, standard deviation and count. Use it when the raw values are not at hand.

- **Call:** `stats.ratio_of_means_from_summary(mean1: float, sd1: float, n1: int, mean2: float, sd2: float, n2: int, variances: int, confidence: float) -> RatioResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mean1` | `float` | U | Mean of the first group. | finite |
  | `sd1` | `float` | U | Standard deviation of the first group. | finite, not negative |
  | `n1` | `int` | none | Count of the first group. | at least 2 |
  | `mean2` | `float` | U | Mean of the second group. | finite |
  | `sd2` | `float` | U | Standard deviation of the second group. | finite, not negative |
  | `n2` | `int` | none | Count of the second group. | at least 2 |
  | `variances` | `int` | none | 0 for pooled variance, 1 for Welch (`stats.Variances`). | 0 or 1 |
  | `confidence` | `float` | none | The level of the limits. | finite, above 0 and below 1 |

- **Result:** `RatioResult` with `ratio`, `df`, `t_quantile`, `kind`, `lower`, `upper`, `up_to` and `from_`. The shape of the limits is `kind`: `bounded` (`lower` to `upper`), `outside` (the two half-lines `r <= up_to` and `r >= from`), `at_most` (only an upper limit), `at_least` (only a lower limit) or `unlimited` (every ratio is accepted). A limit that does not exist is absent, never a number. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A sample has fewer than 2 values or a value that is not finite, the samples of the paired form differ in length, or `confidence` is not above 0 and below 1. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The mean of the second sample is 0. Correct it: Use data whose second mean is not zero.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.ratio_of_means_from_summary(12.5, 0.7, 5, 6.0, 0.3, 5, 1, 0.95))
  ```

  The program prints:

  ```text
  RatioResult(ratio=2.0833333333333335, df=7.899407230416171, t_quantile=2.311125548651658, kind='bounded', lower=1.9269470530820765, upper=2.2508771224379345, up_to=None, from_=None)
  ```

- **Method:** Fieller's method: the limits are the ratios r for which the t test of mean(x) - r mean(y) = 0 is not refused.
- **Twin:** `stats.ratio_of_means_from_summary_f32` takes the same arguments.

### `ratio_of_means_paired`

- **In plain words:** Give honest limits for the ratio of the means of paired values, for example before and after on the same subjects. Use it when each value of the first sample pairs with one value of the second.

- **Call:** `stats.ratio_of_means_paired(x: Sequence[float], y: Sequence[float], confidence: float) -> RatioResult`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first value of each pair; its mean is the numerator. | finite values, at least 2 |
  | `y` | `Sequence[float]` | U | The second value of each pair; its mean is below the line. | finite values, at least 2 |
  | `confidence` | `float` | none | The level of the limits. | finite, above 0 and below 1 |

- **Result:** `RatioResult` with `ratio`, `df`, `t_quantile`, `kind`, `lower`, `upper`, `up_to` and `from_`. The shape of the limits is `kind`: `bounded` (`lower` to `upper`), `outside` (the two half-lines `r <= up_to` and `r >= from`), `at_most` (only an upper limit), `at_least` (only a lower limit) or `unlimited` (every ratio is accepted). A limit that does not exist is absent, never a number. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A sample has fewer than 2 values or a value that is not finite, the samples of the paired form differ in length, or `confidence` is not above 0 and below 1. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The mean of the second sample is 0. Correct it: Use data whose second mean is not zero.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.ratio_of_means_paired(
          [12.1, 13.4, 11.8, 12.9, 13.1, 12.5], [6.1, 5.8, 6.4, 6.0, 5.7, 6.2], 0.95
      )
  )
  ```

  The program prints:

  ```text
  RatioResult(ratio=2.0939226519337013, df=5.0, t_quantile=2.5705818356363146, kind='bounded', lower=1.9068990613309909, upper=2.297979555679284, up_to=None, from_=None)
  ```

- **Method:** Fieller's method: the limits are the ratios r for which the t test of mean(x) - r mean(y) = 0 is not refused.
- **Twin:** `stats.ratio_of_means_paired_f32` takes the same arguments.

### `describe_sample`

- **In plain words:** Describe one sample in one call: count, mean, spread, the interval of the mean, the quartiles and the shape. Use it when you want the whole answer in one record. A measured input needs no other form: the record itself has the standard error and the intervals.

- **Call:** `stats.describe_sample(data: Sequence[float], confidence: float) -> SampleSummary`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Sequence[float]` | U | The measured values. | finite values, at least 2 |
  | `confidence` | `float` | none | The level of the intervals. | finite, above 0 and below 1 |

- **Result:** `SampleSummary` with `count`, `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr`, `skewness` and `kurtosis`. Unit: U, except `count`, `skewness` and `kurtosis` (none) and `variance` (U squared). `skewness` and `kurtosis` are `None` when the sample is too small or has no spread.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `data` has fewer than 2 values or a value that is not finite, or `confidence` is not above 0 and below 1. Correct it: Pass valid inputs; the error names the field.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(stats.describe_sample(data=[2, 4, 4, 4, 5, 5, 7, 9], confidence=0.95))
  ```

  The program prints:

  ```text
  SampleSummary(count=8, mean=5.0, variance=4.571428571428571, std_dev=2.138089935299395, std_error=0.7559289460184544, mean_low=3.2125120817637898, mean_high=6.78748791823621, smallest=2.0, q1=4.0, median=4.5, q3=5.5, largest=9.0, iqr=1.5, skewness=0.8184875533567997, kurtosis=0.940625)
  ```

- **Method:** Moments, the t interval of the mean, quartiles of type 7 and the standard shape measures; the method page is `docs/methods/whole_task.md#describe_sample`.
- **Twin:** `stats.describe_sample_f32` takes the same arguments.

### `compare_two_groups`

- **In plain words:** Compare two independent groups in one call: the difference of the means, the Welch t test, the interval and the effect size with its interval. Use it when you want the whole answer in one record. A measured input needs no other form: the record itself has the standard error and the intervals.

- **Call:** `stats.compare_two_groups(x: Sequence[float], y: Sequence[float], confidence: float) -> GroupComparison`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first group. | finite values, at least 2 |
  | `y` | `Sequence[float]` | U | The second group. | finite values, at least 2 |
  | `confidence` | `float` | none | The level of the intervals. | finite, above 0 and below 1 |

- **Result:** `GroupComparison` with `count_x`, `count_y`, `mean_x`, `mean_y`, `difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `cohen_d`, `hedges_g`, `g_low` and `g_high`. Unit: U for the means and the difference; the rest has none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A group has fewer than 2 values or a value that is not finite, or `confidence` is not above 0 and below 1. Correct it: Pass valid inputs; the error names the field.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.compare_two_groups(
          x=[5.1, 4.9, 5.6, 5.8, 6.0], y=[4.2, 4.4, 4.8, 4.1, 4.6, 4.5], confidence=0.95
      )
  )
  ```

  The program prints:

  ```text
  GroupComparison(count_x=5, count_y=6, mean_x=5.4799999999999995, mean_y=4.433333333333334, difference=1.046666666666666, t=4.482970449621655, df=5.995910028600902, p_two_sided=0.004186114758962022, difference_low=0.475276639536823, difference_high=1.6180566937965088, cohen_d=2.8648235908057735, hedges_g=2.6192672830224213, g_low=1.004810848006253, g_high=4.23372371803859)
  ```

- **Method:** Welch t test, Cohen d, Hedges g and a large-sample interval of g; the method page is `docs/methods/whole_task.md#compare_two_groups`.
- **Twin:** `stats.compare_two_groups_f32` takes the same arguments.

### `compare_paired`

- **In plain words:** Compare paired values (before and after) in one call: the mean change, the t test of the changes, the interval and the effect size dz with its interval. Use it when each before value pairs with one after value. A measured input needs no other form: the record itself has the standard error and the intervals.

- **Call:** `stats.compare_paired(before: Sequence[float], after: Sequence[float], confidence: float) -> PairedComparison`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `before` | `Sequence[float]` | U | The first value of each pair. | finite values, at least 2 |
  | `after` | `Sequence[float]` | U | The second value of each pair. | as many finite values as `before` |
  | `confidence` | `float` | none | The level of the intervals. | finite, above 0 and below 1 |

- **Result:** `PairedComparison` with `count`, `mean_difference` (after minus before), `sd_difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `effect_dz`, `dz_low` and `dz_high`. Unit: U for the mean and the spread of the changes; the rest has none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): A list has fewer than 2 values or a value that is not finite, the lists differ in length, or `confidence` is not above 0 and below 1. Correct it: Pass valid inputs; the error names the field.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.compare_paired(
          before=[120, 132, 128, 141, 135], after=[115, 128, 127, 133, 130], confidence=0.95
      )
  )
  ```

  The program prints:

  ```text
  PairedComparison(count=5, mean_difference=-4.6, sd_difference=2.5099800796022267, t=-4.09800570932384, df=4.0, p_two_sided=0.0148772915627785, difference_low=-7.716551901050703, difference_high=-1.4834480989492964, effect_dz=-1.8326838676460702, dz_low=-3.2674431239665718, dz_high=-0.39792461132556856)
  ```

- **Method:** Paired t test of the changes and the effect size dz; the method page is `docs/methods/whole_task.md#compare_paired`.
- **Twin:** `stats.compare_paired_f32` takes the same arguments.

### `generalized_kendall`

- **In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

- **Call:** `stats.generalized_kendall(x: Sequence[float], x_detected: Sequence[int], x_censoring: int, y: Sequence[float], y_detected: Sequence[int], y_censoring: int, alternative: int) -> CensoredKendall`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Sequence[float]` | U | The first variable. | finite values; a broken rule raises `InvalidInputError` |
  | `x_detected` | `Sequence[int]` | none | One flag per value of `x`: 1 measured, 0 limit. | each 0 or 1 |
  | `x_censoring` | `int` | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
  | `y` | `Sequence[float]` | U | The second variable. | finite values; a broken rule raises `InvalidInputError` |
  | `y_detected` | `Sequence[int]` | none | One flag per value of `y`: 1 measured, 0 limit. | each 0 or 1 |
  | `y_censoring` | `int` | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
  | `alternative` | `int` | none | 0 two-sided, 1 less, 2 greater (`stats.Alternative`). | 0 to 2 |

- **Result:** `CensoredKendall` with `tau`, `score`, `variance`, `statistic` and `p_value`. Unit: none.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs. Correct it: Pass valid inputs; the error names the field.
  - `NoValueError` (also `ArithmeticError`): The result is not defined, for example the data have no spread. Correct it: Use data with more variation.
- **Example:**

  ```python
  import pyrmathstats as stats

  print(
      stats.generalized_kendall(
          [1.0, 2.0, 2.0, 3.0, 4.0, 5.0],
          [1, 1, 0, 1, 0, 1],
          0,
          [2.0, 1.0, 3.0, 3.0, 5.0, 4.0],
          [1, 1, 0, 1, 1, 0],
          0,
          0,
      )
  )
  ```

  The program prints:

  ```text
  CensoredKendall(tau=0.7627700713964739, score=16.0, variance=61.06666666666666, statistic=2.0474715475413245, p_value=0.040611807710741986)
  ```

- **Method:** Sum of pair scores that are decided by the data; the variance counts the ties and the limits.
- **Twin:** `stats.generalized_kendall_f32` takes the same arguments.

## Errors

A failed call raises a subclass of `StatsError`. This program shows the attributes that you can read:

```python
import pyrmathstats as stats

try:
    stats.variance([1.0], stats.Bias.CORRECTED)
except stats.StatsError as error:
    print(type(error).__name__)
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(error.status, error.kind, error.position)
```

The program prints:

```text
InvalidInputError
invalid_input
data
has too few values
257 1 0
```

- `InvalidInputError` (also a `ValueError`): an input or an option is not valid. Correct the input that `name` shows.
- `NoValueError` (also an `ArithmeticError`): the inputs are valid, but the result has no value. For example, the data have no spread.
- `NullPointerError` (also a `ValueError`): a required pointer is null. Normal use does not cause this.
- `PanicError` (also an `ArithmeticError`): the library caught an internal failure. Report it on the issues page.
- `UnknownError` (also an `ArithmeticError`): the error kind is not known.

An error has these attributes:

- `status`: the full error code.
- `kind` and `kind_name`: the error kind as a number and as a name.
- `name`: the name of the argument that caused the error. It can be empty.
- `reason`: a short text that says what is wrong. Do not test this text in your program.
- `position`: the position of the argument in the underlying call, counting from 0. It is `None` when no argument is the cause.

Python can also raise its own `TypeError`, `ValueError` or `OverflowError` before the library runs. For example, a negative count in a Fisher table raises `ValueError`, and a number in place of a list raises `TypeError`. These errors have no extra attributes. The [Python guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python.md) gives more details.

## Number types

- Data values are Python `float` values. Every number that a function returns is a Python `float`, except for `sort_values` and `rank`, which return a `list` of `float`.
- Options (`kind`, `bias`, `alternative`, `method`, `continuity`, `zero`) are integers. `Alternative`, `Bias` and `Method` are `IntEnum` classes.
- A table for the Fisher functions is two rows of two integer counts. Each count is from 0 to `2**64 - 1`.
- The `_f32` functions round the inputs to 32-bit floats and give back Python floats.
- The functions copy your lists. They never change them.

One function name has up to four forms. The name looks at the types of its real-number arguments:

- All `float`: the plain form. The bits are the same as before. `kolmogorov_sf(1.5)` gives `0.022217962616525127`.
- An `int` or a `fractions.Fraction`, and no `float`: the exact form. The library turns each number into a ratio of two 64-bit integers and rounds once. `kolmogorov_sf(Fraction(3, 2))` gives `0.022217962616525127`. `kolmogorov_sf(3)` gives `3.045995948942526e-08`.
- A `float` beside an `int`: the plain form. Each `int` must be exact in a `float`. The call `kolmogorov_sf(2**53 + 1)` raises an error, because no `float` holds that number.
- `numpy.float32` in every real argument: the `f32` form. `kolmogorov_sf(numpy.float32(1.5))` gives `0.02221796289086342`. The package does not import numpy.

A `bool` is not a number here: the call raises `TypeError`. A `Fraction` with a denominator of 0 cannot be made. A number above the range of `f32` is an error in the `f32` form.

The exact forms exist for the functions that take single numbers: the limit-law tail functions, `kaplan_meier_interval`, `fisher_odds_ratio_interval` and the two `t_test_*_from_summary` functions. Each of the other functions has a list, a structure or an array as input. The binding would have to allocate it, so those functions have no exact form. No function returns an exact `Fraction`.

## Accuracy

We compared each function with reference values. The reference values are exact fractions or numbers that have 60 digits, and a second calculation checks them. The comparison covers 25 functions, each with `f64` and with `f32` numbers. The report gives each error in units of `eps * scale`, where `eps` is the smallest step of the number type. The largest error is 1.12 for `f64` and 0.844 for `f32`. Read the [validation report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) for all numbers.

## Release notes

**Python 0.1.2 - 2026-12-14**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

**Python 0.1.1 - 2026-12-10**

- Released `pyrmathstats` on PyPI for Python programs.
- The package gives access to all 61 statistics functions with both number precisions.
- Invalid inputs produce errors with details that help you find the input to correct.

**Unreleased**

- Added a shared guide that explains every function in plain words, with input limits, results and failure causes.

Read the full [CHANGELOG](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
