# C library

`ricemath-descriptive-stats-capi` is a thin C boundary over 36 Rust statistical functions,
with a `double` entry point and a `float` twin for each: 72 statistical entry
points plus 3 helpers, 75 exported functions. It has no statistical formulas of
its own. Successful numeric outputs preserve the bits of the corresponding Rust
result; the same input type and options select the same core computation.
The package is not published (`publish = false`).

## Build and link

From the repository root, build the release libraries:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
```

The header is [capi/include/ricemath_descriptive_stats.h](../capi/include/ricemath_descriptive_stats.h).
It supports C99 and C++11 (with `extern "C"` guards). Regenerate it after export
changes with `python3 -I tools/gen_capi.py`; check it without writing with
`python3 -I tools/gen_capi.py --check`.

On Linux, link the example with the static archive, including the system
libraries required by the Rust runtime:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm \
  -o target/capi-example-static
target/capi-example-static
```

Or link with the shared library and embed its directory in the runtime search path:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_descriptive_stats_capi \
  -Wl,-rpath,"$PWD/target/release" -o target/capi-example-shared
target/capi-example-shared
```

These commands use `target/release/libricemath_descriptive_stats_capi.so` for shared linking.
The gate builds and runs both variants and compares each output with the block
under Example. Set the runtime search path to your installed library directory
when distributing an application.

## Names, arguments and memory

Names start with `rm_stats_` followed by the Rust function name. The unsuffixed
name uses `double`; `_f32` uses `float` for data, scalar inputs, scratch and
numeric outputs. Integers keep their width: `uint64_t` for table counts,
`size_t` for lengths and index buffers, `int32_t` for option codes and booleans.
A 2 by 2 table is four `uint64_t` values in row order.

Slices become a pointer and an element count, with separate lengths for separate
slices. Required pointers must be non-null even for a zero length; use a valid
aligned pointer with length zero. Caller memory must be aligned, live and large
enough for every stated length or output type. Writable buffers must be distinct
from other buffers and inputs. The boundary checks nulls, but cannot validate
arbitrary addresses or a claimed capacity.

Outputs follow inputs (including scratch and lengths), then an optional
`RmStatsErrorDetail *detail`. Scalars are written through `out`. Tests write
`RmStatsTestResult { double statistic; double p_value; }`, or the `float` fields
of `RmStatsTestResultF32`. Intervals write `RmStatsInterval { double lower;
double upper; }`, or `RmStatsIntervalF32`. Sorting has no separate output.
The caller provides scratch; the library does not allocate sample buffers.
Mutable data and scratch may change during a call, including one that fails;
separate result outputs are written only on success.

Options are zero-based C codes, including quantile types:

| Argument | Codes |
|---|---|
| `bias` | 0 biased, 1 corrected |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` | 0 through 8 select Hyndman-Fan types 1 through 9 |
| `alternative` | 0 two-sided, 1 less, 2 greater |
| test `method` | 0 exact, 1 asymptotic |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

Input ranges, sorting effects and scratch requirements follow the corresponding
Rust function; see the [specifications](../spec/) and Rust API documentation
(`cargo doc --open -p ricemath-descriptive-stats`). In particular, finite data are required;
exact tests can reject ties or counts beyond the selected type's exact range.

## Codes and details

The 72 statistical entry points return an `int32_t` code. Zero (`RM_STATS_OK`)
means success. For an error, the low 8 bits are the kind; when associated with a
parameter at zero-based position `p` in the C signature, the code is
`kind + 256 * (p + 1)`. Thus `code / 256 - 1` recovers its position; -1 means no
parameter is associated. Count the pointer and length as separate parameters.
Always test the full code for success, and use `rm_stats_error_kind(code)` to
classify failures. `rm_stats_error_kind_name(code)` accepts the full code too.

| Kind | Constant | Name | Meaning |
|---|---|---|---|
| 0 | `RM_STATS_OK` | `ok` | Success |
| 1 | `RM_STATS_INVALID_INPUT` | `invalid_input` | Invalid core input or option |
| 2 | `RM_STATS_NO_VALUE` | `no_value` | Valid inputs without a value |
| 3 | `RM_STATS_NULL_POINTER` | `null_pointer` | Null required pointer |
| 4 | `RM_STATS_PANIC` | `panic` | Caught internal panic in a default-feature build |
| 5 | `RM_STATS_UNKNOWN_ERROR` | `unknown_error` | Unrecognized core error |

