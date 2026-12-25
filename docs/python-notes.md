# pyrmathstats: notes for Python users

## Number types

Give `int` or `float` for data values and scalar arguments.
The functions without a suffix calculate in f64.
The functions with the suffix `_f32` round each input to f32.
Every numeric result is a Python `float`, also for an `_f32` function.
A `str` in place of a number raises `TypeError`.

```python
import pyrmathstats as stats

print(stats.mean([1, 2, 3]))
print(stats.mean([0.1, 0.2]))
print(stats.mean_f32([0.1, 0.2]))
```

The first line prints `2.0`.
The second line prints `0.15000000000000002`.
The third line prints `0.15000000596046448`, the f32 result as a Python `float`.

## Sequences and buffers

A data argument is a sequence of numbers, for example a `list` or a `tuple`.
The package copies each sequence and does not change it.
The compiled module reads a one-dimensional buffer of the right item type directly.
The buffer needs the item type `d` for f64 and `f` for f32.
The `ctypes` layer copies the values into a C array.
The package does not need NumPy.
The functions `sort_values` and `rank` return a new `list`.
All other functions return one `float` or one result object.

```python
import array

import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(stats.sort_values(data))
print(data)
print(stats.mean(array.array("d", data)))
```

The first line prints `[1.0, 2.0, 3.0, 4.0]`.
The second line prints the unchanged list `[4.0, 1.0, 3.0, 2.0]`.
The third line prints `2.5`.

## Scratch and output buffers

Some functions need a `scratch` argument, for example `mad`, `sn`, `qn` and `spearman`.
The function `rank` also needs `order` and `out`.
Give a sequence of the right length.
The length sets the room that the function has.
A `scratch` that is too short raises `InvalidInputError`.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(stats.mad(data, [0.0] * len(data)))
```

The program prints `1.0`.

## NaN and infinity

A NaN or an infinite value in the data raises `InvalidInputError`.
The message is `every value must be finite (no NaN, no infinity)`.
An f32 function also raises this error when a value is too large for f32.
A valid input can give a result that is not finite.
This case raises `NoValueError`.
Examples are a correlation of a constant input and a result above the largest value of the type.

```python
import math

import pyrmathstats as stats

try:
    stats.mean([1.0, math.nan])
except stats.InvalidInputError as error:
    print(error.kind_name, error.name)
try:
    stats.pearson([1.0, 1.0, 1.0], [1.0, 2.0, 3.0])
except stats.NoValueError as error:
    print(error.kind_name, error.reason)
```

The first line prints `invalid_input data`.
The second line prints `no_value zero variance`.

## Exceptions

All errors of the package are subclasses of `StatsError`.
Each class has a second base class from Python.
Each class has a C status number.

| Exception | Second base | Status | Kind name |
|---|---|---|---|
| `InvalidInputError` | `ValueError` | 1 | `invalid_input` |
| `NoValueError` | `ArithmeticError` | 2 | `no_value` |
| `NullPointerError` | `ValueError` | 3 | `null_pointer` |
| `PanicError` | `ArithmeticError` | 4 | `panic` |
| `UnknownError` | `ArithmeticError` | 5 | `unknown_error` |

The Rust error `InvalidInput` becomes `InvalidInputError`.
The Rust error `NoValue` becomes `NoValueError`.
The other classes come from the C library.
An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The `status` has the kind in its low 8 bits.
For an invalid argument it also holds the position of the argument.
`position` is the zero-based position of the parameter in the C function.
`position` is `None` when no parameter is meant.

```python
import pyrmathstats as stats

try:
    stats.quantile([4.0, 1.0, 3.0, 2.0], 2.0, 6)
except stats.InvalidInputError as error:
    print(error.status, error.name, error.position)
```

The program prints `769 p 2`.
An error that Python finds before the call is a plain `TypeError` or `ValueError`.
Such an error has no C fields.

## Arguments and options

Every argument is required, and no argument has a default value.
You can give an argument by position or by keyword.
A missing argument raises `TypeError`.
An option is an integer code that starts at zero.
`Alternative`, `Bias` and `Method` are `IntEnum` classes.
The quantile `kind` is 0 to 8 for the Hyndman-Fan types 1 to 9.

```python
import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(stats.quantile(data, p=0.75, kind=6))
print(stats.variance(data, stats.Bias.CORRECTED))
```

The first line prints `3.25`.
The second line prints `1.6666666666666667`.

## Results and tables

A test returns `TestResult(statistic, p_value)`.
An interval returns `Interval(lower, upper)`.
Both are frozen dataclasses.
A table for the Fisher exact test is two rows of two integer counts.
Each count must satisfy `0 <= count < 2**64`.
A table with another content raises `ValueError`.

```python
import pyrmathstats as stats

result = stats.fisher_exact([[1, 9], [11, 3]], stats.Alternative.TWO_SIDED)
print(f"{result.p_value:.6g}")
```

The program prints `0.00275946`.

## Threads and the GIL

The compiled module copies the input while it holds the GIL.
It then runs the calculation with the GIL released.
The `ctypes` layer also releases the GIL during the call into the C library.
The C library has no mutable global state, and each call has its own error detail.
Calls from separate threads give the same results as serial calls.
The test `python/tests/test_threads.py` runs eight threads and checks this.

## The layer in use

The package has two layers with the same names and the same exception classes.
The compiled pyo3 module `pyrmathstats._native_pyo3` is the first choice.
The package uses the `ctypes` layer when it cannot import the compiled module.
`pyrmathstats._native_pyo3` is `None` in that case.
The `ctypes` layer needs the C library.
Read [python-install.md](python-install.md) for `RICEMATH_STATS_LIB`.

```python
import pyrmathstats

print(pyrmathstats._native_pyo3 is not None)
```

The program prints `True` when the compiled module is in use.

## Differences from the Rust API

Python has all functions in one module.
Rust has them in modules such as `quantile`, `moments` and `scale`.
Rust functions are generic over `f32` and `f64`.
Python has a separate function with the suffix `_f32` for f32.
Rust takes `&mut [T]` for some data and changes it in place.
Python copies the data and does not change your sequence.
Rust takes enums for the options and a `bool` for `continuity`.
Python takes integer codes, with 0 for false and 1 for true.
A Rust function returns `Result<T, Error>`.
A Python function returns the value or raises an exception.

The source package holds the Rust sources and no built C library; the install builds the module, and the ctypes layer loads the C functions from the module file.
The wheels for free-threaded Python 3.14t use the feature `free-threaded` without `abi3`, and the module declares that it does not need the GIL.
The workflow `wheels.yml` names both artifacts `extra-...`, so the publish job does not take them.
