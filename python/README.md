# pyrmathstats

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/pages/under-construction.md#vb)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

`pyrmathstats` brings this library to Python. You do not need to know Rust to use it.

## Install

```sh
pip install pyrmathstats
```

- Python 3.11 or later is required.
- The package is one wheel (a ready-made package file) for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and aarch64) and Windows (x64).
- The package needs no other package.

Import the package in your program:

```python
import pyrmathstats as stats
```

The [install guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-install.md) has more detail. The [wheel notes](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-notes.md) answer common questions. The [Python guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python.md) describes how the package works inside.

## Quick start

This program gets four results. It prints a mean, a quantile, a median absolute deviation and a Fisher exact test p-value.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(f"mean: {stats.mean(data)}")
print(f"quantile: {stats.quantile(data, 0.75, 6)}")
print(f"mad: {stats.mad(data, [0.0] * len(data))}")
result = stats.fisher_exact([[1, 9], [11, 3]], stats.Alternative.TWO_SIDED)
print(f"fisher p_value: {result.p_value:.6g}")
```

The program prints:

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

The program prints:

```text
error in argument kind: is not a valid code
```

## Functions

Every function takes lists (or other sequences) of numbers. Each function copies its inputs and never changes them. Each function has an `_f32` form that rounds its inputs to 32-bit floats.

Option codes are whole numbers. `Alternative`, `Bias` and `Method` are `IntEnum` classes, so you can pass `Alternative.LESS` or the number 1.

- `Alternative`: `TWO_SIDED` (0) tests both directions, `LESS` (1) tests for a lower first sample or a negative link, `GREATER` (2) tests for a higher first sample or a positive link.
- `Bias`: `BIASED` (0) describes the data you give. `CORRECTED` (1) adjusts for a sample from a larger population.
- `Method`: `EXACT` (0) counts the possible outcomes. `ASYMPTOTIC` (1) uses a normal approximation.

Two classes hold results. `TestResult` has the fields `statistic` and `p_value`. `Interval` has the fields `lower` and `upper`. Both are frozen dataclasses.

Index of functions:

- **Order and ranks:** [`sort_values`](#sort_values), [`median`](#median), [`rank`](#rank).
- **Quantiles and middle spread:** [`quantile`](#quantile), [`quantile_sorted`](#quantile_sorted), [`iqr`](#iqr), [`weighted_quantile`](#weighted_quantile), [`weighted_quantile_sorted`](#weighted_quantile_sorted), [`weighted_median`](#weighted_median).
- **Means and moments:** [`mean`](#mean), [`variance`](#variance), [`skewness`](#skewness), [`kurtosis`](#kurtosis), [`weighted_mean`](#weighted_mean), [`weighted_variance`](#weighted_variance), [`weighted_variance_frequency`](#weighted_variance_frequency), [`weighted_variance_reliability`](#weighted_variance_reliability).
- **Typical values with less influence from extremes:** [`trimmed_mean`](#trimmed_mean), [`winsorized_mean`](#winsorized_mean), [`hodges_lehmann`](#hodges_lehmann), [`hodges_lehmann_shift`](#hodges_lehmann_shift).
- **Spread with less influence from extremes:** [`mad`](#mad), [`mad_normal`](#mad_normal), [`sn`](#sn), [`qn`](#qn).
- **Compare groups and paired changes:** [`mann_whitney`](#mann_whitney), [`wilcoxon`](#wilcoxon).
- **Tables of counts and odds:** [`fisher_exact`](#fisher_exact), [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio), [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval).
- **Association between paired measurements:** [`pearson`](#pearson), [`spearman`](#spearman), [`kendall_tau_b`](#kendall_tau_b), [`kendall_tau_b_merge`](#kendall_tau_b_merge), [`pearson_test`](#pearson_test), [`spearman_test`](#spearman_test).

### `sort_values`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

- **Call:** `sort_values(data: Sequence[float]) -> list[float]`. The `sort_values_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | zero or more finite value; fewer than 2^53 values. |

- **Result:** A new `list[float]` with the values from smallest to largest. Your list does not change.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.

- **Example:**

```python
import pyrmathstats as stats

print(stats.sort_values([3.0, 1.0, 2.0]))
```

The program prints:

```text
[1.0, 2.0, 3.0]
```