Null required pointers are checked before core validation. The default `std`
build catches unwinding internal panics; a build without `std` does not offer
that catch. Invalid memory access is outside the calling contract.

`detail` is caller-owned and may be null. On success it is cleared completely;
on failure the complete detail is written once, after computing the code.
Its layout is declared in the header:

| Field | Type | Meaning |
|---|---|---|
| `code` | `int32_t` | Same full code as the return value |
| `set` | `uint32_t` | Presence bits for numeric detail fields |
| `expected`, `found`, `index` | `uint64_t` | Counts or index, only when their presence bits are set |
| `expected_value`, `found_value` | `double` | Numeric values, only when their presence bits are set |
| `field` | `char[32]` | Null-terminated argument name, empty when absent |
| `reason` | `char[128]` | Null-terminated explanation |

The presence masks are `RM_STATS_DETAIL_EXPECTED` (1), `RM_STATS_DETAIL_FOUND`
(2), `RM_STATS_DETAIL_INDEX` (4), `RM_STATS_DETAIL_EXPECTED_VALUE` (8) and
`RM_STATS_DETAIL_FOUND_VALUE` (16). Unset numeric fields are zero. Only numeric
fields supplied by a core error have presence bits; the current text-only core
errors leave these bits unset. Text is truncated at a character boundary to fit,
including its null terminator. Do not depend on explanation text for branching.

There is no stored error state. Concurrent calls are independent when each
caller supplies distinct writable data, scratch, outputs and detail; read-only
inputs may be shared. Helper names and the version are static strings that the
caller must not modify or free.

## Function table

Each row names both precision entry points. Arguments below use the unsuffixed
C declaration; replace `double` with `float` for `_f32`, and use the `F32` output
structs. Every row returns a code and ends with `RmStatsErrorDetail *detail`,
omitted here. `out` is shown in the output column; the other arguments appear
in declaration order. Rust names are relative to `ricemath_descriptive_stats`.

