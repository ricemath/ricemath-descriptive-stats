# Python

## Install

```sh
pip install pyrmathstats
```

```python
import pyrmathstats
```

The package supports CPython 3.11 and later.
The wheels are for Linux (x86_64 and aarch64), macOS 11.0 and later (x86_64 and aarch64) and Windows (x64).
A wheel has no runtime dependency.

An installed wheel imports its own `pyrmathstats/_native_pyo3` module.
The `ctypes` layer searches for the library in this order:

1. `RICEMATH_STATS_LIB`.
2. `_lib/` next to `_native.py`.
3. `target/release/` of the repository.

### Build from source

You need Rust and maturin. On Linux, run these commands from the repository root.

```sh
cargo build --release -p ricemath-descriptive-stats-capi
mkdir -p python/pyrmathstats/_lib
cp target/release/libricemath_descriptive_stats_capi.so python/pyrmathstats/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
cd python
maturin build --release --out ../target/wheels
```

On macOS, copy `libricemath_descriptive_stats_capi.dylib`.
On Windows, copy `ricemath_descriptive_stats_capi.dll`.

## Status

The `pyrmathstats` package is in [python/](../python/). The PyPI
name is `pyrmathstats`. The wheel uses the compiled module `pyrmathstats._native_pyo3`
(pyo3, built by maturin as one abi3 wheel for CPython 3.11 and later per platform);
it also holds the `ctypes` layer and the C library in `pyrmathstats/_lib/`, which
`import pyrmathstats` uses only when the compiled module is absent. It exposes all 36 statistical functions, with
an unsuffixed binary64 function and a binary32 `_f32` twin: 72 public functions.
The package and its example use the Python standard library only. The test suite
uses pytest; the gate also checks Python code with ruff when available.

## Compiled module

`import pyrmathstats` takes its public names from `pyrmathstats._native_pyo3`, the pyo3
module of [python/pyo3/](../python/pyo3/).

## Why ctypes

The `ctypes` layer calls the existing C
ABI directly and is the fallback. Neither layer has statistical formulas of its
own: the same Rust core computes each result, with equal bits through both.

Call overhead, ctypes vs pyo3: a `ctypes` call converts each list into a C array
and fills an error detail struct in Python; a pyo3 call reads the buffer and
releases the GIL in compiled code. CALL_OVERHEAD_NOTE Explicit prototypes specify argument and result
types. Type stubs and runtime signatures describe the Python arguments.

## Setup

From the repository root, build the shared C library and run the example:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-descriptive-stats-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the local package importable. By default it loads the
repository's `target/release/libricemath_descriptive_stats_capi.so` on Linux,
`libricemath_descriptive_stats_capi.dylib` on macOS, or `ricemath_descriptive_stats_capi.dll` on Windows.
To use another build, set `RICEMATH_STATS_LIB` to the shared library path before
importing, while keeping the package on Python's import path:

```sh
PYTHONPATH=python RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" \
  python3 python/examples/example.py
```

Import fails with `LibraryNotFoundError` (an `OSError`) if the library cannot be
loaded; its message includes the configured path, the wheel path and the
repository default. `pyrmathstats.__version__` is read from the loaded C library.

## API

Import with `import pyrmathstats as stats`. Arguments follow the C signatures
with pointer lengths and scalar result pointers omitted. Every argument is
required; positional and keyword calls are supported. Python sequences are
copied into new C arrays, including data, weights, scratch, order and out.
Sorting and ranking return new lists; the caller's sequences do not change.
A table is two rows of two integer counts, each in `0 <= count < 2**64`.

Pass caller-sized sequences for `scratch`, and for rank's `order` and `out`.
Their contents are copied and their lengths set workspace capacity; scratch
results are not returned. Consult the [C API](c-api.md) and
[specifications](../spec/) for the required capacities, input ranges and
algorithm costs. For example, `stats.mad(data, [0.0] * len(data))` supplies
one scratch element per data value. `sort_values(data)` returns sorted data;
`rank(data, method, order, out)` returns the copied out buffer (including any
unused tail if it is longer than the sample).

Every numeric result is a Python `float`. `TestResult` and `Interval` are frozen
dataclasses: `TestResult(statistic, p_value)` and `Interval(lower, upper)`.
The `_f32` twins round numeric inputs to binary32 and widen binary32 results to
Python floats. Integer options, counts and indices keep their C types.
The table names every member of `__all__`; each C entry point has the same
suffix as its Python function.

