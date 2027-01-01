# ricemath-descriptive-stats, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

`ricemath-descriptive-stats-capi` is the C library of this project. It has 36 statistics functions. Each has a
`double` entry point and a `float` twin: 72 statistics entry points, plus 3 helper functions. It has no statistics
code of its own. A successful numeric result has the same bits as the result of the Rust function.

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
```

- Tools: Rust 1.85 or later, and a C compiler. The commands below use `cc` on Linux.
- Header: [ricemath_descriptive_stats.h](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/capi/include/ricemath_descriptive_stats.h). It supports C99.
  The header also works in C++11, because it has `extern "C"` guards.
- Include line: `#include "ricemath_descriptive_stats.h"`
- Library files: `target/release/libricemath_descriptive_stats_capi.a` (static) and
  `target/release/libricemath_descriptive_stats_capi.so` (shared).

Link a program with the static archive. The Rust runtime needs the system libraries `-ldl -lpthread -lm`:

```sh
cc -std=c99 -I capi/include my_program.c \
  target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm \
  -o my_program
```

Or link with the shared library and embed its directory in the runtime search path:

```sh
cc -std=c99 -I capi/include my_program.c \
  -L target/release -lricemath_descriptive_stats_capi \
  -Wl,-rpath,"$PWD/target/release" -o my_program
```

Set the runtime search path to your installed library directory when you give an application to other people.

The shared library names itself `lib<name>.so` (Linux SONAME) or `@rpath/lib<name>.dylib` (macOS install name), not the build folder. A program finds it through the rpath above or through a standard library folder.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-descriptive-stats/releases).
A release is made for each tag that starts with `v` or `c-v`.

- Archive name: `ricemath-descriptive-stats-capi-<version>-<target>.tar.gz`.
- On Windows the archive is `ricemath-descriptive-stats-capi-<version>-<target>.zip`.
- Each archive holds `include/ricemath_descriptive_stats.h`, the libraries in `lib/`, and the licence files.
- Targets: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`,
  `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`.

### Which archive to use

The normal archive is the baseline one. It is the first row and the one we recommend. It runs on every
processor of its target. The `x86-64-v3` and `x86-64-v4` archives are built for a fixed processor level.
They are built with `-C target-feature=-fma`, so that no fused multiply-add changes a result bit.

| Archive | Target | Level | Use |
| --- | --- | --- | --- |
| `ricemath-descriptive-stats-capi-<version>-<target>` | all 6 targets, with `aarch64-pc-windows-msvc` | baseline | Normal and recommended |
| `ricemath-descriptive-stats-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v3` | Linux x86-64 | x86-64-v3 | Processors with AVX2 |
| `ricemath-descriptive-stats-capi-<version>-x86_64-unknown-linux-gnu-x86-64-v4` | Linux x86-64 | x86-64-v4 | Processors with AVX-512 |
| `ricemath-descriptive-stats-capi-<version>-x86_64-pc-windows-msvc-x86-64-v3` | Windows x86-64 | x86-64-v3 | Processors with AVX2 |
| `ricemath-descriptive-stats-capi-<version>-x86_64-pc-windows-msvc-x86-64-v4` | Windows x86-64 | x86-64-v4 | Processors with AVX-512 |

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. It lists the levels
that the processor supports (for example `x86-64-v3 (supported, searched)`).
A program stops on a processor that is below the level of its archive. A v4 archive that was built on a
runner without AVX-512 is not run before release. The release text then has the line
`<target> <level>: built and not run`.

Each release has a file `SHA256SUMS.txt`. Download it with the archives. Then check the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

This program gets a result. Build it as the Install section shows.

```c
#include "ricemath_descriptive_stats.h"
#include <stdio.h>

int main(void)
{
    double data[] = {4.0, 1.0, 3.0, 2.0};
    double out = 0.0;
    RmStatsErrorDetail detail = {0};

    int32_t code = rm_stats_mean(data, 4, &out, &detail);
    if (code != RM_STATS_OK) {
        return 1;
    }
    printf("mean: %.15g\n", out);
    return 0;
}
```

The program prints:

```text
mean: 2.5
```

This program shows an error. The kind 9 is not a quantile rule, because the rules are 0 through 8.

```c
#include "ricemath_descriptive_stats.h"
#include <stdio.h>