- **Method:** Check the input, then sort by the total order of floating-point values.

### `median`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

- **Call:** `median(data: Sequence[float]) -> float`. The `median_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.

- **Example:**

```python
import pyrmathstats as stats

print(stats.median([7.0, 1.0, 3.0, 100.0]))
```

The program prints:

```text
5.0
```

- **Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `rank`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

- **Call:** `rank(data: Sequence[float], method: int, order: Sequence[int], out: Sequence[float]) -> list[float]`. The `rank_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `method` | `int` | none | How equal values share rank: 0 average, 1 minimum, 2 maximum, 3 dense, 4 ordinal (ties by input position). | Integer from 0 to 4. |
  | `order` | `Sequence[int]` | none | Work space for the sorted positions. Its values do not matter. | At least as long as `data`. |
  | `out` | `Sequence[float]` | none | Work space with the length of the result. Its values do not matter. | At least as long as `data`. |

- **Result:** A new `list[float]` of ranks, in the order of `data`. The first rank is 1. Your lists do not change.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `order` or `out` is too short, or `method` is not from 0 to 4. Pass longer lists, for example `[0] * len(data)` and `[0.0] * len(data)`.

- **Example:**

```python
import pyrmathstats as stats

data = [10.0, 20.0, 20.0, 30.0]
print(stats.rank(data, 0, [0] * len(data), [0.0] * len(data)))
```

The program prints:

```text
[1.0, 2.5, 2.5, 4.0]
```

- **Method:** Sort input positions and assign ranks to each group of equal values.

### `quantile`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

- **Call:** `quantile(data: Sequence[float], p: float, kind: int) -> float`. The `quantile_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `p` | `float` | none | The fraction of the data that lies below the answer. 0.5 gives the median. | Finite, from 0 to 1. |
  | `kind` | `int` | none | The quantile rule, as a code: 0 is Hyndman-Fan type 1 and 8 is type 9. | Integer from 0 to 8. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `p` is not a finite number from 0 to 1. Pass `p` in the range 0 to 1.
  - `InvalidInputError` (also a `ValueError`): `kind` is not from 0 to 8. Pass a code from 0 to 8.

- **Example:**

```python
import pyrmathstats as stats

print(stats.quantile([4.0, 1.0, 3.0, 2.0, 10.0], 0.5, 6))
```

The program prints:

```text
3.0
```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `quantile_sorted`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

- **Call:** `quantile_sorted(sorted: Sequence[float], p: float, kind: int) -> float`. The `quantile_sorted_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sorted` | `Sequence[float]` | same as the data | The values, sorted from smallest to largest. | at least one finite value; fewer than 2^53 values. |
  | `p` | `float` | none | The fraction of the data that lies below the answer. 0.5 gives the median. | Finite, from 0 to 1. |
  | `kind` | `int` | none | The quantile rule, as a code: 0 is Hyndman-Fan type 1 and 8 is type 9. | Integer from 0 to 8. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `p` is not a finite number from 0 to 1. Pass `p` in the range 0 to 1.
  - `InvalidInputError` (also a `ValueError`): `kind` is not from 0 to 8. Pass a code from 0 to 8.
  - `InvalidInputError` (also a `ValueError`): `sorted` is not in increasing order. Sort the values first, for example with `sort_values`.

- **Example:**

```python
import pyrmathstats as stats

print(stats.quantile_sorted([1.0, 2.0, 3.0, 4.0, 10.0], 0.25, 6))
```

The program prints:

```text
2.0
```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `iqr`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

- **Call:** `iqr(data: Sequence[float], kind: int) -> float`. The `iqr_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `kind` | `int` | none | The quantile rule, as a code: 0 is Hyndman-Fan type 1 and 8 is type 9. | Integer from 0 to 8. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `kind` is not from 0 to 8. Pass a code from 0 to 8.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.iqr([4.0, 1.0, 3.0, 2.0, 10.0], 6))
```

The program prints:

```text
2.0
```

- **Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `weighted_quantile`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `weighted_quantile(data: Sequence[float], weights: Sequence[float], p: float) -> float`. The `weighted_quantile_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |
  | `p` | `float` | none | The fraction of the data that lies below the answer. 0.5 gives the median. | Finite, from 0 to 1. |