| Python functions | C functions | Result |
|---|---|---|
| `pearson_test` / `pearson_test_f32` | `rm_stats_pearson_test` / `rm_stats_pearson_test_f32` | `TestResult` |
| `spearman_test` / `spearman_test_f32` | `rm_stats_spearman_test` / `rm_stats_spearman_test_f32` | `TestResult` |
| `pearson` / `pearson_f32` | `rm_stats_pearson` / `rm_stats_pearson_f32` | `float` |
| `spearman` / `spearman_f32` | `rm_stats_spearman` / `rm_stats_spearman_f32` | `float` |
| `kendall_tau_b` / `kendall_tau_b_f32` | `rm_stats_kendall_tau_b` / `rm_stats_kendall_tau_b_f32` | `float` |
| `kendall_tau_b_merge` / `kendall_tau_b_merge_f32` | `rm_stats_kendall_tau_b_merge` / `rm_stats_kendall_tau_b_merge_f32` | `float` |
| `fisher_exact` / `fisher_exact_f32` | `rm_stats_fisher_exact` / `rm_stats_fisher_exact_f32` | `TestResult` |
| `fisher_conditional_odds_ratio` / `fisher_conditional_odds_ratio_f32` | `rm_stats_fisher_conditional_odds_ratio` / `rm_stats_fisher_conditional_odds_ratio_f32` | `float` |
| `fisher_odds_ratio_interval` / `fisher_odds_ratio_interval_f32` | `rm_stats_fisher_odds_ratio_interval` / `rm_stats_fisher_odds_ratio_interval_f32` | `Interval` |
| `mann_whitney` / `mann_whitney_f32` | `rm_stats_mann_whitney` / `rm_stats_mann_whitney_f32` | `TestResult` |
| `mean` / `mean_f32` | `rm_stats_mean` / `rm_stats_mean_f32` | `float` |
| `variance` / `variance_f32` | `rm_stats_variance` / `rm_stats_variance_f32` | `float` |
| `skewness` / `skewness_f32` | `rm_stats_skewness` / `rm_stats_skewness_f32` | `float` |
| `kurtosis` / `kurtosis_f32` | `rm_stats_kurtosis` / `rm_stats_kurtosis_f32` | `float` |
| `weighted_mean` / `weighted_mean_f32` | `rm_stats_weighted_mean` / `rm_stats_weighted_mean_f32` | `float` |
| `weighted_variance` / `weighted_variance_f32` | `rm_stats_weighted_variance` / `rm_stats_weighted_variance_f32` | `float` |
| `weighted_variance_frequency` / `weighted_variance_frequency_f32` | `rm_stats_weighted_variance_frequency` / `rm_stats_weighted_variance_frequency_f32` | `float` |
| `weighted_variance_reliability` / `weighted_variance_reliability_f32` | `rm_stats_weighted_variance_reliability` / `rm_stats_weighted_variance_reliability_f32` | `float` |
| `sort_values` / `sort_values_f32` | `rm_stats_sort_values` / `rm_stats_sort_values_f32` | `list[float]` |
| `median` / `median_f32` | `rm_stats_median` / `rm_stats_median_f32` | `float` |
| `rank` / `rank_f32` | `rm_stats_rank` / `rm_stats_rank_f32` | `list[float]` |
| `trimmed_mean` / `trimmed_mean_f32` | `rm_stats_trimmed_mean` / `rm_stats_trimmed_mean_f32` | `float` |
| `winsorized_mean` / `winsorized_mean_f32` | `rm_stats_winsorized_mean` / `rm_stats_winsorized_mean_f32` | `float` |
| `hodges_lehmann` / `hodges_lehmann_f32` | `rm_stats_hodges_lehmann` / `rm_stats_hodges_lehmann_f32` | `float` |
| `hodges_lehmann_shift` / `hodges_lehmann_shift_f32` | `rm_stats_hodges_lehmann_shift` / `rm_stats_hodges_lehmann_shift_f32` | `float` |
| `quantile` / `quantile_f32` | `rm_stats_quantile` / `rm_stats_quantile_f32` | `float` |
| `quantile_sorted` / `quantile_sorted_f32` | `rm_stats_quantile_sorted` / `rm_stats_quantile_sorted_f32` | `float` |
| `iqr` / `iqr_f32` | `rm_stats_iqr` / `rm_stats_iqr_f32` | `float` |
| `weighted_quantile` / `weighted_quantile_f32` | `rm_stats_weighted_quantile` / `rm_stats_weighted_quantile_f32` | `float` |
| `weighted_quantile_sorted` / `weighted_quantile_sorted_f32` | `rm_stats_weighted_quantile_sorted` / `rm_stats_weighted_quantile_sorted_f32` | `float` |
| `weighted_median` / `weighted_median_f32` | `rm_stats_weighted_median` / `rm_stats_weighted_median_f32` | `float` |
| `mad` / `mad_f32` | `rm_stats_mad` / `rm_stats_mad_f32` | `float` |
| `mad_normal` / `mad_normal_f32` | `rm_stats_mad_normal` / `rm_stats_mad_normal_f32` | `float` |
| `sn` / `sn_f32` | `rm_stats_sn` / `rm_stats_sn_f32` | `float` |
| `qn` / `qn_f32` | `rm_stats_qn` / `rm_stats_qn_f32` | `float` |
| `wilcoxon` / `wilcoxon_f32` | `rm_stats_wilcoxon` / `rm_stats_wilcoxon_f32` | `TestResult` |

