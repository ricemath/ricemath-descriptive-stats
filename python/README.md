# pyrmathstats

This package calculates descriptive statistics for Python users who work with data in science and engineering.
It gives sample quantiles (Hyndman-Fan types 1 to 9), moments, robust location and robust scale.
It also gives rank tests, the Fisher exact test and correlations.
The formulas come from the mathematical definitions, and exact or high-precision reference values check them.

## Install

```sh
pip install pyrmathstats
```

- Python 3.11 or later is required (`requires-python = ">=3.11"`).
- The wheel is one abi3 file for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and aarch64) and Windows (x64).
- The wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python-notes.md).

## Example

This example calculates a mean, a quantile, a median absolute deviation and a Fisher exact test.
It also shows the error for an invalid quantile code.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(f"mean: {stats.mean(data)}")
print(f"quantile: {stats.quantile(data, 0.75, 6)}")
print(f"mad: {stats.mad(data, [0.0] * len(data))}")
result = stats.fisher_exact([[1, 9], [11, 3]], stats.Alternative.TWO_SIDED)
print(f"fisher p_value: {result.p_value:.6g}")
try:
    stats.quantile(data, 0.75, 9)
except stats.InvalidInputError as error:
    print(f"error in argument {error.name}: {error.reason}")
```

The program prints these lines:

```text
mean: 2.5
quantile: 3.25
mad: 1.0
fisher p_value: 0.00275946
error in argument kind: is not a valid code
```

## What you can calculate

Each function has an `_f32` form that rounds its inputs to f32.

- Sorting and ranks: `sort_values`, `median`, `rank`.
- Quantiles: `quantile`, `quantile_sorted`, `iqr`, `weighted_quantile`, `weighted_quantile_sorted`, `weighted_median`.
- Moments: `mean`, `variance`, `skewness`, `kurtosis`.
- Weighted moments: `weighted_mean`, `weighted_variance`, `weighted_variance_frequency`, `weighted_variance_reliability`.
- Robust location: `trimmed_mean`, `winsorized_mean`, `hodges_lehmann`, `hodges_lehmann_shift`.
- Robust scale: `mad`, `mad_normal`, `sn`, `qn`.
- Tests: `mann_whitney`, `wilcoxon`, `fisher_exact`, `fisher_conditional_odds_ratio`, `fisher_odds_ratio_interval`, `pearson_test`, `spearman_test`.
- Correlations: `pearson`, `spearman`, `kendall_tau_b`, `kendall_tau_b_merge`.

A test returns `TestResult(statistic, p_value)`.
An interval returns `Interval(lower, upper)`.
The options are `Alternative`, `Bias` and `Method`.

## Errors and number types

A failed call raises a subclass of `StatsError`.

- `InvalidInputError` (also a `ValueError`): an input or an option is not valid.
- `NoValueError` (also an `ArithmeticError`): the input is valid, but the result has no value.
- `NullPointerError` (also a `ValueError`): a required pointer is null.
- `PanicError` (also an `ArithmeticError`): the library caught an internal panic.
- `UnknownError` (also an `ArithmeticError`): the error kind is not known.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
Data values are Python `float`, and every numeric result is a Python `float`.
A table for the Fisher exact test is two rows of two integer counts, each count in `0 <= count < 2**64`.
The functions copy their input sequences and do not change them.

## Accuracy

The validation report covers 25 functions, each at f64 and at f32.
The reference values are exact rationals or 60-digit mpmath values, with a second calculation as a check.
The report gives each error in units of `eps * scale`.
The largest error is 1.12 for f64 and 0.844 for f32.
Read the [validation report](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/validation-report.json) for all numbers.

## Rust core

The package calls the Rust crate `ricemath-descriptive-stats` (https://crates.io/crates/ricemath-descriptive-stats).
The [Python guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/python.md) describes the package in full.

## Licence

MIT OR Apache-2.0