- **Result:** A `float`: one of the data values. A value with weight 0 is never chosen.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.
  - `InvalidInputError` (also a `ValueError`): `p` is not a finite number from 0 to 1. Pass `p` in the range 0 to 1.

- **Example:**

```python
import pyrmathstats as stats

data = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_quantile(data, weights, 0.5))
```

The program prints:

```text
3.0
```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_quantile_sorted`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `weighted_quantile_sorted(sorted: Sequence[float], weights: Sequence[float], p: float) -> float`. The `weighted_quantile_sorted_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sorted` | `Sequence[float]` | same as the data | The values, sorted from smallest to largest. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |
  | `p` | `float` | none | The fraction of the data that lies below the answer. 0.5 gives the median. | Finite, from 0 to 1. |

- **Result:** A `float`: one of the data values. A value with weight 0 is never chosen.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.
  - `InvalidInputError` (also a `ValueError`): `p` is not a finite number from 0 to 1. Pass `p` in the range 0 to 1.
  - `InvalidInputError` (also a `ValueError`): `sorted` is not in increasing order. Sort the values and their weights together first.

- **Example:**

```python
import pyrmathstats as stats

sorted = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_quantile_sorted(sorted, weights, 0.5))
```

The program prints:

```text
3.0
```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_median`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

- **Call:** `weighted_median(data: Sequence[float], weights: Sequence[float]) -> float`. The `weighted_median_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |

- **Result:** A `float`: one of the data values. A value with weight 0 is never chosen.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.

- **Example:**

```python
import pyrmathstats as stats

data = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_median(data, weights))
```

The program prints:

```text
3.0
```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### `mean`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

- **Call:** `mean(data: Sequence[float]) -> float`. The `mean_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite, for example because the sum is too large. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.mean([4.0, 1.0, 3.0, 2.0, 10.0]))
```

The program prints:

```text
4.0
```

- **Method:** Sum with rounding compensation and correct the mean in a second pass.

### `variance`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

- **Call:** `variance(data: Sequence[float], bias: int) -> float`. The `variance_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value (at least 2 with `Bias.CORRECTED`); fewer than 2^53 values. |
  | `bias` | `int (`Bias`)` | none | `Bias.BIASED` (0) describes the data you give. `Bias.CORRECTED` (1) adjusts for a sample taken from a larger population. | 0 or 1. |

- **Result:** A `float` in the unit of the data, squared. Equal values give 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.variance([4.0, 1.0, 3.0, 2.0, 10.0], stats.Bias.CORRECTED))
```

The program prints:

```text
12.5
```

- **Method:** Use corrected two-pass squared distances from the mean.

### `skewness`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

- **Call:** `skewness(data: Sequence[float], bias: int) -> float`. The `skewness_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value (at least 3 with `Bias.CORRECTED`); fewer than 2^53 values. |
  | `bias` | `int (`Bias`)` | none | `Bias.BIASED` (0) describes the data you give. `Bias.CORRECTED` (1) adjusts for a sample taken from a larger population. | 0 or 1. |

- **Result:** A `float` without a unit. A positive value means a longer tail on the high side.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `NoValueError` (also a `ArithmeticError`): The data have no spread (all values equal), or the result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.skewness([4.0, 1.0, 3.0, 2.0, 10.0], stats.Bias.CORRECTED))
```

The program prints:

```text
1.697056274847714
```

- **Method:** Use scaled third and second moments, with the selected bias adjustment.

### `kurtosis`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

- **Call:** `kurtosis(data: Sequence[float], bias: int) -> float`. The `kurtosis_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value (at least 4 with `Bias.CORRECTED`); fewer than 2^53 values. |
  | `bias` | `int (`Bias`)` | none | `Bias.BIASED` (0) describes the data you give. `Bias.CORRECTED` (1) adjusts for a sample taken from a larger population. | 0 or 1. |

