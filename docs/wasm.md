# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: numbered module ABI | Implemented |
| 2: JavaScript wrapper | Pending |
| 3: gate replay and type checks | Pending |
| 4: wrapper guide and example | Pending |

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-stats-wasm`.
The module requires no imports. It exports linear memory and the functions below.
All addresses and counts are u32; status is i32. Argument and result slots are f64.

| Export | Arguments | Result |
|---|---|---|
| `rm_stats_wasm_args` | count | argument buffer address; zero above 16777216 |
| `rm_stats_wasm_call` | function | status; compute in f64 |
| `rm_stats_wasm_call_f32` | function | status; round float arguments to f32 |
| `rm_stats_wasm_result_ptr` | none | result buffer address |
| `rm_stats_wasm_result_len` | none | result slot count |
| `rm_stats_wasm_error_ptr` | none | error detail address |
| `rm_stats_wasm_function_count` | none | 36 |
| `rm_stats_wasm_function_name` | function | static NUL-terminated name address; zero if unknown |
| `rm_stats_wasm_status_name` | status | static NUL-terminated name address |
| `rm_stats_wasm_version` | none | static NUL-terminated version address |

Call order: allocate arguments, refresh the memory view, write argument slots, call a precision
entry point, then read status and results or detail. Refresh views after any call that can grow
memory. Buffers belong to the module and may be reallocated on the next allocation or call.
Calls on one instance are synchronous; consume the result before another call.
Failure clears the result list. Status zero clears the entire error record.

Inputs follow Rust parameter order, omitting scratch, order and output buffers.
A single slice consumes the remaining slots before trailing scalars.
For two slices, encode `length(first), first..., second..., trailing scalars...`.
Scalar options use the zero-based C codes in [the C API](c-api.md).
Scratch is allocated internally; a required workspace above 16777216 slots is rejected.
Each table count is a u64 bit pattern in an f64 slot, including small integers:
use a DataView or BigUint64Array to write bits, rather than numeric conversion.
The f32 call preserves table bits and length/option metadata.
Results are widened exactly to f64; records follow core field order.
Sorting returns sorted values; ranking returns ranks in input order.

Status is zero, the full C error code (including the C parameter position), or 100 (`bad_call`).
Wrong fixed counts, missing options, invalid slice lengths, unknown function numbers and
argument lists above 16777216 slots are bad calls. Invalid options are C invalid-input errors.
An empty statistical slice reaches core validation. A failed oversized allocation returns zero.

The error record is the C library's `RmStatsErrorDetail`, in little-endian memory:

| Offset | Field | Encoding |
|---|---|---|
| 0 | code | i32 |
| 4 | set | u32 presence bits |
| 8, 16, 24 | expected, found, index | u64 |
| 32, 40 | expected_value, found_value | f64 |
| 48 | field | 32 bytes, NUL-terminated UTF-8 |
| 80 | reason | 128 bytes, NUL-terminated UTF-8 |

Total size: 208 bytes, alignment: 8. Presence bits and truncation rules match the C API.
Integer fields use BigInt in the planned wrapper, preserving values wider than 53 bits.

| Number | Function | Argument list | Result list |
|---|---|---|---|
| 0 | `pearson_test` | length(x), x..., y..., alternative | statistic, p_value |
| 1 | `spearman_test` | length(x), x..., y..., alternative | statistic, p_value |
| 2 | `pearson` | length(x), x..., y... | value |
| 3 | `spearman` | length(x), x..., y... | value |
| 4 | `kendall_tau_b` | length(x), x..., y... | value |
| 5 | `kendall_tau_b_merge` | length(x), x..., y... | value |
| 6 | `fisher_exact` | table, alternative | statistic, p_value |
| 7 | `fisher_conditional_odds_ratio` | table | value |
| 8 | `fisher_odds_ratio_interval` | table, confidence, alternative | lower, upper |
| 9 | `mann_whitney` | length(x), x..., y..., alternative, method, continuity | statistic, p_value |
| 10 | `mean` | data... | value |
| 11 | `variance` | data..., bias | value |
| 12 | `skewness` | data..., bias | value |
| 13 | `kurtosis` | data..., bias | value |
| 14 | `weighted_mean` | length(data), data..., weights... | value |
| 15 | `weighted_variance` | length(data), data..., weights... | value |
| 16 | `weighted_variance_frequency` | length(data), data..., weights... | value |
| 17 | `weighted_variance_reliability` | length(data), data..., weights... | value |
| 18 | `sort_values` | data... | sorted values... |
| 19 | `median` | data... | value |
| 20 | `rank` | data..., method | ranks... |
| 21 | `trimmed_mean` | data..., proportion | value |
| 22 | `winsorized_mean` | data..., proportion | value |
| 23 | `hodges_lehmann` | data... | value |
| 24 | `hodges_lehmann_shift` | length(x), x..., y... | value |
| 25 | `quantile` | data..., p, kind | value |
| 26 | `quantile_sorted` | sorted..., p, kind | value |
| 27 | `iqr` | data..., kind | value |
| 28 | `weighted_quantile` | length(data), data..., weights..., p | value |
| 29 | `weighted_quantile_sorted` | length(sorted), sorted..., weights..., p | value |
| 30 | `weighted_median` | length(data), data..., weights... | value |
| 31 | `mad` | data... | value |
| 32 | `mad_normal` | data... | value |
| 33 | `sn` | data... | value |
| 34 | `qn` | data... | value |
| 35 | `wilcoxon` | data..., zero, alternative, method, continuity | statistic, p_value |
