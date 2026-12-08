# pyrmathstats

pyrmathstats calculates descriptive statistics for engineers and scientists who write Python.
It gives Hyndman-Fan sample quantiles, moments, robust location and robust scale.
It also gives rank tests, the Fisher exact test and correlations.
The formulas come from the mathematical definitions, and exact or high-precision reference values check them.

## Install

```sh
pip install pyrmathstats
```

The package supports Python 3.11 and later (`requires-python = ">=3.11"`).
Each wheel is an abi3 wheel for CPython. The wheels are for these platforms:

- Linux: x86_64 and aarch64.
- macOS 11.0 and later: x86_64 and aarch64.
- Windows: x64.

A wheel has no runtime dependency.

## Example

This example calculates a mean, a sample variance, a median and an upper quartile.
It also shows the error for an invalid argument.
Quantile kind 6 selects Hyndman-Fan type 7.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print("mean:", stats.mean(data))
print("variance:", stats.variance(data, stats.Bias.CORRECTED))
print("median:", stats.median(data))
print("upper quartile:", stats.quantile(data, 0.75, 6))
try:
    stats.quantile(data, 1.5, 6)
except stats.InvalidInputError as error:
    print("invalid argument:", error.name)
```

The output is:

```text
mean: 2.5
variance: 1.6666666666666667
median: 2.5
upper quartile: 3.25
invalid argument: p
```

## What you can calculate

Each name below also has a binary32 twin with the suffix `_f32`.

- Order: `sort_values` (sorted copy), `median`, `rank` (five tie rules).
- Quantiles: `quantile` (Hyndman-Fan types 1 to 9), `quantile_sorted` (sorted data), `iqr` (interquartile range).
- Moments: `mean`, `variance`, `skewness`, `kurtosis` (excess kurtosis).
- Weighted means and variances: `weighted_mean`, `weighted_variance` (biased form), `weighted_variance_frequency` (frequency weights), `weighted_variance_reliability` (reliability weights).
- Weighted quantiles: `weighted_quantile`, `weighted_quantile_sorted` (sorted data), `weighted_median`.
- Robust location: `trimmed_mean`, `winsorized_mean`, `hodges_lehmann`, `hodges_lehmann_shift` (two samples).
- Robust scale: `mad` (raw), `mad_normal` (normal-consistent), `sn`, `qn`.
- Rank tests: `mann_whitney` (two samples), `wilcoxon` (signed rank).
- Tables of 2 by 2 counts: `fisher_exact`, `fisher_conditional_odds_ratio`, `fisher_odds_ratio_interval`.
- Correlations: `pearson`, `spearman`, `kendall_tau_b`, `kendall_tau_b_merge` (O(n log n)).
- Correlation tests: `pearson_test`, `spearman_test`.

Some functions need work buffers that you supply, for example `stats.mad(data, [0.0] * len(data))`.
The [Python document](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python.md) gives the arguments and option codes.

## Errors and number types

All errors from the calculation derive from `StatsError`:

| Class | Additional base | Cause |
|---|---|---|
| `InvalidInputError` | `ValueError` | Invalid input or option. |
| `NoValueError` | `ArithmeticError` | Valid input without a value. |
| `NullPointerError` | `ValueError` | Null required pointer. |
| `PanicError` | `ArithmeticError` | Caught internal panic. |
| `UnknownError` | `ArithmeticError` | Unknown error kind. |

Argument binding and conversion can also raise `TypeError`, `ValueError` or `OverflowError`.

Give data as Python sequences of `float` or `int` values.
A table is two rows of two integer counts, each in `0 <= count < 2**64`.
The functions copy your sequences and do not change them.
Each numeric result is a Python `float`.
`sort_values` and `rank` return lists of `float` values.
Some tests and intervals return a `TestResult` or an `Interval`.
The `_f32` functions round numeric inputs to binary32.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) records 2,670 f32 and 2,849 f64 value rows of the Rust core.
The largest recorded `|result - oracle| / (epsilon * scale)` is 0.844 for f32 and 1.12 for f64.
Scale and tolerance are specific to each reference value.
Thus these numbers are measured agreements, not universal error bounds.

## Rust core

The package calls the Rust crate [ricemath-descriptive-stats](https://crates.io/crates/ricemath-descriptive-stats).
It uses the compiled pyo3 module `pyrmathstats._native_pyo3`.
The wheel also holds a `ctypes` layer and the C library in `pyrmathstats/_lib/`.

## Licence

`MIT OR Apache-2.0`