- **Result:** A `float` without a unit: the excess kurtosis. A normal distribution has the value 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `NoValueError` (also a `ArithmeticError`): The data have no spread (all values equal), or the result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.kurtosis([4.0, 1.0, 3.0, 2.0, 10.0], stats.Bias.CORRECTED))
```

The program prints:

```text
3.1519999999999992
```

- **Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `weighted_mean`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

- **Call:** `weighted_mean(data: Sequence[float], weights: Sequence[float]) -> float`. The `weighted_mean_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_mean(data, weights))
```

The program prints:

```text
2.8333333333333335
```

- **Method:** Use compensated weighted sums and a second correction pass.

### `weighted_variance`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

- **Call:** `weighted_variance(data: Sequence[float], weights: Sequence[float]) -> float`. The `weighted_variance_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |

- **Result:** A `float` in the unit of the data, squared.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_variance(data, weights))
```

The program prints:

```text
1.1388888888888888
```

- **Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `weighted_variance_frequency`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

- **Call:** `weighted_variance_frequency(data: Sequence[float], weights: Sequence[float]) -> float`. The `weighted_variance_frequency_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |

- **Result:** A `float` in the unit of the data, squared.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite, or the weights add up to 1 or less. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_variance_frequency(data, weights))
```

The program prints:

```text
1.3666666666666667
```

- **Method:** Divide weighted squared distances by the total weight minus one.

### `weighted_variance_reliability`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

- **Call:** `weighted_variance_reliability(data: Sequence[float], weights: Sequence[float]) -> float`. The `weighted_variance_reliability_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `weights` | `Sequence[float]` | none | One weight for each data value. A bigger weight gives that value more influence. | Same length as `data`; each weight finite and not negative; the sum is more than 0. |

- **Result:** A `float` in the unit of the data, squared.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): A weight is negative or not finite, the lengths differ, or the weights add up to 0. Correct the weights.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite, for example when only one weight is more than 0. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [1.0, 2.0, 3.0, 4.0]
weights = [1.0, 1.0, 2.0, 2.0]
print(stats.weighted_variance_reliability(data, weights))
```

The program prints:

```text
1.5769230769230769
```

- **Method:** Adjust the weighted variance denominator using the sum of squared weights.

### `trimmed_mean`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

- **Call:** `trimmed_mean(data: Sequence[float], proportion: float) -> float`. The `trimmed_mean_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `proportion` | `float` | none | The fraction of values to cut from each end. | Finite; at least 0 and below 0.5. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `proportion` is outside its limits. Pass a number from 0 up to, but not including, 0.5.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.trimmed_mean([4.0, 1.0, 3.0, 2.0, 10.0], 0.2))
```

The program prints:

```text
3.0
```

- **Method:** Sort and remove the chosen count at each end before averaging.

### `winsorized_mean`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

- **Call:** `winsorized_mean(data: Sequence[float], proportion: float) -> float`. The `winsorized_mean_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `proportion` | `float` | none | The fraction of values to cut from each end. | Finite; at least 0 and below 0.5. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `proportion` is outside its limits. Pass a number from 0 up to, but not including, 0.5.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

print(stats.winsorized_mean([4.0, 1.0, 3.0, 2.0, 10.0], 0.2))
```

The program prints:

```text
3.0
```

- **Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `hodges_lehmann`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

- **Call:** `hodges_lehmann(data: Sequence[float], scratch: Sequence[float]) -> float`. The `hodges_lehmann_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least n * (n + 1) / 2 values, where n is the length of `data`. |

- **Result:** A `float` in the unit of the data.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.

- **Example:**

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0, 10.0]
print(stats.hodges_lehmann(data, [0.0] * 15))
```

The program prints:

```text
3.0
```

- **Method:** Build all pair midpoints in scratch and take their median.

### `hodges_lehmann_shift`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

- **Call:** `hodges_lehmann_shift(x: Sequence[float], y: Sequence[float], scratch: Sequence[float]) -> float`. The `hodges_lehmann_shift_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | same as the data | The first sample. | At least one finite value. |
  | `y` | `Sequence[float]` | same as the data | The second sample. | At least one finite value. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least len(x) * len(y) values. |

- **Result:** A `float` in the unit of the data: the typical difference x minus y. A positive value puts `x` above `y`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): A difference is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.hodges_lehmann_shift(x, y, [0.0] * 20))
```

The program prints:

```text
-0.7999999999999998
```

- **Method:** Form all cross-sample differences and take their median.

### `mad`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

- **Call:** `mad(data: Sequence[float], scratch: Sequence[float]) -> float`. The `mad_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least n values. |

