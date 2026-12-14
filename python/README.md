# pyrmathstats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

`pyrmathstats` is the Python package of this library. You need no knowledge of Rust to use it. The package has 36 functions. Each function has a twin with the ending `_f32`.

## Install

```sh
pip install pyrmathstats
```

- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and aarch64) and Windows (x64).
- The wheel has no dependency.
- Import the package with this line:

```python
import pyrmathstats as stats
```

More help is in the [install guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-notes.md). The [Python guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python.md) gives the technical details.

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
- Means and moments: [`mean`](#mean), [`variance`](#variance), [`skewness`](#skewness), [`kurtosis`](#kurtosis), [`weighted_mean`](#weighted_mean), [`weighted_variance`](#weighted_variance), [`weighted_variance_frequency`](#weighted_variance_frequency), [`weighted_variance_reliability`](#weighted_variance_reliability)
- Typical values with less influence from extremes: [`trimmed_mean`](#trimmed_mean), [`winsorized_mean`](#winsorized_mean), [`hodges_lehmann`](#hodges_lehmann), [`hodges_lehmann_shift`](#hodges_lehmann_shift)
- Spread with less influence from extremes: [`mad`](#mad), [`mad_normal`](#mad_normal), [`sn`](#sn), [`qn`](#qn)
- Compare groups and paired changes: [`mann_whitney`](#mann_whitney), [`wilcoxon`](#wilcoxon)
- Tables of counts and odds: [`fisher_exact`](#fisher_exact), [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio), [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval)
- Association between paired measurements: [`pearson`](#pearson), [`spearman`](#spearman), [`kendall_tau_b`](#kendall_tau_b), [`kendall_tau_b_merge`](#kendall_tau_b_merge), [`pearson_test`](#pearson_test), [`spearman_test`](#spearman_test)

The Rust library also has helper functions for its own float types. Python does not need them.

Not in this language: from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, total_cmp, is_nan, is_finite

### Result classes

- `TestResult(statistic, p_value)`: a frozen dataclass. `statistic` is a `float` with the value of the test statistic. `p_value` is a `float` from 0 to 1.
- `Interval(lower, upper)`: a frozen dataclass. `lower` and `upper` are `float` bounds.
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
  | `method` | `int (or `Method`)` | none | How to calculate the p-value: `Method.EXACT` (0) or `Method.ASYMPTOTIC` (1). | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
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
  | `bias` | `int (or `Bias`)` | none | `Bias.BIASED` (0) describes the sample. `Bias.CORRECTED` (1) adjusts for estimating a population. | 0 or 1 |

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
  | `bias` | `int (or `Bias`)` | none | `Bias.BIASED` (0) describes the sample. `Bias.CORRECTED` (1) adjusts for estimating a population. | 0 or 1 |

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
  | `bias` | `int (or `Bias`)` | none | `Bias.BIASED` (0) describes the sample. `Bias.CORRECTED` (1) adjusts for estimating a population. | 0 or 1 |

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
  | `alternative` | `int (or `Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |
  | `method` | `int (or `Method`)` | none | How to calculate the p-value: `Method.EXACT` (0) or `Method.ASYMPTOTIC` (1). | 0 or 1 |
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
  | `alternative` | `int (or `Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |
  | `method` | `int (or `Method`)` | none | How to calculate the p-value: `Method.EXACT` (0) or `Method.ASYMPTOTIC` (1). | 0 or 1 |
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
  | `alternative` | `int (or `Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |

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
  | `alternative` | `int (or `Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |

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
  | `alternative` | `int (or `Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |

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
  | `alternative` | `int (or `Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `LESS` (1) or `GREATER` (2). | 0, 1 or 2 |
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

## Accuracy

We compared each function with reference values. The reference values are exact fractions or numbers that have 60 digits, and a second calculation checks them. The comparison covers 25 functions, each with `f64` and with `f32` numbers. The report gives each error in units of `eps * scale`, where `eps` is the smallest step of the number type. The largest error is 1.12 for `f64` and 0.844 for `f32`. Read the [validation report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) for all numbers.

## Release notes

**Python 0.1.1 - 2026-12-10**

- Released `pyrmathstats` on PyPI for Python programs.
- The package gives access to all 36 statistics functions with both number precisions.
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