Options use zero-based C codes:

| Argument | Codes or enum |
|---|---|
| `alternative` | `Alternative.TWO_SIDED` (0), `LESS` (1), `GREATER` (2) |
| `bias` | `Bias.BIASED` (0), `CORRECTED` (1) |
| test `method` | `Method.EXACT` (0), `ASYMPTOTIC` (1) |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` | 0 through 8 for Hyndman-Fan types 1 through 9 |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

Errors are raised as exceptions. All C errors derive from `StatsError`:

| Class | Additional base | C kind |
|---|---|---|
| `InvalidInputError` | `ValueError` | 1: invalid input or option |
| `NoValueError` | `ArithmeticError` | 2: valid input without a value |
| `NullPointerError` | `ValueError` | 3: null required pointer |
| `PanicError` | `ArithmeticError` | 4: caught internal panic |
| `UnknownError` | `ArithmeticError` | 5 or an unrecognized kind |

Each exception copies the call's `status` (full C code), `kind`, `kind_name`,
`name` (argument name, possibly empty), `reason` and `position`. `position` is
the zero-based **C** parameter position, counting pointer lengths separately;
it is `None` when no parameter is associated. Numeric fields `expected`,
`found`, `index`, `expected_value` and `found_value` exist only when their C
presence bits are set. Do not branch on explanation text. See the
[C error details](c-api.md#codes-and-details) for encoding and truncation rules.
Python signature binding and conversion can also raise ordinary `TypeError`,
`ValueError` or `OverflowError` before a C call; these have no C detail fields.

## Threads

The C library has no mutable global state or stored error state. Each Python
call creates its own C arrays, result and error detail struct. `ctypes.CDLL`
releases the Python lock (GIL) while the native call runs. Independent calls can
therefore run concurrently from a `ThreadPoolExecutor`; keep input sequences
stable while Python copies them. No caller buffer needs to be shared.

[test_threads.py](../python/tests/test_threads.py) uses eight workers to run
all replay arguments four times, in both precisions. It compares each result's
bits with a serial call, including NaNs and signed zeros, and each error's
class, status and name. The test asserts a runtime below 20 seconds.

## Equal bits

The Python layer performs no statistics. For the same representable inputs,
precision and options, it calls the same C and Rust implementation. The fixture
replay checks the Python results against Rust result bits and error codes and
names. Binary32 outputs are compared after widening to binary64, preserving
every finite value and signed zero; that Rust comparison permits NaN payloads
to differ. The thread test compares serial and concurrent bits exactly.
This is a claim about the shared Rust computation, not equivalence to other
Python statistics implementations or to decimal arithmetic. Exact quantile
jumps use the binary input probability as defined in [PLAN.md](../PLAN.md).

## Example

[example.py](../python/examples/example.py) computes the same five results and
one invalid-option error as [the C example](../capi/examples/example.c). It uses
`.6g` for the binary32 mean and `.15g` for binary64 values. Quantile kind 6
selects type 7; kind 9 raises `InvalidInputError` at C parameter position 3.

The output below is copied from a run. The gate's pytest step runs
[test_example.py](../python/tests/test_example.py), which compares the example
with this nonempty block and with the C document's example block. It also
checks that the API table names every member of `__all__`.

<!-- expected output of python/examples/example.py -->
```text
mean_f32: 2.5
quantile: 3.25
trimmed_mean: 2.5
mad: 1
fisher_exact: 0.0303030303030303 0.00275945618522008
error: code=1025 kind=1 name=invalid_input position=3 field=kind reason=is not a valid code
```