- **Result:** A `float` in the unit of the data. It is never negative.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0, 10.0]
print(stats.mad(data, [0.0] * 5))
```

The program prints:

```text
1.0
```

- **Method:** Take the median of absolute distances from the sample median.

### `mad_normal`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

- **Call:** `mad_normal(data: Sequence[float], scratch: Sequence[float]) -> float`. The `mad_normal_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least n values. |

- **Result:** A `float` in the unit of the data. It is never negative.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0, 10.0]
print(stats.mad_normal(data, [0.0] * 5))
```

The program prints:

```text
1.4826022185056018
```

- **Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `sn`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

- **Call:** `sn(data: Sequence[float], scratch: Sequence[float]) -> float`. The `sn_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least two finite value; fewer than 2^53 values. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least 2 * n values. |

- **Result:** A `float` in the unit of the data. It is never negative. The function makes no small-sample correction.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0, 10.0]
print(stats.sn(data, [0.0] * 10))
```

The program prints:

```text
2.385197106246417
```

- **Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `qn`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

- **Call:** `qn(data: Sequence[float], scratch: Sequence[float]) -> float`. The `qn_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least two finite value; fewer than 2^53 values. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least n * (n - 1) / 2 values. |

- **Result:** A `float` in the unit of the data. It is never negative. The function makes no small-sample correction.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): The result is not finite. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0, 10.0]
print(stats.qn(data, [0.0] * 10))
```

The program prints:

```text
2.219144465985076
```

- **Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### `mann_whitney`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

- **Call:** `mann_whitney(x: Sequence[float], y: Sequence[float], alternative: int, method: int, continuity: int, scratch: Sequence[float]) -> TestResult`. The `mann_whitney_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | same as the data | The first sample. | At least one finite value. |
  | `y` | `Sequence[float]` | same as the data | The second sample. | At least one finite value. |
  | `alternative` | `int (`Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2). | 0, 1 or 2. |
  | `method` | `int (`Method`)` | none | `Method.EXACT` (0) counts the possible rank outcomes. `Method.ASYMPTOTIC` (1) uses a normal approximation. | 0 or 1. |
  | `continuity` | `int` | none | 1 applies the half-step correction to the normal approximation. 0 omits it. The exact method ignores it. | 0 or 1. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least len(x) + len(y) values. The exact method also needs about len(x) * len(y) / 2 + 1. |

- **Result:** A `TestResult`. `statistic` is the U value of `x`, without a unit. `p_value` is from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `InvalidInputError` (also a `ValueError`): The exact method gets tied values or samples that are too large. Use `Method.ASYMPTOTIC`.
  - `NoValueError` (also a `ArithmeticError`): The normal approximation has a rank variance of 0. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
result = stats.mann_whitney(x, y, stats.Alternative.TWO_SIDED, stats.Method.EXACT, 0, [0.0] * 30)
print(result)
```

The program prints:

```text
TestResult(statistic=9.0, p_value=0.9047619047619048)
```

- **Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `wilcoxon`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

- **Call:** `wilcoxon(data: Sequence[float], zero: int, alternative: int, method: int, continuity: int, scratch: Sequence[float]) -> TestResult`. The `wilcoxon_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `data` | `Sequence[float]` | same as the data | The values to describe. | at least one finite value; fewer than 2^53 values. |
  | `zero` | `int` | none | How to treat a difference of 0: 0 drops it, 1 ranks it and then omits it (Pratt), 2 shares its rank between both signs. | 0, 1 or 2. |
  | `alternative` | `int (`Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2). | 0, 1 or 2. |
  | `method` | `int (`Method`)` | none | `Method.EXACT` (0) counts the possible rank outcomes. `Method.ASYMPTOTIC` (1) uses a normal approximation. | 0 or 1. |
  | `continuity` | `int` | none | 1 applies the half-step correction to the normal approximation. 0 omits it. The exact method ignores it. | 0 or 1. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least n values. The exact method also needs about n * (n + 1) / 4 + 1. |

- **Result:** A `TestResult`. `statistic` is the sum of the ranks of the positive differences, without a unit. `p_value` is from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `InvalidInputError` (also a `ValueError`): The exact method gets zero differences that it must rank, tied absolute differences, or too many values. Use `Method.ASYMPTOTIC`.
  - `NoValueError` (also a `ArithmeticError`): All differences are 0 with `zero=0`, or the variance is 0. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