int main(void)
{
    double data[] = {4.0, 1.0, 3.0, 2.0};
    double out = 0.0;
    RmStatsErrorDetail detail = {0};

    /* kind 9 is outside the codes 0 through 8 */
    int32_t code = rm_stats_quantile(data, 4, 0.75, 9, &out, &detail);
    if (code != RM_STATS_OK) {
        printf("kind=%s position=%d field=%s reason=%s\n", rm_stats_error_kind_name(code),
               (int)(code / 256 - 1), detail.field, detail.reason);
        return 0;
    }
    return 1;
}
```

The program prints:

```text
kind=invalid_input position=3 field=kind reason=is not a valid code
```

### A larger program

[example.c](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/capi/examples/example.c) makes five successful calls from different modules and one failing
call. It uses `%.15g` for double results and `%.6g` for the float result. The failing quantile call uses kind 9;
position 3 identifies `kind`. It is built with the static and the shared library, and each output is compared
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

## Functions

The 36 functions have the names `rm_stats_` followed by the name in the index. The unsuffixed name uses `double`.
The name with `_f32` uses `float` for data, scalar inputs, scratch and numeric outputs.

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
Rust function; see the [specifications](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/spec/) and Rust API documentation
(`cargo doc --open -p ricemath-descriptive-stats`). In particular, finite data are required;
exact tests can reject ties or counts beyond the selected type's exact range.

Rules for all functions:

- A data value must be finite, unless a section says so.
- A data slice must have fewer than 2^24 values for `f32` or 2^53 values for `f64`.
- Each section gives its own minimum length. The unit `U` of the data stays the unit of the result, unless the section says otherwise.
- Each section names its function without the prefix `rm_stats_`. The Call line gives the full C declaration.

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall, p_adjust, reject, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary, chi_square_independence, expected_counts, chi_square_gof, chi_square_gof_uniform, g_test_gof, g_test_independence, cramers_v, phi_coefficient, mcnemar, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, anova_one_way, anova_one_way_from_summary, kruskal_wallis

| Function | Double precision | Single precision |
|---|---|---|
| [`pearson_test`](#pearson_test) | `rm_stats_pearson_test` | `rm_stats_pearson_test_f32` |
| [`spearman_test`](#spearman_test) | `rm_stats_spearman_test` | `rm_stats_spearman_test_f32` |
| [`pearson`](#pearson) | `rm_stats_pearson` | `rm_stats_pearson_f32` |
| [`spearman`](#spearman) | `rm_stats_spearman` | `rm_stats_spearman_f32` |
| [`kendall_tau_b`](#kendall_tau_b) | `rm_stats_kendall_tau_b` | `rm_stats_kendall_tau_b_f32` |
| [`kendall_tau_b_merge`](#kendall_tau_b_merge) | `rm_stats_kendall_tau_b_merge` | `rm_stats_kendall_tau_b_merge_f32` |
| [`fisher_exact`](#fisher_exact) | `rm_stats_fisher_exact` | `rm_stats_fisher_exact_f32` |
| [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio) | `rm_stats_fisher_conditional_odds_ratio` | `rm_stats_fisher_conditional_odds_ratio_f32` |
| [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval) | `rm_stats_fisher_odds_ratio_interval` | `rm_stats_fisher_odds_ratio_interval_f32` |
| [`mann_whitney`](#mann_whitney) | `rm_stats_mann_whitney` | `rm_stats_mann_whitney_f32` |
| [`mean`](#mean) | `rm_stats_mean` | `rm_stats_mean_f32` |
| [`variance`](#variance) | `rm_stats_variance` | `rm_stats_variance_f32` |
| [`skewness`](#skewness) | `rm_stats_skewness` | `rm_stats_skewness_f32` |
| [`kurtosis`](#kurtosis) | `rm_stats_kurtosis` | `rm_stats_kurtosis_f32` |
| [`weighted_mean`](#weighted_mean) | `rm_stats_weighted_mean` | `rm_stats_weighted_mean_f32` |
| [`weighted_variance`](#weighted_variance) | `rm_stats_weighted_variance` | `rm_stats_weighted_variance_f32` |
| [`weighted_variance_frequency`](#weighted_variance_frequency) | `rm_stats_weighted_variance_frequency` | `rm_stats_weighted_variance_frequency_f32` |
| [`weighted_variance_reliability`](#weighted_variance_reliability) | `rm_stats_weighted_variance_reliability` | `rm_stats_weighted_variance_reliability_f32` |
| [`sort_values`](#sort_values) | `rm_stats_sort_values` | `rm_stats_sort_values_f32` |
| [`median`](#median) | `rm_stats_median` | `rm_stats_median_f32` |
| [`rank`](#rank) | `rm_stats_rank` | `rm_stats_rank_f32` |
| [`trimmed_mean`](#trimmed_mean) | `rm_stats_trimmed_mean` | `rm_stats_trimmed_mean_f32` |
| [`winsorized_mean`](#winsorized_mean) | `rm_stats_winsorized_mean` | `rm_stats_winsorized_mean_f32` |
| [`hodges_lehmann`](#hodges_lehmann) | `rm_stats_hodges_lehmann` | `rm_stats_hodges_lehmann_f32` |
| [`hodges_lehmann_shift`](#hodges_lehmann_shift) | `rm_stats_hodges_lehmann_shift` | `rm_stats_hodges_lehmann_shift_f32` |
| [`quantile`](#quantile) | `rm_stats_quantile` | `rm_stats_quantile_f32` |
| [`quantile_sorted`](#quantile_sorted) | `rm_stats_quantile_sorted` | `rm_stats_quantile_sorted_f32` |
| [`iqr`](#iqr) | `rm_stats_iqr` | `rm_stats_iqr_f32` |
| [`weighted_quantile`](#weighted_quantile) | `rm_stats_weighted_quantile` | `rm_stats_weighted_quantile_f32` |
| [`weighted_quantile_sorted`](#weighted_quantile_sorted) | `rm_stats_weighted_quantile_sorted` | `rm_stats_weighted_quantile_sorted_f32` |
| [`weighted_median`](#weighted_median) | `rm_stats_weighted_median` | `rm_stats_weighted_median_f32` |
| [`mad`](#mad) | `rm_stats_mad` | `rm_stats_mad_f32` |
| [`mad_normal`](#mad_normal) | `rm_stats_mad_normal` | `rm_stats_mad_normal_f32` |
| [`sn`](#sn) | `rm_stats_sn` | `rm_stats_sn_f32` |
| [`qn`](#qn) | `rm_stats_qn` | `rm_stats_qn_f32` |
| [`wilcoxon`](#wilcoxon) | `rm_stats_wilcoxon` | `rm_stats_wilcoxon_f32` |
| [`ratio_of_means`](#ratio_of_means) | `rm_stats_ratio_of_means` | `rm_stats_ratio_of_means_f32` |
| [`ratio_of_means_from_summary`](#ratio_of_means_from_summary) | `rm_stats_ratio_of_means_from_summary` | `rm_stats_ratio_of_means_from_summary_f32` |
| [`ratio_of_means_paired`](#ratio_of_means_paired) | `rm_stats_ratio_of_means_paired` | `rm_stats_ratio_of_means_paired_f32` |
| [`describe_sample`](#describe_sample) | `rm_stats_describe_sample` | `rm_stats_describe_sample_f32` |
| [`compare_two_groups`](#compare_two_groups) | `rm_stats_compare_two_groups` | `rm_stats_compare_two_groups_f32` |
| [`compare_paired`](#compare_paired) | `rm_stats_compare_paired` | `rm_stats_compare_paired_f32` |

### `sort_values`

- **In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

- **Call:** `int32_t rm_stats_sort_values(double *data, size_t data_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_sort_values_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; zero or more finite values, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. No value; it sorts `data` in place, with negative zero before positive zero.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_sort_values(data, 4, &detail);
  if (code == RM_STATS_OK) {
      for (size_t i = 0; i < 4; i++) {
          printf("%.15g ", data[i]);
      }
      printf("\n");
  }
  ```

  The program prints:

  ```text
  1 2 3 4 
  ```

- **Method:** Check the input, then sort by the total order of floating-point values.

### `median`

- **In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

- **Call:** `int32_t rm_stats_median(double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_median_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The median in U; it sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_median(data, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.5
  ```

- **Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `rank`

- **In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

- **Call:** `int32_t rm_stats_rank(const double *data, size_t data_len, int32_t method, size_t *order, size_t order_len, size_t out_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_rank_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `method` | `int32_t` | none | How equal values share ranks. 0 is average, 1 is min, 2 is max, 3 is dense, 4 is ordinal. | A number code. See Meaning. |
  | `order` | `size_t *` | none | Work space for the sorted positions. | Not null. The caller owns it. writable index storage, at least n elements; no unit. |
  | `order_len` | `size_t` | count | The number of elements that `order` holds. | Counts elements, not bytes. |
  | `out_len` | `size_t` | count | The number of elements that `out` holds. | At least the number of data values. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Either output buffer is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  size_t order[4] = {0};
  double out[4] = {0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_rank(data, 4, 0, order, 4, 4, out, &detail);
  if (code == RM_STATS_OK) {
      for (size_t i = 0; i < 4; i++) {
          printf("%.15g ", out[i]);
      }
      printf("\n");
  }
  ```

  The program prints:

  ```text
  4 1 3 2 
  ```

- **Method:** Sort input positions and assign ranks to each group of equal values.

### `quantile`

- **In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

- **Call:** `int32_t rm_stats_quantile(double *data, size_t data_len, double p, int32_t kind, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_quantile_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `p` | `double` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |
  | `kind` | `int32_t` | none | The quantile rule. 0 through 8 select Hyndman-Fan types 1 through 9. | A number code. See Meaning. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A quantile in U. It sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The probability is invalid. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_quantile(data, 4, 0.75, 6, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  3.25
  ```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `quantile_sorted`

- **In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

- **Call:** `int32_t rm_stats_quantile_sorted(const double *sorted, size_t sorted_len, double p, int32_t kind, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_quantile_sorted_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sorted` | `const double *` | unit of the data | The values, already in ascending order. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. Values must be in increasing order. |
  | `sorted_len` | `size_t` | count | The number of elements that `sorted` holds. | Counts elements, not bytes. |
  | `p` | `double` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |
  | `kind` | `int32_t` | none | The quantile rule. 0 through 8 select Hyndman-Fan types 1 through 9. | A number code. See Meaning. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A quantile in U. The input stays unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The probability is invalid. The input is not in increasing order. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double sorted[] = {1.0, 2.0, 3.0, 4.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_quantile_sorted(sorted, 4, 0.75, 6, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  3.25
  ```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `iqr`

- **In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

- **Call:** `int32_t rm_stats_iqr(double *data, size_t data_len, int32_t kind, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_iqr_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `kind` | `int32_t` | none | The quantile rule. 0 through 8 select Hyndman-Fan types 1 through 9. | A number code. See Meaning. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The interquartile range in U; it sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_iqr(data, 4, 6, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.5
  ```

- **Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `weighted_quantile`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `int32_t rm_stats_weighted_quantile(double *data, size_t data_len, double *weights, size_t weights_len, double p, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_quantile_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `weights` | `double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. The function may reorder it. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `p` | `double` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. A weight rule is broken. The probability is invalid. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_quantile(data, 4, weights, 4, 0.75, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  3
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_quantile_sorted`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `int32_t rm_stats_weighted_quantile_sorted(const double *sorted, size_t sorted_len, const double *weights, size_t weights_len, double p, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_quantile_sorted_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sorted` | `const double *` | unit of the data | The values, already in ascending order. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. Values must be in increasing order. |
  | `sorted_len` | `size_t` | count | The number of elements that `sorted` holds. | Counts elements, not bytes. |
  | `weights` | `const double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `p` | `double` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. A weight rule is broken. The probability is invalid. Values are not sorted. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double sorted[] = {1.0, 2.0, 3.0, 4.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_quantile_sorted(sorted, 4, weights, 4, 0.75, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  4
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_median`

- **In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

- **Call:** `int32_t rm_stats_weighted_median(double *data, size_t data_len, double *weights, size_t weights_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_median_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `weights` | `double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. The function may reorder it. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. A weight rule is broken. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_median(data, 4, weights, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### `mean`

- **In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

- **Call:** `int32_t rm_stats_mean(const double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_mean_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The arithmetic mean in U; data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_mean(data, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.5
  ```

- **Method:** Sum with rounding compensation and correct the mean in a second pass.

### `variance`

- **In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

- **Call:** `int32_t rm_stats_variance(const double *data, size_t data_len, int32_t bias, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_variance_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. With `Corrected`, at least 2 values are required. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `bias` | `int32_t` | none | 0 gives the biased form. 1 gives the corrected form. | A number code. See Meaning. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The variance in U squared; constant data give zero. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_variance(data, 4, 1, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.66666666666667
  ```

- **Method:** Use corrected two-pass squared distances from the mean.

### `skewness`

- **In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

- **Call:** `int32_t rm_stats_skewness(const double *data, size_t data_len, int32_t bias, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_skewness_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. With `Corrected`, at least 3 values are required. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `bias` | `int32_t` | none | 0 gives the biased form. 1 gives the corrected form. | A number code. See Meaning. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. Zero spread prevents this result. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_skewness(data, 4, 1, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  0
  ```

- **Method:** Use scaled third and second moments, with the selected bias adjustment.

### `kurtosis`

- **In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

- **Call:** `int32_t rm_stats_kurtosis(const double *data, size_t data_len, int32_t bias, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kurtosis_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. With `Corrected`, at least 4 values are required. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `bias` | `int32_t` | none | 0 gives the biased form. 1 gives the corrected form. | A number code. See Meaning. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. Zero spread prevents this result. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_kurtosis(data, 4, 1, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  -1.2
  ```

- **Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `weighted_mean`

- **In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

- **Call:** `int32_t rm_stats_weighted_mean(const double *data, size_t data_len, const double *weights, size_t weights_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_mean_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `weights` | `const double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The weighted mean in U. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_mean(data, 4, weights, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.16666666666667
  ```

- **Method:** Use compensated weighted sums and a second correction pass.

### `weighted_variance`

- **In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

- **Call:** `int32_t rm_stats_weighted_variance(const double *data, size_t data_len, const double *weights, size_t weights_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_variance_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `weights` | `const double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The weighted variance in U squared. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_variance(data, 4, weights, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.13888888888889
  ```

- **Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `weighted_variance_frequency`

- **In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

- **Call:** `int32_t rm_stats_weighted_variance_frequency(const double *data, size_t data_len, const double *weights, size_t weights_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_variance_frequency_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `weights` | `const double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The weighted variance in U squared. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_variance_frequency(data, 4, weights, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.36666666666667
  ```

- **Method:** Divide weighted squared distances by the total weight minus one.

### `weighted_variance_reliability`

- **In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

- **Call:** `int32_t rm_stats_weighted_variance_reliability(const double *data, size_t data_len, const double *weights, size_t weights_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_weighted_variance_reliability_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `weights` | `const double *` | none | One weight for each value. | Not null, even for a zero length. The caller owns it. unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |
  | `weights_len` | `size_t` | count | The number of elements that `weights` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The weighted variance in U squared. Data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double weights[] = {1.0, 2.0, 1.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_weighted_variance_reliability(data, 4, weights, 4, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.57692307692308
  ```

- **Method:** Adjust the weighted variance denominator using the sum of squared weights.

### `trimmed_mean`

- **In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

- **Call:** `int32_t rm_stats_trimmed_mean(double *data, size_t data_len, double proportion, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_trimmed_mean_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `proportion` | `double` | none | The share of values to treat at each end. | unit-free fraction to cut from each end; finite, at least 0 and below 0.5. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A mean in U; it sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The cut proportion is invalid. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_trimmed_mean(data, 4, 0.25, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.5
  ```

- **Method:** Sort and remove the chosen count at each end before averaging.

### `winsorized_mean`

- **In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

- **Call:** `int32_t rm_stats_winsorized_mean(double *data, size_t data_len, double proportion, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_winsorized_mean_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `proportion` | `double` | none | The share of values to treat at each end. | unit-free fraction to cut from each end; finite, at least 0 and below 0.5. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A mean in U; it sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The cut proportion is invalid. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_winsorized_mean(data, 4, 0.25, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.5
  ```

- **Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `hodges_lehmann`

- **In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

- **Call:** `int32_t rm_stats_hodges_lehmann(const double *data, size_t data_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_hodges_lehmann_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable storage in U; at least n * (n + 1) / 2 elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The pair count overflows or reaches the count limit in the rules for all functions, or scratch is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_hodges_lehmann(data, 4, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.5
  ```

- **Method:** Build all pair midpoints in scratch and take their median.

### `hodges_lehmann_shift`

- **In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

- **Call:** `int32_t rm_stats_hodges_lehmann_shift(const double *x, size_t x_len, const double *y, size_t y_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_hodges_lehmann_shift_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. nonempty finite samples in the same unit U, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. nonempty finite samples in the same unit U, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable storage in U; at least x.len() * y.len() elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The difference count overflows or reaches the count limit in the rules for all functions, a difference is nonfinite, or scratch is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_hodges_lehmann_shift(x, 5, y, 5, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  -0.5
  ```

- **Method:** Form all cross-sample differences and take their median.

### `mad`

- **In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

- **Call:** `int32_t rm_stats_mad(double *data, size_t data_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_mad_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable storage in U; at least n elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A nonnegative spread in U. It sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_mad(data, 4, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1
  ```

- **Method:** Take the median of absolute distances from the sample median.

### `mad_normal`

- **In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

- **Call:** `int32_t rm_stats_mad_normal(double *data, size_t data_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_mad_normal_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least one finite value, subject to the count limit in the rules for all functions. The function may reorder it. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable storage in U; at least n elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A nonnegative spread in U. It sorts `data` in place.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_mad_normal(data, 4, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.4826022185056
  ```

- **Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `sn`

- **In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

- **Call:** `int32_t rm_stats_sn(const double *data, size_t data_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_sn_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least two finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable storage in U; at least 2 * n elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_sn(data, 4, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1.19259855312321
  ```

- **Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `qn`

- **In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

- **Call:** `int32_t rm_stats_qn(const double *data, size_t data_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_qn_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. values in U; at least two finite value, subject to the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable storage in U; at least n * (n - 1) / 2 elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {4.0, 1.0, 3.0, 2.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_qn(data, 4, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  2.21914446598508
  ```

- **Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### `mann_whitney`

- **In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

- **Call:** `int32_t rm_stats_mann_whitney(const double *x, size_t x_len, const double *y, size_t y_len, int32_t alternative, int32_t method, int32_t continuity, double *scratch, size_t scratch_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_mann_whitney_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. nonempty finite independent samples in the same unit U, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. nonempty finite independent samples in the same unit U, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `alternative` | `int32_t` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `method` | `int32_t` | none | 0 uses the exact method. 1 uses the normal approximation. | A number code. See Meaning. |
  | `continuity` | `int32_t` | none | The half-step correction for an approximation. | A number code. See Meaning. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable work space for pooled values in U and unit-free counts; at least m + n elements, where m and n are the two sample lengths; Exact also needs floor(m * n / 2) + 1 elements. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `RmStatsTestResult *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged. Fields of `RmStatsTestResult`: `statistic` (`double`, the test statistic) and `p_value` (`double`, from 0 to 1, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double scratch[64] = {0.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_mann_whitney(x, 5, y, 5, 0, 0, 0, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.statistic, out.p_value);
  }
  ```

  The program prints:

  ```text
  12 1
  ```

- **Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `wilcoxon`

- **In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

- **Call:** `int32_t rm_stats_wilcoxon(const double *data, size_t data_len, int32_t zero, int32_t alternative, int32_t method, int32_t continuity, double *scratch, size_t scratch_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_wilcoxon_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | unit of the data | The values to describe. | Not null, even for a zero length. The caller owns it. finite paired differences in U, at least one, under the count limit in the rules for all functions. |
  | `data_len` | `size_t` | count | The number of elements that `data` holds. | Counts elements, not bytes. |
  | `zero` | `int32_t` | none | How to treat zero differences. 0 is Wilcox, 1 is Pratt, 2 is Zsplit. | A number code. See Meaning. |
  | `alternative` | `int32_t` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `method` | `int32_t` | none | 0 uses the exact method. 1 uses the normal approximation. | A number code. See Meaning. |
  | `continuity` | `int32_t` | none | The half-step correction for an approximation. | A number code. See Meaning. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable work space for magnitudes in U and unit-free counts; at least n elements; Exact also needs floor(r * (r + 1) / 4) + 1, where r excludes zeros for Wilcox only. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `RmStatsTestResult *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged. Fields of `RmStatsTestResult`: `statistic` (`double`, the test statistic) and `p_value` (`double`, from 0 to 1, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double data[] = {1.5, -2.25, 3.5, 4.0, -0.5, 5.25};
  double scratch[64] = {0.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_wilcoxon(data, 6, 1, 0, 0, 0, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.statistic, out.p_value);
  }
  ```

  The program prints:

  ```text
  17 0.21875
  ```

- **Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `fisher_exact`

- **In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

- **Call:** `int32_t rm_stats_fisher_exact(const uint64_t *table, int32_t alternative, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_fisher_exact_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `const uint64_t *` | none | A 2 by 2 table of counts, in row order. | Not null, even for a zero length. The caller owns it. [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow. |
  | `alternative` | `int32_t` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `out` | `RmStatsTestResult *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero. Fields of `RmStatsTestResult`: `statistic` (`double`, the test statistic) and `p_value` (`double`, from 0 to 1, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: The table total overflows or exceeds its permitted range. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  const uint64_t table[] = {1, 9, 11, 3};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_fisher_exact(table, 0, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.statistic, out.p_value);
  }
  ```

  The program prints:

  ```text
  0.0303030303030303 0.00275945618522008
  ```

- **Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `fisher_conditional_odds_ratio`

- **In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

- **Call:** `int32_t rm_stats_fisher_conditional_odds_ratio(const uint64_t *table, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_fisher_conditional_odds_ratio_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `const uint64_t *` | none | A 2 by 2 table of counts, in row order. | Not null, even for a zero length. The caller owns it. [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: The table total overflows or exceeds its permitted range. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  const uint64_t table[] = {1, 9, 11, 3};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_fisher_conditional_odds_ratio(table, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  0.0372090848323812
  ```

- **Method:** Search log odds until the conditional expected count equals the observed count.

### `fisher_odds_ratio_interval`

- **In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

- **Call:** `int32_t rm_stats_fisher_odds_ratio_interval(const uint64_t *table, double confidence, int32_t alternative, RmStatsInterval *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_fisher_odds_ratio_interval_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `const uint64_t *` | none | A 2 by 2 table of counts, in row order. | Not null, even for a zero length. The caller owns it. [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow. |
  | `confidence` | `double` | none | The confidence level of the interval. | unit-free confidence level; finite and strictly between 0 and 1. |
  | `alternative` | `int32_t` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `out` | `RmStatsInterval *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity). Fields of `RmStatsInterval`: `lower` and `upper` (`double`, both without a unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: The table total overflows or exceeds its permitted range. Confidence is invalid. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  const uint64_t table[] = {1, 9, 11, 3};
  RmStatsInterval out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_fisher_odds_ratio_interval(table, 0.95, 0, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.lower, out.upper);
  }
  ```

  The program prints:

  ```text
  0.000636002948875107 0.425866475696374
  ```

- **Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### `pearson`

- **In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

- **Call:** `int32_t rm_stats_pearson(const double *x, size_t x_len, const double *y, size_t y_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_pearson_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_pearson(x, 5, y, 5, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  0.961025241005573
  ```

- **Method:** Use corrected sums of distances from the two means.

### `spearman`

- **In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

- **Call:** `int32_t rm_stats_spearman(const double *x, size_t x_len, const double *y, size_t y_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_spearman_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_spearman(x, 5, y, 5, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1
  ```

- **Method:** Compute Pearson correlation of tie-averaged ranks.

### `kendall_tau_b`

- **In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

- **Call:** `int32_t rm_stats_kendall_tau_b(const double *x, size_t x_len, const double *y, size_t y_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kendall_tau_b_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit in the rules for all functions. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_kendall_tau_b(x, 5, y, 5, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1
  ```

- **Method:** Compare every pair and adjust agreement counts for ties.

### `kendall_tau_b_merge`

- **In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

- **Call:** `int32_t rm_stats_kendall_tau_b_merge(const double *x, size_t x_len, const double *y, size_t y_len, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kendall_tau_b_merge_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `double *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit in the rules for all functions. Scratch is too short or its size overflows. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double scratch[64] = {0.0};
  double out = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_kendall_tau_b_merge(x, 5, y, 5, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g\n", out);
  }
  ```

  The program prints:

  ```text
  1
  ```

- **Method:** Sort paired values and count reversed pairs with merge sorting.

### `pearson_test`

- **In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

- **Call:** `int32_t rm_stats_pearson_test(const double *x, size_t x_len, const double *y, size_t y_len, int32_t alternative, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_pearson_test_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `alternative` | `int32_t` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `out` | `RmStatsTestResult *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Fields of `RmStatsTestResult`: `statistic` (`double`, the test statistic) and `p_value` (`double`, from 0 to 1, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_pearson_test(x, 5, y, 5, 0, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.statistic, out.p_value);
  }
  ```

  The program prints:

  ```text
  0.961025241005573 0.00918234551224565
  ```

- **Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `spearman_test`

- **In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

- **Call:** `int32_t rm_stats_spearman_test(const double *x, size_t x_len, const double *y, size_t y_len, int32_t alternative, double *scratch, size_t scratch_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_spearman_test_f32`. It uses `float` for data, scalars, scratch and numeric results, and the `F32` result structs.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | unit of the data | The first sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `x_len` | `size_t` | count | The number of elements that `x` holds. | Counts elements, not bytes. |
  | `y` | `const double *` | unit of the data | The second sample. | Not null, even for a zero length. The caller owns it. paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `y_len` | `size_t` | count | The number of elements that `y` holds. | Counts elements, not bytes. |
  | `alternative` | `int32_t` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `scratch` | `double *` | unit of the data | Work space that the function may overwrite. | Not null. The caller owns it. The start values do not matter. writable work space, at least 3 * n elements; it holds copies in the input units and unit-free ranks or counts. |
  | `scratch_len` | `size_t` | count | The number of elements that `scratch` holds. | Counts elements, not bytes. |
  | `out` | `RmStatsTestResult *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Fields of `RmStatsTestResult`: `statistic` (`double`, the test statistic) and `p_value` (`double`, from 0 to 1, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
  double x[] = {1.25, 2.5, 4.75, 8.125, 9.0};
  double y[] = {1.0, 3.0, 6.0, 7.0, 10.0};
  double scratch[64] = {0.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_spearman_test(x, 5, y, 5, 0, scratch, 64, &out, &detail);
  if (code == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.statistic, out.p_value);
  }
  ```

  The program prints:

  ```text
  1 0
  ```

- **Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

The three helper functions have no `detail` parameter:

| C function | Arguments | Return |
|---|---|---|
| `rm_stats_error_kind` | `int32_t code` | `int32_t`: the low 8 bits, the kind |
| `rm_stats_error_kind_name` | `int32_t code` | `const char *`: the kind name. Do not modify or free it. |
| `rm_stats_version` | `void` | `const char *`: the package version. Do not modify or free it. |

### `linear_fit`

- **In plain words:** Draw the best straight line through paired points, with how sure the line is. Use this for a trend of `y` against `x`.

- **Call:** `int32_t rm_stats_linear_fit(const double *x, size_t x_len, const double *y, size_t y_len, RmStatsLineFit *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_linear_fit_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `out`, `detail`. `x`, `y`: values in X and Y; equal length, finite, at least 3 points. The result is in Y per X for the slope, and in Y for the intercept. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `LineFit` with the slope, intercept, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df` (`n - 2`).

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A common data rule is broken. The lengths differ. All `x` are equal. `y` is constant, so `r_squared` has no value. A result is not finite.

- **Example:**

  ```c
  double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  RmStatsLineFit out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_linear_fit(x, 6, y, 6, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", out.slope, out.intercept, out.r_squared);
  }
  ```

  The program prints:

  ```text
  2.02 -0.0199999999999987 0.9982106661075
  ```

### `linear_fit_weighted`

- **In plain words:** Fit the best straight line when some points count more than others. Use this when each point has its own reliability.

- **Call:** `int32_t rm_stats_linear_fit_weighted(const double *x, size_t x_len, const double *y, size_t y_len, const double *weights, size_t weights_len, RmStatsLineFit *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_linear_fit_weighted_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `weights`, `weights_len`, `out`, `detail`. `x`, `y`: values in X and Y; equal length, finite, at least 3 points. `weights`: unit-free, one per point; finite and not negative, with a positive sum and at least 3 positive values. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `LineFit`, as for [`linear_fit`](#linear_fit), with `df` equal to the number of positive weights minus 2.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A common data rule or a weight rule is broken. Fewer than 3 weights are positive. All `x` are equal. `y` is constant.

- **Example:**

  ```c
  double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  double w[] = {1.0, 1.0, 2.0, 2.0, 1.0, 1.0};
  RmStatsLineFit out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_linear_fit_weighted(x, 6, y, 6, w, 6, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.slope, out.intercept);
  }
  ```

  The program prints:

  ```text
  2.00833333333333 0.00833333333333286
  ```

### `linear_fit_origin`

- **In plain words:** Fit a straight line that must pass through the point (0, 0). Use this when zero input must give zero output.

- **Call:** `int32_t rm_stats_linear_fit_origin(const double *x, size_t x_len, const double *y, size_t y_len, RmStatsOriginFit *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_linear_fit_origin_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `out`, `detail`. `x`, `y`: values in X and Y; equal length, finite, at least 2 points. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. An `OriginFit` with `slope`, `slope_se`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df`.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A common data rule is broken. All `x` are zero. All `y` are zero. A result is not finite.

- **Example:**

  ```c
  double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  RmStatsOriginFit out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_linear_fit_origin(x, 6, y, 6, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.slope, out.r_squared);
  }
  ```

  The program prints:

  ```text
  2.01538461538462 0.999652571904093
  ```

### `linear_band`

- **In plain words:** Give the range around the line at one `x`. Use this to show where the line, or a new observation, is likely to fall.

- **Call:** `int32_t rm_stats_linear_band(const double *x, size_t x_len, const double *y, size_t y_len, double at, double level, RmStatsBand *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_linear_band_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `at`, `level`, `out`, `detail`. `x`, `y`: values in X and Y; equal length, finite, at least 3 points. `at`: the `x` where the band is wanted; finite. `level`: a probability above 0 and below 1, for example 0.95. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `Band` with `estimate`, `conf_lower`, `conf_upper`, `pred_lower` and `pred_upper`, in Y.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A data rule of the line is broken. `at` is not finite. `level` is outside (0, 1).

- **Example:**

  ```c
  double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  RmStatsBand out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_linear_band(x, 6, y, 6, 3.5, 0.95, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", out.estimate, out.conf_lower, out.conf_upper);
  }
  ```

  The program prints:

  ```text
  7.05 6.84723711816112 7.25276288183888
  ```

### `poly_fit`

- **In plain words:** Fit a curve of chosen degree through paired points. Use this for a curved trend.

- **Call:** `int32_t rm_stats_poly_fit(const double *x, size_t x_len, const double *y, size_t y_len, size_t degree, double center, double *work, size_t work_len, double *coef, size_t coef_len, double *se, size_t se_len, RmStatsFitSummary *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_poly_fit_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `degree`, `center`, `work`, `work_len`, `coef`, `coef_len`, `se`, `se_len`, `out`, `detail`. `x`, `y`: finite, equal length, more than `degree + 1` points. `degree`: the highest power. `center`: finite shift of `x`. `work`, `coef`, `se`: caller slices; `work` has at least `fit_work_len(n, degree + 1)` values and `coef` and `se` have at least `degree + 1`. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `FitSummary` with `r_squared`, `residual_sd` and `df`; `coef` and `se` hold the coefficients and their standard errors.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A common data rule is broken. Too few points. `center` is not finite. A slice is too short. The design is rank deficient. `y` is constant.

- **Example:**

  ```c
  double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  double work[64] = {0.0};
  double coef[3] = {0.0};
  double se[3] = {0.0};
  RmStatsFitSummary out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_poly_fit(x, 6, y, 6, 2, 0.0, work, 64, coef, 3, se, 3, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g %.15g\n", coef[0], coef[1], coef[2], out.r_squared);
  }
  ```

  The program prints:

  ```text
  0.229999999999999 1.8325 0.0267857142857142 0.998585108188799
  ```

### `multi_fit`

- **In plain words:** Fit several predictors at once. Use this when `y` depends on more than one measurement.

- **Call:** `int32_t rm_stats_multi_fit(const double *design, size_t design_len, size_t columns, const double *y, size_t y_len, double *work, size_t work_len, double *coef, size_t coef_len, double *se, size_t se_len, RmStatsFitSummary *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_multi_fit_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `design`, `design_len`, `columns`, `y`, `y_len`, `work`, `work_len`, `coef`, `coef_len`, `se`, `se_len`, `out`, `detail`. `design`: row-major matrix with `y.len()` rows and `columns` columns; finite. `columns`: at least 1. `y`: finite, more than `columns` values. `work`, `coef`, `se`: caller slices; `work` has at least `fit_work_len(n, columns)` values. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `FitSummary`; `coef` and `se` hold the coefficients and standard errors.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. The design size is not `n * columns`. A data rule is broken. A slice is too short. The design is rank deficient. `y` is constant.

- **Example:**

  ```c
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  double design[] = {1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.0, 1.0, 5.0, 1.0, 6.0};
  double work[64] = {0.0};
  double coef[2] = {0.0};
  double se[2] = {0.0};
  RmStatsFitSummary out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_multi_fit(design, 12, 2, y, 6, work, 64, coef, 2, se, 2, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", coef[0], coef[1], out.r_squared);
  }
  ```

  The program prints:

  ```text
  -0.0200000000000004 2.02 0.9982106661075
  ```

### `theil_sen`

- **In plain words:** Fit a line that outliers hardly move, with a range for the slope. Use this when some points may be wrong.

- **Call:** `int32_t rm_stats_theil_sen(const double *x, size_t x_len, const double *y, size_t y_len, double level, double *work, size_t work_len, RmStatsTheilSen *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_theil_sen_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `level`, `work`, `work_len`, `out`, `detail`. `x`, `y`: finite, equal length, at least 2 points. `level`: above 0 and below 1. `work`: at least `theil_sen_work_len(n)` values. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `TheilSen` with `slope`, `intercept`, `slope_lower` and `slope_upper`.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A common data rule is broken. All `x` are equal. `level` is outside (0, 1). `work` is too short. A slope is not finite.

- **Example:**

  ```c
  double x[] = {1.0, 2.0, 3.0, 4.0, 5.0, 6.0};
  double y[] = {2.1, 3.9, 6.2, 7.8, 10.1, 12.2};
  double work[64] = {0.0};
  RmStatsTheilSen out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_theil_sen(x, 6, y, 6, 0.9, work, 64, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.slope, out.intercept);
  }
  ```

  The program prints:

  ```text
  2.02 0.0399999999999991
  ```

### `histogram_counts`

- **In plain words:** Count how many values fall in each interval you choose. Use this to see how data spread over your own bins.

- **Call:** `int32_t rm_stats_histogram_counts(const double *data, size_t data_len, const double *edges, size_t edges_len, size_t *counts, size_t counts_len, size_t *inside, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_histogram_counts_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `edges`, `edges_len`, `counts`, `counts_len`, `inside`, `detail`. `data`: values in X; finite, not empty. `edges`: bin limits in X; finite, strictly increasing, at least 2. `counts`: work slice of `edges.len() - 1` whole numbers; the function overwrites it. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. The number of values inside the edges. `counts` holds one whole number per bin.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty or not finite. `edges` has fewer than 2 values or does not increase. `counts` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double edges[] = {0.0, 4.0, 8.0, 12.0};
  size_t counts[3] = {0};
  RmStatsErrorDetail detail = {0};
  size_t inside = 0;
  if (rm_stats_histogram_counts(d, 10, edges, 4, counts, 3, &inside, &detail) == RM_STATS_OK) {
      printf("%zu %zu %zu %zu\n", counts[0], counts[1], counts[2], inside);
  }
  ```

  The program prints:

  ```text
  3 3 4 10
  ```

### `histogram_density`

- **In plain words:** Turn bin counts into a density that adds up to 1. Use this to compare data with a density curve.

- **Call:** `int32_t rm_stats_histogram_density(const double *data, size_t data_len, const double *edges, size_t edges_len, size_t *counts, size_t counts_len, double *density, size_t density_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_histogram_density_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `edges`, `edges_len`, `counts`, `counts_len`, `density`, `density_len`, `detail`. `data`: values in X; finite, not empty. `edges`: bin limits in X; finite, strictly increasing. `counts`: work slice of `edges.len() - 1` whole numbers. `density`: output slice of `edges.len() - 1` values, in 1 per X. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `density` holds one value per bin.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. An input rule of `histogram_counts` is broken, `density` is too short, or no value lies inside the edges.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double edges[] = {0.0, 4.0, 8.0, 12.0};
  size_t counts[3] = {0};
  double dens[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_histogram_density(d, 10, edges, 4, counts, 3, dens, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", dens[0], dens[1], dens[2]);
  }
  ```

  The program prints:

  ```text
  0.075 0.075 0.1
  ```

### `histogram_equal_counts`

- **In plain words:** Count values in bins of equal width between two limits. Use this for a quick histogram of a known range.

- **Call:** `int32_t rm_stats_histogram_equal_counts(const double *data, size_t data_len, double lo, double hi, size_t bins, size_t *counts, size_t counts_len, size_t *inside, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_histogram_equal_counts_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `lo`, `hi`, `bins`, `counts`, `counts_len`, `inside`, `detail`. `data`: values in X; finite, not empty. `lo`, `hi`: limits in X; finite, `hi` above `lo`. `bins`: number of bins, at least 1. `counts`: work slice of at least `bins` whole numbers. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. The number of values inside `[lo, hi]`. `counts` holds one whole number per bin.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty or not finite. `lo` is not finite. `hi` is not above `lo`. `bins` is 0. `counts` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  size_t counts[3] = {0};
  RmStatsErrorDetail detail = {0};
  size_t inside = 0;
  if (rm_stats_histogram_equal_counts(d, 10, 0.0, 12.0, 3, counts, 3, &inside, &detail) == RM_STATS_OK) {
      printf("%zu %zu %zu %zu\n", counts[0], counts[1], counts[2], inside);
  }
  ```

  The program prints:

  ```text
  3 3 4 10
  ```

### `histogram_equal_density`

- **In plain words:** Turn counts in equal bins into a density that adds up to 1. Use this to plot a density from a known range.

- **Call:** `int32_t rm_stats_histogram_equal_density(const double *data, size_t data_len, double lo, double hi, size_t bins, size_t *counts, size_t counts_len, double *density, size_t density_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_histogram_equal_density_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `lo`, `hi`, `bins`, `counts`, `counts_len`, `density`, `density_len`, `detail`. `data`: values in X; finite, not empty. `lo`, `hi`: limits in X; finite, `hi` above `lo`. `bins`: number of bins, at least 1. `counts`: work slice of `bins` whole numbers. `density`: output slice of `bins` values. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `density` holds one value per bin.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. An input rule of `histogram_equal_counts` is broken, `density` is too short, or no value lies in `[lo, hi]`.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  size_t counts[3] = {0};
  double dens[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_histogram_equal_density(d, 10, 0.0, 12.0, 3, counts, 3, dens, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", dens[0], dens[1], dens[2]);
  }
  ```

  The program prints:

  ```text
  0.075 0.075 0.1
  ```

### `histogram_weighted`

- **In plain words:** Add up the weights of the values in each interval. Use this when every value stands for several observations.

- **Call:** `int32_t rm_stats_histogram_weighted(const double *data, size_t data_len, const double *weights, size_t weights_len, const double *edges, size_t edges_len, double *sums, size_t sums_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_histogram_weighted_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `weights`, `weights_len`, `edges`, `edges_len`, `sums`, `sums_len`, `out`, `detail`. `data`: values in X; finite, not empty. `weights`: finite, not negative, same length as `data`. `edges`: bin limits in X; finite, strictly increasing. `sums`: output slice of `edges.len() - 1` values, in the unit of the weights. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. The total weight inside the edges. `sums` holds one total per bin.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data`, `weights` or `edges` break an input rule, the lengths differ, or `sums` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double edges[] = {0.0, 4.0, 8.0, 12.0};
  double w[] = {1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0};
  double sums[3] = {0.0};
  double total = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_histogram_weighted(d, 10, w, 10, edges, 4, sums, 3, &total, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g %.15g\n", sums[0], sums[1], sums[2], total);
  }
  ```

  The program prints:

  ```text
  3 5 5 13
  ```

### `histogram_weighted_density`

- **In plain words:** Turn weighted bin totals into a density that adds up to 1. Use this for weighted data and a density plot.

- **Call:** `int32_t rm_stats_histogram_weighted_density(const double *data, size_t data_len, const double *weights, size_t weights_len, const double *edges, size_t edges_len, double *density, size_t density_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_histogram_weighted_density_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `weights`, `weights_len`, `edges`, `edges_len`, `density`, `density_len`, `detail`. `data`: values in X; finite, not empty. `weights`: finite, not negative, same length as `data`. `edges`: bin limits in X; finite, strictly increasing. `density`: output slice of `edges.len() - 1` values. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `density` holds one value per bin.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. An input rule of `histogram_weighted` is broken, or the weight inside the edges is 0.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double edges[] = {0.0, 4.0, 8.0, 12.0};
  double w[] = {1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0};
  double dens[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_histogram_weighted_density(d, 10, w, 10, edges, 4, dens, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", dens[0], dens[1], dens[2]);
  }
  ```

  The program prints:

  ```text
  0.0576923076923077 0.0961538461538462 0.0961538461538462
  ```

### `bin_width_sturges`

- **In plain words:** Suggest a bin width from the number of values. Use this for a first look at roughly normal data.

- **Call:** `int32_t rm_stats_bin_width_sturges(const double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_bin_width_sturges_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `out`, `detail`. `data`: values in X; finite, not empty. The result is in X. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A bin width in X.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty or not finite. All values are equal.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_bin_width_sturges(d, 10, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  2
  ```

### `bin_width_scott`

- **In plain words:** Suggest a bin width from the spread of the data. Use this for smooth, roughly normal data.

- **Call:** `int32_t rm_stats_bin_width_scott(const double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_bin_width_scott_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `out`, `detail`. `data`: values in X; finite, at least 2. The result is in X. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A bin width in X.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` has fewer than 2 values or is not finite. All values are equal.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_bin_width_scott(d, 10, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  5.14443431445181
  ```

### `bin_width_freedman_diaconis`

- **In plain words:** Suggest a bin width from the interquartile range. Use this when outliers may be present.

- **Call:** `int32_t rm_stats_bin_width_freedman_diaconis(double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_bin_width_freedman_diaconis_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `out`, `detail`. `data`: values in X; finite, at least 2; sorted in place. The result is in X. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A bin width in X.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` has fewer than 2 values or is not finite. The interquartile range is 0.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_bin_width_freedman_diaconis(d, 10, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  4.40950939193214
  ```

### `bandwidth_scott`

- **In plain words:** Choose how much to smooth a density estimate, by the rule of Scott. Use this as the default smoothing.

- **Call:** `int32_t rm_stats_bandwidth_scott(const double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_bandwidth_scott_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `out`, `detail`. `data`: values in X; finite, at least 2. The result is in X. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A bandwidth in X.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` has fewer than 2 values or is not finite. All values are equal.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_bandwidth_scott(d, 10, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  2.0032826684793
  ```

### `bandwidth_silverman`

- **In plain words:** Choose how much to smooth a density estimate, by the normal-reference rule. Use this for smooth, roughly normal data.

- **Call:** `int32_t rm_stats_bandwidth_silverman(const double *data, size_t data_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_bandwidth_silverman_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `out`, `detail`. `data`: values in X; finite, at least 2. The result is in X. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A bandwidth in X.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` has fewer than 2 values or is not finite. All values are equal.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_bandwidth_silverman(d, 10, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  2.12192476281316
  ```

### `kde_gaussian`

- **In plain words:** Estimate the density of the data at a point with a smooth bump on every value. Use this for a smooth density curve.

- **Call:** `int32_t rm_stats_kde_gaussian(const double *data, size_t data_len, double bandwidth, double at, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kde_gaussian_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `bandwidth`, `at`, `out`, `detail`. `data`: values in X; finite, not empty. `bandwidth`: in X; finite, above 0. `at`: the point in X; finite. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. The density at `at`, in 1 per X.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_kde_gaussian(d, 10, 1.5, 6.0, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.100332957697011
  ```

### `kde_gaussian_cdf`

- **In plain words:** Estimate the share of the data below a point, smoothed. Use this for a smooth cumulative curve.

- **Call:** `int32_t rm_stats_kde_gaussian_cdf(const double *data, size_t data_len, double bandwidth, double at, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kde_gaussian_cdf_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `bandwidth`, `at`, `out`, `detail`. `data`: values in X; finite, not empty. `bandwidth`: in X; finite, above 0. `at`: the point in X; finite. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A value in [0, 1].

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty or not finite. `bandwidth` is not above 0. `at` is not finite.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_kde_gaussian_cdf(d, 10, 1.5, 6.0, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.44324886841211
  ```

### `autocovariance_biased`

- **In plain words:** How a series moves with its own past, dividing by `n`. Use this for the usual autocovariance function.

- **Call:** `int32_t rm_stats_autocovariance_biased(const double *data, size_t data_len, size_t max_lag, double *out, size_t out_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_autocovariance_biased_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `max_lag`, `out`, `out_len`, `detail`. `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (values in X squared). A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double out[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_autocovariance_biased(d, 10, 2, out, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", out[0], out[1], out[2]);
  }
  ```

  The program prints:

  ```text
  9.0725 4.82725 4.1745
  ```

### `autocovariance_unbiased`

- **In plain words:** How a series moves with its own past, dividing by `n - k`. Use this for short lags when bias matters more than a positive semidefinite result.

- **Call:** `int32_t rm_stats_autocovariance_unbiased(const double *data, size_t data_len, size_t max_lag, double *out, size_t out_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_autocovariance_unbiased_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `max_lag`, `out`, `out_len`, `detail`. `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (values in X squared). A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double out[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_autocovariance_unbiased(d, 10, 2, out, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", out[0], out[1], out[2]);
  }
  ```

  The program prints:

  ```text
  9.0725 5.36361111111111 5.218125
  ```

### `autocorrelation_biased`

- **In plain words:** How strongly a series follows its own past, from -1 to 1. Use this for the usual autocorrelation function.

- **Call:** `int32_t rm_stats_autocorrelation_biased(const double *data, size_t data_len, size_t max_lag, double *out, size_t out_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_autocorrelation_biased_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `max_lag`, `out`, `out_len`, `detail`. `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (unit-free values). A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double out[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_autocorrelation_biased(d, 10, 2, out, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", out[0], out[1], out[2]);
  }
  ```

  The program prints:

  ```text
  1 0.532074951777349 0.460126756682282
  ```

### `autocorrelation_unbiased`

- **In plain words:** How strongly a series follows its own past, with divisor `n - k`. Use this when the lag is a large share of the length.

- **Call:** `int32_t rm_stats_autocorrelation_unbiased(const double *data, size_t data_len, size_t max_lag, double *out, size_t out_len, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_autocorrelation_unbiased_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `max_lag`, `out`, `out_len`, `detail`. `data`: the series in X; finite, not constant. `max_lag`: the largest lag; below the length of `data`. `out`: output slice of at least `max_lag + 1` elements (unit-free values). A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. `out[k]` holds the value at lag `k`, for `k` from 0 to `max_lag`.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty, not finite or constant. `max_lag` is not below the length. `out` is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double out[3] = {0.0};
  RmStatsErrorDetail detail = {0};
  if (rm_stats_autocorrelation_unbiased(d, 10, 2, out, 3, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g %.15g\n", out[0], out[1], out[2]);
  }
  ```

  The program prints:

  ```text
  1 0.591194390863721 0.575158445852852
  ```

### `ljung_box`

- **In plain words:** Test whether a series has autocorrelation at any of the first lags. Use this to check that residuals look like noise.

- **Call:** `int32_t rm_stats_ljung_box(const double *data, size_t data_len, size_t max_lag, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_ljung_box_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `max_lag`, `out`, `detail`. `data`: the series in X; finite, not constant. `max_lag`: the number of lags; at least 1 and below the length of `data`. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. The statistic `Q`; it has no unit.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `data` is empty, not finite or constant. `max_lag` is 0 or not below the length.

- **Example:** This example covers the group of series functions: `autocovariance_biased`, `autocorrelation_biased` and `ljung_box` use the same data and `max_lag`.

  ```c
  double series[] = {1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 6.0, 9.0};
  double acf[3] = {0.0};
  double q = 0.0;
  RmStatsErrorDetail detail = {0};
  int32_t c1 = rm_stats_autocorrelation_biased(series, 8, 2, acf, 3, &detail);
  int32_t c2 = rm_stats_ljung_box(series, 8, 2, &q, &detail);
  if (c1 == RM_STATS_OK && c2 == RM_STATS_OK) {
      printf("%.15g %.15g\n", acf[1], q);
  }
  ```

  The program prints:

  ```text
  0.335526315789474 3.64337901981353
  ```

### `kolmogorov_sf`

- **In plain words:** Find the tail probability of the Kolmogorov limit law.

- **Call:** `int32_t rm_stats_kolmogorov_sf(double x, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kolmogorov_sf_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `out`, `detail`. `x`: a unit-free finite number, 0 or more. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A unit-free probability in [0, 1]; accuracy near the type epsilon.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `x` is negative, NaN or infinite.

- **Example:**

  ```c
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_kolmogorov_sf(1.2, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.112249666670725
  ```

### `kuiper_sf`

- **In plain words:** Find the tail probability of the Kuiper limit law.

- **Call:** `int32_t rm_stats_kuiper_sf(double x, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kuiper_sf_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `out`, `detail`. `x`: a unit-free finite number, 0 or more. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A unit-free probability in [0, 1]; accuracy near the type epsilon.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `x` is negative, NaN or infinite.

- **Example:**

  ```c
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_kuiper_sf(1.2, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.534840635293514
  ```

### `kolmogorov_exact_sf`

- **In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

- **Call:** `int32_t rm_stats_kolmogorov_exact_sf(size_t n, double d, double *scratch, size_t scratch_len, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kolmogorov_exact_sf_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `n`, `d`, `scratch`, `scratch_len`, `out`, `detail`. `n`: the number of values, 1 or more. `d`: a unit-free statistic from 0 up; 1 or more gives 0. `scratch`: writable work space; 3 (2k - 1)^2 elements with k = floor(n d) + 1, at most `ks_one_sample_work_len(n)`. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A unit-free probability in [0, 1].

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `n` is 0, `d` is not finite or is negative, or scratch is too short.

- **Example:**

  ```c
  double scratch[256] = {0.0};
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_kolmogorov_exact_sf(10, 0.4, scratch, 256, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.0589892452000029
  ```

### `ks_one_sample`

- **In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

- **Call:** `int32_t rm_stats_ks_one_sample(double *cdf_values, size_t cdf_values_len, int32_t method, double *scratch, size_t scratch_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_ks_one_sample_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `cdf_values`, `cdf_values_len`, `method`, `scratch`, `scratch_len`, `out`, `detail`. `cdf_values`: model distribution function values from 0 to 1 (unit-free), any order; sorted in place. `method`: `Exact` or `Asymptotic`. `scratch`: writable work space, used by `Exact` only; see `ks_one_sample_work_len`. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `TestResult`: unit-free D and a p-value in [0, 1].

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A value is outside 0 to 1 or not finite, the slice is empty, or scratch is too short. The exact p-value has a small absolute error.

- **Example:**

  ```c
  double c[] = {0.1, 0.25, 0.4, 0.55, 0.7, 0.9};
  double scratch[128] = {0.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_ks_one_sample(c, 6, 0, scratch, 128, &out, &detail);
  if (code == RM_STATS_OK) { printf("%.15g %.15g\n", out.statistic, out.p_value); }
  ```

  The program prints:

  ```text
  0.133333333333333 0.99928
  ```

### `ks_two_sample`

- **In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

- **Call:** `int32_t rm_stats_ks_two_sample(const double *x, size_t x_len, const double *y, size_t y_len, int32_t method, double *scratch, size_t scratch_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_ks_two_sample_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `method`, `scratch`, `scratch_len`, `out`, `detail`. `x`, `y`: nonempty finite samples in the same unit. `method`: `Exact` or `Asymptotic`. `scratch`: m + n elements; `Exact` also n + 1. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `TestResult`: unit-free D and a p-value in [0, 1]. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A data rule is broken or scratch is too short. `Exact` rejects pooled ties and C(m + n, m) above 2^(precision bits - 2).

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double y[] = {1.5, 2.5, 4.5, 6.5, 8.5, 11.0};
  double scratch[128] = {0.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_ks_two_sample(d, 10, y, 6, 0, scratch, 128, &out, &detail);
  if (code == RM_STATS_OK) { printf("%.15g %.15g\n", out.statistic, out.p_value); }
  ```

  The program prints:

  ```text
  0.233333333333333 0.95954045954046
  ```

### `kuiper_one_sample`

- **In plain words:** Test one sample against a fixed model with the Kuiper test.

- **Call:** `int32_t rm_stats_kuiper_one_sample(double *cdf_values, size_t cdf_values_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kuiper_one_sample_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `cdf_values`, `cdf_values_len`, `out`, `detail`. `cdf_values`: model distribution function values from 0 to 1 (unit-free); sorted in place. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `TestResult`: unit-free V and a p-value in [0, 1].

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. The slice is empty or has a value outside 0 to 1.

- **Example:**

  ```c
  double c[] = {0.1, 0.25, 0.4, 0.55, 0.7, 0.9};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_kuiper_one_sample(c, 6, &out, &detail);
  if (code == RM_STATS_OK) { printf("%.15g %.15g\n", out.statistic, out.p_value); }
  ```

  The program prints:

  ```text
  0.233333333333333 0.99996356266236
  ```

### `kuiper_two_sample`

- **In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

- **Call:** `int32_t rm_stats_kuiper_two_sample(const double *x, size_t x_len, const double *y, size_t y_len, double *scratch, size_t scratch_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_kuiper_two_sample_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `x_len`, `y`, `y_len`, `scratch`, `scratch_len`, `out`, `detail`. `x`, `y`: nonempty finite samples in the same unit. `scratch`: m + n elements. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `TestResult`: unit-free V and a p-value in [0, 1]. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A data rule is broken or scratch is too short.

- **Example:**

  ```c
  double d[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0};
  double y[] = {1.5, 2.5, 4.5, 6.5, 8.5, 11.0};
  double scratch[128] = {0.0};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_kuiper_two_sample(d, 10, y, 6, scratch, 128, &out, &detail);
  if (code == RM_STATS_OK) { printf("%.15g %.15g\n", out.statistic, out.p_value); }
  ```

  The program prints:

  ```text
  0.3 0.999943651401654
  ```

### `anderson_darling_sf`

- **In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

- **Call:** `int32_t rm_stats_anderson_darling_sf(double x, size_t copies, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_anderson_darling_sf_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `copies`, `out`, `detail`. `x`: a unit-free finite number; 0 or less gives 1, above 700 gives 0. `copies`: a whole number from 1 to 1000. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A unit-free probability in [0, 1]; the checks in `tests/ecdf_tests.rs` agree with an independent mpmath integral to 1e-8.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. `x` is NaN or infinite, or `copies` is outside 1 to 1000.

- **Example:**

  ```c
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_anderson_darling_sf(1.5, 1, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.17647537284205
  ```

### `anderson_darling_sf_at`

- **In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

- **Call:** `int32_t rm_stats_anderson_darling_sf_at(double x, size_t copies, double c, double *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_anderson_darling_sf_at_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `x`, `copies`, `c`, `out`, `detail`. `x`: above 0 and at most 700. `copies`: from 1 to 1000. `c`: above 0 and below 1. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A unit-free number near a probability (not clamped).

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. An argument is outside its range.

- **Example:**

  ```c
  double v = 0.0;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_anderson_darling_sf_at(1.5, 1, 0.5, &v, &detail) == RM_STATS_OK) { printf("%.15g\n", v); }
  ```

  The program prints:

  ```text
  0.176475372842049
  ```

### `anderson_darling_one_sample`

- **In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

- **Call:** `int32_t rm_stats_anderson_darling_one_sample(double *cdf_values, size_t cdf_values_len, RmStatsTestResult *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_anderson_darling_one_sample_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `cdf_values`, `cdf_values_len`, `out`, `detail`. `cdf_values`: model distribution function values above 0 and below 1 (unit-free); sorted in place. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. A `TestResult`: unit-free A2 and a limit-law p-value in [0, 1].

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. The slice is empty or has a value that is not above 0 and below 1.

- **Example:**

  ```c
  double c[] = {0.1, 0.25, 0.4, 0.55, 0.7, 0.9};
  RmStatsTestResult out = {0.0, 0.0};
  RmStatsErrorDetail detail = {0};
  int32_t code = rm_stats_anderson_darling_one_sample(c, 6, &out, &detail);
  if (code == RM_STATS_OK) { printf("%.15g %.15g\n", out.statistic, out.p_value); }
  ```

  The program prints:

  ```text
  0.137957781070547 0.999284575366019
  ```

### `anderson_darling_k_sample`

- **In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

- **Call:** `int32_t rm_stats_anderson_darling_k_sample(const double *data, size_t data_len, const size_t *sizes, size_t sizes_len, double *scratch, size_t scratch_len, RmStatsAdK *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_anderson_darling_k_sample_f32`. It uses `float` for data, scalars and numeric results.

- **Inputs:** Arguments in order: `data`, `data_len`, `sizes`, `sizes_len`, `scratch`, `scratch_len`, `out`, `detail`. `data`: the samples one after the other, finite, in the same unit. `sizes`: the length of each sample, k of 2 or more, each 1 or more, adding up to the length of `data`, at least 4. `scratch`: 2 N elements. A length argument counts elements, not bytes. `detail` may be null.

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success and `out` holds the result. An `AdKSampleResult` with unit-free `statistic`, `mean`, `variance` and `p_value`. Inputs stay unchanged.

- **Errors:** The code is not zero when the call fails; its low 8 bits are the error kind. A data rule is broken, `sizes` is wrong or scratch is too short. `NoValue` means all values are equal.

- **Example:**

  ```c
  double pool[] = {2.0, 3.5, 3.0, 6.0, 5.5, 8.0, 7.0, 9.5, 9.0, 12.0, 1.5, 2.5, 4.5, 6.5, 8.5, 11.0};
  size_t sizes[] = {10, 6};
  double scratch[128] = {0.0};
  RmStatsAdK out;
  RmStatsErrorDetail detail = {0};
  if (rm_stats_anderson_darling_k_sample(pool, 16, sizes, 2, scratch, 128, &out, &detail) == RM_STATS_OK) {
      printf("%.15g %.15g\n", out.statistic, out.p_value);
  }
  ```

  The program prints:

  ```text
  0.382920782920783 0.930212330051759
  ```

### `ratio_of_means`

- **In plain words:** Give honest limits for the ratio of the means of two independent groups, for example a treated and a control group. Use it when the usual `ratio +/- error` could mislead because the mean of the second group is uncertain.

- **Call:** `int32_t rm_stats_ratio_of_means(const double *x, size_t x_len, const double *y, size_t y_len, int32_t variances, double confidence, RmStatsRatio *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_ratio_of_means_f32`. It uses `float` for data, scalars and numeric results, and the `F32` result struct `RmStatsRatioF32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | U | The first group; its mean is the numerator. | Not null. At least 2 finite values. The caller owns it. |
  | `x_len` | `size_t` | count | The number of values in `x`. | At least 2. |
  | `y` | `const double *` | U | The second group; its mean is below the line. | Not null. At least 2 finite values. The caller owns it. |
  | `y_len` | `size_t` | count | The number of values in `y`. | At least 2. |
  | `variances` | `int32_t` | none | 0 for pooled variance, 1 for Welch. | 0 or 1 |
  | `confidence` | `double` | none | The level of the limits. | finite, above 0 and below 1 |
  | `out` | `RmStatsRatio *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. Fields of `RmStatsRatio`: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` (all `double`, no unit) and `kind` (`int32_t`): `RM_STATS_RATIO_BOUNDED` (0, `lower` and `upper` are the limits), `RM_STATS_RATIO_OUTSIDE` (1, the half-lines `r <= up_to` and `r >= from`), `RM_STATS_RATIO_AT_MOST` (2, `upper` only), `RM_STATS_RATIO_AT_LEAST` (3, `lower` only) or `RM_STATS_RATIO_UNLIMITED` (4, no limit). A limit that does not exist is NaN, and `kind` says which limits exist.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A sample is too short or has a value that is not finite, the samples of the paired form differ in length, `confidence` is not above 0 and below 1, or the mean of the second group is 0 (kind 2). A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
    const double treated[] = {12.1, 13.4, 11.8, 12.9, 13.1, 12.5};
    const double control[] = {6.1, 5.8, 6.4, 6.0, 5.7, 6.2};
    RmStatsRatio out;
  RmStatsErrorDetail detail = {0};
    int32_t code = rm_stats_ratio_of_means(treated, 6, control, 6, 0, 0.95, &out, &detail);
    if (code == RM_STATS_OK) {
        printf("%.15g %d %.15g %.15g\n", out.ratio, (int)out.kind, out.lower, out.upper);
    }
  ```

  The program prints:

  ```text
  2.0939226519337 0 1.93938425569605 2.26957307211262
  ```

- **Method:** Fieller's method: the limits are the ratios r for which the t test of mean(x) - r mean(y) = 0 is not refused.

### `ratio_of_means_from_summary`

- **In plain words:** Give honest limits for the ratio of two means when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

- **Call:** `int32_t rm_stats_ratio_of_means_from_summary(double mean1, double sd1, size_t n1, double mean2, double sd2, size_t n2, int32_t variances, double confidence, RmStatsRatio *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_ratio_of_means_from_summary_f32`. It uses `float` for data, scalars and numeric results, and the `F32` result struct `RmStatsRatioF32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mean1` | `double` | U | Mean of the first group. | finite |
  | `sd1` | `double` | U | Standard deviation of the first group. | finite, not negative |
  | `n1` | `size_t` | count | Count of the first group. | at least 2 |
  | `mean2` | `double` | U | Mean of the second group. | finite |
  | `sd2` | `double` | U | Standard deviation of the second group. | finite, not negative |
  | `n2` | `size_t` | count | Count of the second group. | at least 2 |
  | `variances` | `int32_t` | none | 0 for pooled variance, 1 for Welch. | 0 or 1 |
  | `confidence` | `double` | none | The level of the limits. | finite, above 0 and below 1 |
  | `out` | `RmStatsRatio *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. Fields of `RmStatsRatio`: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` (all `double`, no unit) and `kind` (`int32_t`): `RM_STATS_RATIO_BOUNDED` (0, `lower` and `upper` are the limits), `RM_STATS_RATIO_OUTSIDE` (1, the half-lines `r <= up_to` and `r >= from`), `RM_STATS_RATIO_AT_MOST` (2, `upper` only), `RM_STATS_RATIO_AT_LEAST` (3, `lower` only) or `RM_STATS_RATIO_UNLIMITED` (4, no limit). A limit that does not exist is NaN, and `kind` says which limits exist.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A sample is too short or has a value that is not finite, the samples of the paired form differ in length, `confidence` is not above 0 and below 1, or the mean of the second group is 0 (kind 2). A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
    RmStatsRatio out;
  RmStatsErrorDetail detail = {0};
    int32_t code = rm_stats_ratio_of_means_from_summary(12.5, 0.7, 5, 6.0, 0.3, 5, 1, 0.95, &out, &detail);
    if (code == RM_STATS_OK) {
        printf("%.15g %d %.15g %.15g\n", out.ratio, (int)out.kind, out.lower, out.upper);
    }
  ```

  The program prints:

  ```text
  2.08333333333333 0 1.92694705308208 2.25087712243793
  ```

- **Method:** Fieller's method: the limits are the ratios r for which the t test of mean(x) - r mean(y) = 0 is not refused.

### `ratio_of_means_paired`

- **In plain words:** Give honest limits for the ratio of the means of paired measurements, for example the same items before and after a treatment.

- **Call:** `int32_t rm_stats_ratio_of_means_paired(const double *x, size_t x_len, const double *y, size_t y_len, double confidence, RmStatsRatio *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_ratio_of_means_paired_f32`. It uses `float` for data, scalars and numeric results, and the `F32` result struct `RmStatsRatioF32`.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | U | The first value of each pair; its mean is the numerator. | Not null. At least 2 finite values. The caller owns it. |
  | `x_len` | `size_t` | count | The number of values in `x`. | At least 2. |
  | `y` | `const double *` | U | The second value of each pair; its mean is below the line. | Not null. At least 2 finite values. The caller owns it. |
  | `y_len` | `size_t` | count | The number of values in `y`. | Equal to `x_len`. |
  | `confidence` | `double` | none | The level of the limits. | finite, above 0 and below 1 |
  | `out` | `RmStatsRatio *` | see Result | Receives the result. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the result. Fields of `RmStatsRatio`: `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from` (all `double`, no unit) and `kind` (`int32_t`): `RM_STATS_RATIO_BOUNDED` (0, `lower` and `upper` are the limits), `RM_STATS_RATIO_OUTSIDE` (1, the half-lines `r <= up_to` and `r >= from`), `RM_STATS_RATIO_AT_MOST` (2, `upper` only), `RM_STATS_RATIO_AT_LEAST` (3, `lower` only) or `RM_STATS_RATIO_UNLIMITED` (4, no limit). A limit that does not exist is NaN, and `kind` says which limits exist.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT`, 2 `RM_STATS_NO_VALUE` or 3 `RM_STATS_NULL_POINTER`. Cause: A sample is too short or has a value that is not finite, the samples of the paired form differ in length, `confidence` is not above 0 and below 1, or the mean of the second group is 0 (kind 2). A null required pointer gives kind 3. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
    const double treated[] = {12.1, 13.4, 11.8, 12.9, 13.1, 12.5};
    const double control[] = {6.1, 5.8, 6.4, 6.0, 5.7, 6.2};
    RmStatsRatio out;
  RmStatsErrorDetail detail = {0};
    int32_t code = rm_stats_ratio_of_means_paired(treated, 6, control, 6, 0.95, &out, &detail);
    if (code == RM_STATS_OK) {
        printf("%.15g %d %.15g %.15g\n", out.ratio, (int)out.kind, out.lower, out.upper);
    }
  ```

  The program prints:

  ```text
  2.0939226519337 0 1.90689906133099 2.29797955567928
  ```

- **Method:** Fieller's method: the limits are the ratios r for which the t test of mean(x) - r mean(y) = 0 is not refused.

### `describe_sample`

- **In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

- **Call:** `int32_t rm_stats_describe_sample(const double *data, size_t data_len, double confidence, double *work, size_t work_len, RmStatsSampleSummary *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_describe_sample_f32`. It uses `float` for data, scalars and numeric results. A measured input needs no other form: the record has the standard error and the intervals.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `const double *` | U | The measured values. | Not null. At least 2 finite values. The caller owns it. |
  | `data_len` | `size_t` | count | The number of values in `data`. | At least 2. |
  | `confidence` | `double` | none | The level of the intervals. | finite, above 0 and below 1 |
  | `work` | `double *` | U | Work memory for a sorted copy. | Not null. The caller owns it. |
  | `work_len` | `size_t` | count | The number of values in `work`. | At least `data_len`. |
  | `out` | `RmStatsSampleSummary *` | see Result | Receives the record. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the record `RmStatsSampleSummary`. Fields: `count` (`uint64_t`), then `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr` (`double`; unit U, `variance` unit U squared). `skewness` and `kurtosis` (`double`, no unit) are NaN when absent, and `has_skewness` and `has_kurtosis` (`int32_t`) are 1 when the value exists and 0 when it does not.

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT` or 3 `RM_STATS_NULL_POINTER`. Cause: `data` is too short or has a value that is not finite, `confidence` is not above 0 and below 1, `work` is shorter than `data`, or a pointer is null. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
      const double data[] = {2, 4, 4, 4, 5, 5, 7, 9};
      double work[8];
      RmStatsSampleSummary out;
      RmStatsErrorDetail detail = {0};
      int32_t code = rm_stats_describe_sample(data, 8, 0.95, work, 8, &out, &detail);
      if (code == RM_STATS_OK) {
          printf("%llu %.15g %.15g %d\n", (unsigned long long)out.count, out.mean, out.skewness, (int)out.has_skewness);
      }
  ```

  The program prints:

  ```text
  8 5 0.8184875533568 1
  ```

- **Method:** Moments, the t interval of the mean, quartiles of type 7 and the standard shape measures.

### `compare_two_groups`

- **In plain words:** Compare two independent groups in one record: the Welch test, the interval of the difference and the effect sizes.

- **Call:** `int32_t rm_stats_compare_two_groups(const double *x, size_t x_len, const double *y, size_t y_len, double confidence, RmStatsGroupComparison *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_compare_two_groups_f32`. It uses `float` for data, scalars and numeric results. A measured input needs no other form: the record has the standard error and the intervals.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `const double *` | U | The first group. | Not null. At least 2 finite values. The caller owns it. |
  | `x_len` | `size_t` | count | The number of values in `x`. | At least 2. |
  | `y` | `const double *` | U | The second group. | Not null. At least 2 finite values. The caller owns it. |
  | `y_len` | `size_t` | count | The number of values in `y`. | At least 2. |
  | `confidence` | `double` | none | The level of the intervals. | finite, above 0 and below 1 |
  | `out` | `RmStatsGroupComparison *` | see Result | Receives the record. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the record `RmStatsGroupComparison`. Fields: `count_x` and `count_y` (`uint64_t`), then `mean_x`, `mean_y`, `difference` (x minus y; unit U), `t`, `df`, `p_two_sided`, `difference_low`, `difference_high` (unit U), `cohen_d`, `hedges_g`, `g_low` and `g_high` (`double`, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT` or 3 `RM_STATS_NULL_POINTER`. Cause: A group is too short or has a value that is not finite, `confidence` is not above 0 and below 1, or a pointer is null. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
      const double x[] = {5.1, 4.9, 5.6, 5.8, 6.0};
      const double y[] = {4.2, 4.4, 4.8, 4.1, 4.6, 4.5};
      RmStatsGroupComparison out;
      RmStatsErrorDetail detail = {0};
      int32_t code = rm_stats_compare_two_groups(x, 5, y, 6, 0.95, &out, &detail);
      if (code == RM_STATS_OK) {
          printf("%.15g %.15g %.15g\n", out.difference, out.p_two_sided, out.hedges_g);
      }
  ```

  The program prints:

  ```text
  1.04666666666667 0.00418611475896202 2.61926728302242
  ```

- **Method:** Welch t test, Cohen d, Hedges g and a large-sample interval of g.

### `compare_paired`

- **In plain words:** Compare paired values (before and after) in one record: the mean change, the t test, the interval and the effect size dz.

- **Call:** `int32_t rm_stats_compare_paired(const double *before, size_t before_len, const double *after, size_t after_len, double confidence, RmStatsPairedComparison *out, RmStatsErrorDetail *detail);` The single-precision twin is `rm_stats_compare_paired_f32`. It uses `float` for data, scalars and numeric results. A measured input needs no other form: the record has the standard error and the intervals.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `before` | `const double *` | U | The first value of each pair. | Not null. At least 2 finite values. The caller owns it. |
  | `before_len` | `size_t` | count | The number of values in `before`. | At least 2. |
  | `after` | `const double *` | U | The second value of each pair. | Not null. At least 2 finite values. The caller owns it. |
  | `after_len` | `size_t` | count | The number of values in `after`. | Equal to `before_len`. |
  | `confidence` | `double` | none | The level of the intervals. | finite, above 0 and below 1 |
  | `out` | `RmStatsPairedComparison *` | see Result | Receives the record. | Not null. The caller owns it. The function writes it only on success. |
  | `detail` | `RmStatsErrorDetail *` | none | Receives the error detail. | May be null. The caller owns it. |

- **Result:** The function returns an `int32_t` code. `RM_STATS_OK` (0) means success. On success, `out` holds the record `RmStatsPairedComparison`. Fields: `count` (`uint64_t`), then `mean_difference` (after minus before; unit U), `sd_difference` (unit U), `t`, `df`, `p_two_sided`, `difference_low`, `difference_high` (unit U), `effect_dz`, `dz_low` and `dz_high` (`double`, no unit).

- **Errors:** The code is not zero when the call fails. Its low 8 bits are the kind: 1 `RM_STATS_INVALID_INPUT` or 3 `RM_STATS_NULL_POINTER`. Cause: A list is too short or has a value that is not finite, the lists differ in length, `confidence` is not above 0 and below 1, or a pointer is null. To correct it, read `detail.field` and `detail.reason`, then change that argument.

- **Example:**

  ```c
      const double before[] = {120, 132, 128, 141, 135};
      const double after[] = {115, 128, 127, 133, 130};
      RmStatsPairedComparison out;
      RmStatsErrorDetail detail = {0};
      int32_t code = rm_stats_compare_paired(before, 5, after, 5, 0.95, &out, &detail);
      if (code == RM_STATS_OK) {
          printf("%.15g %.15g %.15g\n", out.mean_difference, out.t, out.effect_dz);
      }
  ```

  The program prints:

  ```text
  -4.6 -4.09800570932384 -1.83268386764607
  ```

- **Method:** Paired t test of the changes and the effect size dz.

## Errors

The 78 statistical entry points return an `int32_t` code. Zero (`RM_STATS_OK`)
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

## Number types

- `double` is the type of data, scalar inputs and results for the unsuffixed functions. `float` is the type for the `_f32` functions.
- `_f32` functions take and give `float`. Each function has one.
- `_ratio` functions take the struct `rm_ratio { int64_t num; int64_t den; }` for each real parameter (an exact ratio `num / den`). `_i64` functions take `int64_t` for each real parameter. The library rounds each number one time to `double` and gives the result of the plain function; no function here has an exact result. A denominator of 0, or an integer that `double` cannot hold (including an integer written as a ratio), gives an error code. For example, both `_i64` with 9007199254740993 and `_ratio` with `{9007199254740993, 1}` return `RM_STATS_INVALID_INPUT`. Noninteger ratios round once to `double`. The `_i64` form is necessary because C changes an `int64_t` to `double` with no message, also above 2^53. An `int32_t` goes into `_i64` with no loss.
- Example, with the output `0 0 0`, `0.270000` three times, then `1 x`:

```text
double a, b, c, d;
int32_t e1 = rm_stats_kolmogorov_sf(1.0, &a, NULL);
int32_t e2 = rm_stats_kolmogorov_sf_ratio((rm_ratio){2, 2}, &b, NULL);
int32_t e3 = rm_stats_kolmogorov_sf_i64(1, &c, NULL);
/* e1, e2, e3 are 0; a, b and c are 0.270000 */
int32_t e4 = rm_stats_kolmogorov_sf_i64(9007199254740993, &d, &detail);
/* rm_stats_error_kind(e4) is 1 and detail.field is "x" */
```

- The functions with a list of real numbers, or a result struct of a running state, have no `_ratio` or `_i64` form: the library would have to allocate a list of `double`. They are in `docs/c-number-forms.tsv` with this reason; `python3 -I tools/gen_capi_forms.py` writes the forms from `docs/number-forms.tsv`.
- `uint64_t` holds table counts. A 2 by 2 table is four `uint64_t` values in row order.
- `size_t` holds lengths and index buffers.
- `int32_t` holds option codes, booleans and the return code.
- Result structs: `RmStatsTestResult { double statistic; double p_value; }` and
  `RmStatsInterval { double lower; double upper; }`. The `F32` versions have `float` fields.
- A successful NaN result is always the positive quiet NaN.

## Accuracy

- What was compared: the results of the C library and the results of the Rust functions, for the test inputs of the library.
- How: a test calls both and compares every bit of every result.
- The largest error: 0. Every result bit equals the Rust result.
- Exact tests can reject ties or counts beyond the exact range of the selected type.

### Missing: running percentiles and histograms

This language does not have `RunningHistogram`, `QuantileSketch` or `push_slice_skipping` yet. Go and JavaScript have them.

### Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `kolmogorov_sf_u` | not exported, the C form comes with its own task |
| `kuiper_sf_u` | not exported, the C form comes with its own task |
| `anderson_darling_sf_u` | not exported, the C form comes with its own task |
| `anderson_darling_sf_at_u` | not exported, the C form comes with its own task |
| `kolmogorov_exact_sf_u` | not exported, the C form comes with its own task |
| `trimmed_mean_u` | not exported, the C form comes with its own task |
| `winsorized_mean_u` | not exported, the C form comes with its own task |

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

- The C library is in this repository. It has no release in a package registry.
- Release 0.1.1 of the Rust crate has 36 statistics functions at the crate root and in their modules. The C library has the same functions.
- Release 0.1.0 of the Rust crate gave the first functions: order, ranks, quantiles, moments, robust location and scale, tests and correlations.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

## Technical notes

- Regenerate the header after an export change with `python3 -I tools/gen_capi.py`. Check it without writing with
  `python3 -I tools/gen_capi.py --check`.
- The package is not published (`publish = false`).
- The gate builds and runs the larger program with both link modes, and runs every example of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