| C function (`double` / `float`) | Arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_stats_pearson_test` / `rm_stats_pearson_test_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `int32_t alternative` | `RmStatsTestResult *out`; Pearson correlation and p-value, both unitless. | `correlation::pearson_test` |
| `rm_stats_spearman_test` / `rm_stats_spearman_test_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `int32_t alternative`, `double *scratch`, `size_t scratch_len` | `RmStatsTestResult *out`; Spearman correlation and p-value, both unitless. | `correlation::spearman_test` |
| `rm_stats_pearson` / `rm_stats_pearson_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len` | `double *out`; Pearson correlation, unitless. | `correlation::pearson` |
| `rm_stats_spearman` / `rm_stats_spearman_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Spearman rank correlation, unitless. | `correlation::spearman` |
| `rm_stats_kendall_tau_b` / `rm_stats_kendall_tau_b_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len` | `double *out`; Kendall tau-b, unitless. | `correlation::kendall_tau_b` |
| `rm_stats_kendall_tau_b_merge` / `rm_stats_kendall_tau_b_merge_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Kendall tau-b by merge counting, unitless. | `correlation::kendall_tau_b_merge` |
| `rm_stats_fisher_exact` / `rm_stats_fisher_exact_f32` | `const uint64_t *table`, `int32_t alternative` | `RmStatsTestResult *out`; Fisher exact test of a 2 by 2 table: odds ratio and p-value. | `fisher::fisher_exact` |
| `rm_stats_fisher_conditional_odds_ratio` / `rm_stats_fisher_conditional_odds_ratio_f32` | `const uint64_t *table` | `double *out`; Conditional odds ratio of a 2 by 2 table, unitless. | `fisher::fisher_conditional_odds_ratio` |
| `rm_stats_fisher_odds_ratio_interval` / `rm_stats_fisher_odds_ratio_interval_f32` | `const uint64_t *table`, `double confidence`, `int32_t alternative` | `RmStatsInterval *out`; Odds ratio interval of a 2 by 2 table, unitless. | `fisher::fisher_odds_ratio_interval` |
| `rm_stats_mann_whitney` / `rm_stats_mann_whitney_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `int32_t alternative`, `int32_t method`, `int32_t continuity`, `double *scratch`, `size_t scratch_len` | `RmStatsTestResult *out`; Mann-Whitney U statistic and p-value. | `mann_whitney::mann_whitney` |
| `rm_stats_mean` / `rm_stats_mean_f32` | `const double *data`, `size_t data_len` | `double *out`; Arithmetic mean, in the unit of the data. | `moments::mean` |
| `rm_stats_variance` / `rm_stats_variance_f32` | `const double *data`, `size_t data_len`, `int32_t bias` | `double *out`; Variance, in the squared unit of the data. | `moments::variance` |
| `rm_stats_skewness` / `rm_stats_skewness_f32` | `const double *data`, `size_t data_len`, `int32_t bias` | `double *out`; Skewness, unitless. | `moments::skewness` |
| `rm_stats_kurtosis` / `rm_stats_kurtosis_f32` | `const double *data`, `size_t data_len`, `int32_t bias` | `double *out`; Excess kurtosis, unitless. | `moments::kurtosis` |
| `rm_stats_weighted_mean` / `rm_stats_weighted_mean_f32` | `const double *data`, `size_t data_len`, `const double *weights`, `size_t weights_len` | `double *out`; Weighted mean, in the unit of the data. | `moments::weighted_mean` |
| `rm_stats_weighted_variance` / `rm_stats_weighted_variance_f32` | `const double *data`, `size_t data_len`, `const double *weights`, `size_t weights_len` | `double *out`; Weighted variance, in the squared unit of the data. | `moments::weighted_variance` |
| `rm_stats_weighted_variance_frequency` / `rm_stats_weighted_variance_frequency_f32` | `const double *data`, `size_t data_len`, `const double *weights`, `size_t weights_len` | `double *out`; Frequency-weighted variance, in the squared unit of the data. | `moments::weighted_variance_frequency` |
| `rm_stats_weighted_variance_reliability` / `rm_stats_weighted_variance_reliability_f32` | `const double *data`, `size_t data_len`, `const double *weights`, `size_t weights_len` | `double *out`; Reliability-weighted variance, in the squared unit of the data. | `moments::weighted_variance_reliability` |
| `rm_stats_sort_values` / `rm_stats_sort_values_f32` | `double *data`, `size_t data_len` | `data in place`; Sort the values in place, ascending. | `order::sort_values` |
| `rm_stats_median` / `rm_stats_median_f32` | `double *data`, `size_t data_len` | `double *out`; Median, in the unit of the data; sorts the data in place. | `order::median` |
| `rm_stats_rank` / `rm_stats_rank_f32` | `const double *data`, `size_t data_len`, `int32_t method`, `size_t *order`, `size_t order_len`, `size_t out_len` | `double *out`; Ranks of the data; the order buffer and the output both hold one value per datum. | `order::rank` |
| `rm_stats_trimmed_mean` / `rm_stats_trimmed_mean_f32` | `double *data`, `size_t data_len`, `double proportion` | `double *out`; Trimmed mean, in the unit of the data; sorts the data in place. | `location::trimmed_mean` |
| `rm_stats_winsorized_mean` / `rm_stats_winsorized_mean_f32` | `double *data`, `size_t data_len`, `double proportion` | `double *out`; Winsorized mean, in the unit of the data; sorts the data in place. | `location::winsorized_mean` |
| `rm_stats_hodges_lehmann` / `rm_stats_hodges_lehmann_f32` | `const double *data`, `size_t data_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Hodges-Lehmann location, in the unit of the data. | `location::hodges_lehmann` |
| `rm_stats_hodges_lehmann_shift` / `rm_stats_hodges_lehmann_shift_f32` | `const double *x`, `size_t x_len`, `const double *y`, `size_t y_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Hodges-Lehmann shift of two samples, in the unit of the data. | `location::hodges_lehmann_shift` |
| `rm_stats_quantile` / `rm_stats_quantile_f32` | `double *data`, `size_t data_len`, `double p`, `int32_t kind` | `double *out`; Quantile, in the unit of the data; sorts the data in place. | `quantile::quantile` |
| `rm_stats_quantile_sorted` / `rm_stats_quantile_sorted_f32` | `const double *sorted`, `size_t sorted_len`, `double p`, `int32_t kind` | `double *out`; Quantile of sorted data, in the unit of the data. | `quantile::quantile_sorted` |
| `rm_stats_iqr` / `rm_stats_iqr_f32` | `double *data`, `size_t data_len`, `int32_t kind` | `double *out`; Interquartile range, in the unit of the data; sorts the data in place. | `quantile::iqr` |
| `rm_stats_weighted_quantile` / `rm_stats_weighted_quantile_f32` | `double *data`, `size_t data_len`, `double *weights`, `size_t weights_len`, `double p` | `double *out`; Weighted quantile, in the unit of the data; reorders both inputs. | `quantile::weighted_quantile` |
| `rm_stats_weighted_quantile_sorted` / `rm_stats_weighted_quantile_sorted_f32` | `const double *sorted`, `size_t sorted_len`, `const double *weights`, `size_t weights_len`, `double p` | `double *out`; Weighted quantile of sorted data, in the unit of the data. | `quantile::weighted_quantile_sorted` |
| `rm_stats_weighted_median` / `rm_stats_weighted_median_f32` | `double *data`, `size_t data_len`, `double *weights`, `size_t weights_len` | `double *out`; Weighted median, in the unit of the data; reorders both inputs. | `quantile::weighted_median` |
| `rm_stats_mad` / `rm_stats_mad_f32` | `double *data`, `size_t data_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Median absolute deviation, in the unit of the data; sorts the data in place. | `scale::mad` |
| `rm_stats_mad_normal` / `rm_stats_mad_normal_f32` | `double *data`, `size_t data_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Normal-consistent median absolute deviation, in the unit of the data; sorts the data in place. | `scale::mad_normal` |
| `rm_stats_sn` / `rm_stats_sn_f32` | `const double *data`, `size_t data_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Sn scale, in the unit of the data. | `scale::sn` |
| `rm_stats_qn` / `rm_stats_qn_f32` | `const double *data`, `size_t data_len`, `double *scratch`, `size_t scratch_len` | `double *out`; Qn scale, in the unit of the data. | `scale::qn` |
| `rm_stats_wilcoxon` / `rm_stats_wilcoxon_f32` | `const double *data`, `size_t data_len`, `int32_t zero`, `int32_t alternative`, `int32_t method`, `int32_t continuity`, `double *scratch`, `size_t scratch_len` | `RmStatsTestResult *out`; Wilcoxon signed-rank statistic and p-value. | `wilcoxon::wilcoxon` |

The three fixed helpers have no detail parameter:

| C function | Arguments | Return | Rust boundary helper |
|---|---|---|---|
| `rm_stats_error_kind` | `int32_t code` | `int32_t` low 8 bits | `ricemath_descriptive_stats_capi::rm_stats_error_kind` |
| `rm_stats_error_kind_name` | `int32_t code` | `const char *` kind name | `ricemath_descriptive_stats_capi::rm_stats_error_kind_name` |
| `rm_stats_version` | `void` | `const char *` package version | `ricemath_descriptive_stats_capi::rm_stats_version` |

## Example

[example.c](../capi/examples/example.c) makes five successful calls from different
modules and one failing call. Each successful call checks its code before reading
the output. The example uses `%.15g` for double results and `%.6g` for the float
result (promoted explicitly to `double` for `printf`). The failing quantile call
uses kind 9, outside the accepted 0 through 8 range; position 3 identifies `kind`.

The following output is copied from a run; the gate compares both link modes
with this block:

<!-- expected output of capi/examples/example.c -->
```text
mean_f32: 2.5
quantile: 3.25
trimmed_mean: 2.5
mad: 1
fisher_exact: 0.0303030303030303 0.00275945618522008
error: code=1025 kind=1 name=invalid_input position=3 field=kind reason=is not a valid code
```