differences = [1.5, -0.4, 2.2, 3.1, -1.2, 0.7]
result = stats.wilcoxon(differences, 0, stats.Alternative.TWO_SIDED, stats.Method.EXACT, 0, [0.0] * 40)
print(result)
```

The program prints:

```text
TestResult(statistic=17.0, p_value=0.21875)
```

- **Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `fisher_exact`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

- **Call:** `fisher_exact(table: Sequence[Sequence[int]], alternative: int) -> TestResult`. The `fisher_exact_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `table` | `Sequence[Sequence[int]]` | counts | A table with two rows of two counts: `[[a, b], [c, d]]`. | Four integers; each from 0 to 2^64 - 1; the total is below 2^53. |
  | `alternative` | `int (`Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2). | 0, 1 or 2. |

- **Result:** A `TestResult`. `statistic` is the sample odds ratio, without a unit. It can be `inf` or `nan`. `p_value` is from 0 to 1.
- **Errors:**
  - `ValueError` (also a `ValueError`): The table does not have two rows of two integer counts in the range 0 to 2^64 - 1. Python checks this before the library runs. Pass `[[a, b], [c, d]]` with integer counts.
  - `InvalidInputError` (also a `ValueError`): The table total is too large. Use a table with a smaller total.

- **Example:**

```python
import pyrmathstats as stats

table = [[1, 9], [11, 3]]
print(stats.fisher_exact(table, stats.Alternative.TWO_SIDED))
```

The program prints:

```text
TestResult(statistic=0.030303030303030304, p_value=0.0027594561852200836)
```

- **Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `fisher_conditional_odds_ratio`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

- **Call:** `fisher_conditional_odds_ratio(table: Sequence[Sequence[int]]) -> float`. The `fisher_conditional_odds_ratio_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `table` | `Sequence[Sequence[int]]` | counts | A table with two rows of two counts: `[[a, b], [c, d]]`. | Four integers; each from 0 to 2^64 - 1; the total is below 2^53. |

- **Result:** A `float` without a unit. It can be 0, `inf` or `nan`.
- **Errors:**
  - `ValueError` (also a `ValueError`): The table does not have two rows of two integer counts in the range 0 to 2^64 - 1. Python checks this before the library runs. Pass `[[a, b], [c, d]]` with integer counts.
  - `InvalidInputError` (also a `ValueError`): The table total is too large. Use a table with a smaller total.

- **Example:**

```python
import pyrmathstats as stats

table = [[1, 9], [11, 3]]
print(stats.fisher_conditional_odds_ratio(table))
```

The program prints:

```text
0.037209084832381174
```

- **Method:** Search log odds until the conditional expected count equals the observed count.

### `fisher_odds_ratio_interval`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

- **Call:** `fisher_odds_ratio_interval(table: Sequence[Sequence[int]], confidence: float, alternative: int) -> Interval`. The `fisher_odds_ratio_interval_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `table` | `Sequence[Sequence[int]]` | counts | A table with two rows of two counts: `[[a, b], [c, d]]`. | Four integers; each from 0 to 2^64 - 1; the total is below 2^53. |
  | `confidence` | `float` | none | The confidence level, for example 0.95. | Finite, above 0 and below 1. |
  | `alternative` | `int (`Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2). | 0, 1 or 2. |

- **Result:** An `Interval` with the fields `lower` and `upper`, without a unit. `upper` can be `inf`.
- **Errors:**
  - `ValueError` (also a `ValueError`): The table does not have two rows of two integer counts in the range 0 to 2^64 - 1. Python checks this before the library runs. Pass `[[a, b], [c, d]]` with integer counts.
  - `InvalidInputError` (also a `ValueError`): The table total is too large. Use a table with a smaller total.
  - `InvalidInputError` (also a `ValueError`): `confidence` is not above 0 and below 1. Pass a level such as 0.95.

- **Example:**

```python
import pyrmathstats as stats

table = [[1, 9], [11, 3]]
print(stats.fisher_odds_ratio_interval(table, 0.95, stats.Alternative.TWO_SIDED))
```

The program prints:

```text
Interval(lower=0.0006360029488751072, upper=0.42586647569637376)
```

- **Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### `pearson`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

- **Call:** `pearson(x: Sequence[float], y: Sequence[float]) -> float`. The `pearson_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | own unit of x | The first measurements. | Finite; at least two values; same length as `y`. |
  | `y` | `Sequence[float]` | own unit of y | The paired measurements, in the same order as `x`. | Finite; same length as `x`. |

- **Result:** A `float` from -1 to 1, without a unit. A positive value means that the pairs rise together.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `x` and `y` have different lengths, or are too short. Pass paired lists of the same length.
  - `NoValueError` (also a `ArithmeticError`): `x` or `y` has the same value everywhere, so the coefficient has no value. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8, 5.0]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.pearson(x, y))
```

The program prints:

```text
0.9570823095291976
```

- **Method:** Use corrected sums of distances from the two means.

### `spearman`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

- **Call:** `spearman(x: Sequence[float], y: Sequence[float], scratch: Sequence[float]) -> float`. The `spearman_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | own unit of x | The first measurements. | Finite; at least two values; same length as `y`. |
  | `y` | `Sequence[float]` | own unit of y | The paired measurements, in the same order as `x`. | Finite; same length as `x`. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least 3 * n values. |

- **Result:** A `float` from -1 to 1, without a unit. A positive value means that the pairs rise together.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `x` and `y` have different lengths, or are too short. Pass paired lists of the same length.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): `x` or `y` has the same value everywhere, so the coefficient has no value. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8, 5.0]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.spearman(x, y, [0.0] * 15))
```

The program prints:

```text
1.0
```

- **Method:** Compute Pearson correlation of tie-averaged ranks.

### `kendall_tau_b`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

- **Call:** `kendall_tau_b(x: Sequence[float], y: Sequence[float]) -> float`. The `kendall_tau_b_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | own unit of x | The first measurements. | Finite; at least two values; same length as `y`. |
  | `y` | `Sequence[float]` | own unit of y | The paired measurements, in the same order as `x`. | Finite; same length as `x`. |

- **Result:** A `float` from -1 to 1, without a unit. A positive value means that the pairs rise together.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `x` and `y` have different lengths, or are too short. Pass paired lists of the same length.
  - `NoValueError` (also a `ArithmeticError`): `x` or `y` has the same value everywhere, so the coefficient has no value. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8, 5.0]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.kendall_tau_b(x, y))
```

The program prints:

```text
1.0
```

- **Method:** Compare every pair and adjust agreement counts for ties.

### `kendall_tau_b_merge`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

- **Call:** `kendall_tau_b_merge(x: Sequence[float], y: Sequence[float], scratch: Sequence[float]) -> float`. The `kendall_tau_b_merge_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | own unit of x | The first measurements. | Finite; at least two values; same length as `y`. |
  | `y` | `Sequence[float]` | own unit of y | The paired measurements, in the same order as `x`. | Finite; same length as `x`. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least 3 * n values. |

- **Result:** A `float` from -1 to 1, without a unit. A positive value means that the pairs rise together.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `x` and `y` have different lengths, or are too short. Pass paired lists of the same length.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): `x` or `y` has the same value everywhere, so the coefficient has no value. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8, 5.0]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.kendall_tau_b_merge(x, y, [0.0] * 15))
```

The program prints:

```text
1.0
```

- **Method:** Sort paired values and count reversed pairs with merge sorting.

### `pearson_test`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

- **Call:** `pearson_test(x: Sequence[float], y: Sequence[float], alternative: int) -> TestResult`. The `pearson_test_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | own unit of x | The first measurements. | Finite; at least three values; same length as `y`. |
  | `y` | `Sequence[float]` | own unit of y | The paired measurements, in the same order as `x`. | Finite; same length as `x`. |
  | `alternative` | `int (`Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2). | 0, 1 or 2. |

- **Result:** A `TestResult`. `statistic` is the coefficient, from -1 to 1. `p_value` is from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `x` and `y` have different lengths, or are too short. Pass paired lists of the same length.
  - `NoValueError` (also a `ArithmeticError`): `x` or `y` has the same value everywhere, so the coefficient has no value. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8, 5.0]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.pearson_test(x, y, stats.Alternative.TWO_SIDED))
```

The program prints:

```text
TestResult(statistic=0.9570823095291976, p_value=0.010604070897510047)
```

- **Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `spearman_test`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

- **Call:** `spearman_test(x: Sequence[float], y: Sequence[float], alternative: int, scratch: Sequence[float]) -> TestResult`. The `spearman_test_f32` form takes the same arguments and rounds the inputs to 32-bit floats first.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `Sequence[float]` | own unit of x | The first measurements. | Finite; at least three values; same length as `y`. |
  | `y` | `Sequence[float]` | own unit of y | The paired measurements, in the same order as `x`. | Finite; same length as `x`. |
  | `alternative` | `int (`Alternative`)` | none | The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2). | 0, 1 or 2. |
  | `scratch` | `Sequence[float]` | none | Work space. The function copies it and never shows it to you. The values in it do not matter. | At least 3 * n values. |

- **Result:** A `TestResult`. `statistic` is the coefficient, from -1 to 1. `p_value` is from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): A data list is empty, is too long, or holds NaN or an infinite value. Remove or replace the bad values.
  - `InvalidInputError` (also a `ValueError`): `x` and `y` have different lengths, or are too short. Pass paired lists of the same length.
  - `InvalidInputError` (also a `ValueError`): `scratch` is shorter than the limit in the table. Pass a longer list, for example `[0.0] * 100`.
  - `NoValueError` (also a `ArithmeticError`): `x` or `y` has the same value everywhere, so the coefficient has no value. Check the data. The input is valid, but the answer has no finite value.

- **Example:**

```python
import pyrmathstats as stats

x = [1.1, 2.3, 3.2, 4.8, 5.0]
y = [0.9, 2.0, 3.9, 4.4, 6.0]
print(stats.spearman_test(x, y, stats.Alternative.TWO_SIDED, [0.0] * 15))
```

The program prints:

```text
TestResult(statistic=1.0, p_value=0.0)
```

- **Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

## Errors

A failed call raises a subclass of `StatsError`. Each class is also a built-in class, so `except ValueError` works too.

- `InvalidInputError` (also a `ValueError`): an input or an option is not valid.
- `NoValueError` (also an `ArithmeticError`): the input is valid, but the answer has no value.
- `NullPointerError` (also a `ValueError`): a required pointer is null.
- `PanicError` (also an `ArithmeticError`): the library caught an internal failure.
- `UnknownError` (also an `ArithmeticError`): the error kind is not known.

`LibraryNotFoundError` is raised at import time when the native library is missing.

An error has the attributes `status`, `kind`, `kind_name`, `name` (the argument), `reason` and `position`. Some errors also have `expected`, `found`, `index`, `expected_value` and `found_value`.

```python
import pyrmathstats as stats

try:
    stats.mean([1.0, float("nan")])
except stats.InvalidInputError as error:
    print(type(error).__name__, error.kind_name)
    print("argument:", error.name)
    print("reason:", error.reason)
    print("status:", error.status)
    print("position:", error.position)
    print("is a ValueError:", isinstance(error, ValueError))
```

The program prints:

```text
InvalidInputError invalid_input
argument: data
reason: every value must be finite (no NaN, no infinity)
status: 257
position: 0
is a ValueError: True
```

A table argument of the Fisher functions that has the wrong shape raises the built-in `ValueError`.

## Number types

- Data values are Python `float`. Every number result is a Python `float`.
- A Fisher table holds integers from 0 to 2^64 - 1.
- Option codes are `int`. The `IntEnum` classes `Alternative`, `Bias` and `Method` are accepted.
- A function that sorts or ranks returns a new `list[float]`.

## Accuracy

The validation report covers 25 functions, each with 64-bit and 32-bit floats.
The reference values are exact fractions or 60-digit high-precision values. A second calculation checks them.
The report measures each error in units of `eps * scale`. Here `eps` is the smallest step of the float type and `scale` is the size of the numbers in the test.
The largest error is 1.12 for 64-bit floats and 0.844 for 32-bit floats.
Read the [validation report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) for all numbers.

## Release notes

### Python 0.1.1 — 2026-12-10

- Released `pyrmathstats` on PyPI for Python programs.
- The package gives access to all 36 statistics functions with both number precisions.
- Invalid inputs produce errors with details that help you find the input to correct.

The [full change log](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md) lists every release of every language.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
