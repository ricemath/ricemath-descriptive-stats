# MATLAB and Octave functions

## Status

`ricemath.stats` calls the C library through one MEX gateway. It is not published: no File Exchange upload and no package
repository entry. The Octave package contains a host-specific MEX file; rebuild it for another platform, architecture or Octave ABI.

## Build with Octave

Run from the repository root with Rust, Python 3, Octave 8 or newer and its `mkoctfile` development tools installed. These are the
gate's host build commands:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-descriptive-stats-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_descriptive_stats_mex.mex
```

In Octave, still from the repository root:

```octave
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_descriptive_stats_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-descriptive-stats');
```

`build_pkg(out_dir, mex_file)` returns `ricemath-descriptive-stats-0.1.0.tar.gz` as an absolute path outside the checkout. It checks that the
package version equals the Cargo version and stages the helper, the `+ricemath` namespace, the MEX file, `DESCRIPTION`, an `INDEX`
written from `tools/matlab/gen_mex.py --list`, and both licence files. The staging folder is removed on return or failure; the archive
stays in `out_dir`, and nothing is written into the checkout. Building needs Python 3; using the package does not. In later sessions
run `pkg load ricemath-descriptive-stats`; remove it with `pkg uninstall ricemath-descriptive-stats`.

## Build with MATLAB

Build the same Rust static library first. On a Linux host with a configured MATLAB C compiler, run this at the MATLAB prompt from the
repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_descriptive_stats_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_descriptive_stats_mex');
addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), ...
        fullfile(pwd, 'target/matlab'));
```

Adjust library names and linker options for other platforms. The gate runs Octave only; no MATLAB licence is available, so the `mex`
line is not run by the gate. MATLAB compilation and `checkcode` are owner steps (D54). The package builder and the `%!test` runner
need Octave.

## API

Calls use the prefix `ricemath.stats.`. Data arguments are real numeric vectors (rows or columns); they are copied, so the caller's
vectors never change even where the C function sorts or reorders its buffer. A 2 by 2 table is a numeric matrix of non-negative
integer counts. Scratch, order and output buffers are sized by the gateway; see [the C API](c-api.md) for the capacities.

Real arguments are `double`; any `single` argument selects the `_f32` C export and a `single` result. Option arguments (such as
`alternative` or `p`) may be arrays: they broadcast to a common shape and the result keeps that shape. Options are zero-based C codes:

| Argument | Codes |
|---|---|
| `alternative` | 0 two-sided, 1 less, 2 greater |
| `bias` | 0 biased, 1 corrected |
| test `method` | 0 exact, 1 asymptotic |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` | 0 through 8 for Hyndman-Fan types 1 through 9 |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

In the table, `/ _f32` marks that both precisions exist. A struct result holds one array per field.

| Function | C export | MATLAB arguments | Results |
|---|---|---|---|
| `fisher_conditional_odds_ratio` | `rm_stats_fisher_conditional_odds_ratio` / `rm_stats_fisher_conditional_odds_ratio_f32` | `table` | value |
| `fisher_exact` | `rm_stats_fisher_exact` / `rm_stats_fisher_exact_f32` | `table, alternative` | struct: `statistic`, `p_value` |
| `fisher_odds_ratio_interval` | `rm_stats_fisher_odds_ratio_interval` / `rm_stats_fisher_odds_ratio_interval_f32` | `table, confidence, alternative` | struct: `lower`, `upper` |
| `hodges_lehmann` | `rm_stats_hodges_lehmann` / `rm_stats_hodges_lehmann_f32` | `data` | value |
| `hodges_lehmann_shift` | `rm_stats_hodges_lehmann_shift` / `rm_stats_hodges_lehmann_shift_f32` | `x, y` | value |
| `iqr` | `rm_stats_iqr` / `rm_stats_iqr_f32` | `data, kind` | value |
| `kendall_tau_b` | `rm_stats_kendall_tau_b` / `rm_stats_kendall_tau_b_f32` | `x, y` | value |
| `kendall_tau_b_merge` | `rm_stats_kendall_tau_b_merge` / `rm_stats_kendall_tau_b_merge_f32` | `x, y` | value |
| `kurtosis` | `rm_stats_kurtosis` / `rm_stats_kurtosis_f32` | `data, bias` | value |
| `mad` | `rm_stats_mad` / `rm_stats_mad_f32` | `data` | value |
| `mad_normal` | `rm_stats_mad_normal` / `rm_stats_mad_normal_f32` | `data` | value |
| `mann_whitney` | `rm_stats_mann_whitney` / `rm_stats_mann_whitney_f32` | `x, y, alternative, method, continuity` | struct: `statistic`, `p_value` |
| `mean` | `rm_stats_mean` / `rm_stats_mean_f32` | `data` | value |
| `median` | `rm_stats_median` / `rm_stats_median_f32` | `data` | value |
| `pearson` | `rm_stats_pearson` / `rm_stats_pearson_f32` | `x, y` | value |
| `pearson_test` | `rm_stats_pearson_test` / `rm_stats_pearson_test_f32` | `x, y, alternative` | struct: `statistic`, `p_value` |
| `qn` | `rm_stats_qn` / `rm_stats_qn_f32` | `data` | value |
| `quantile` | `rm_stats_quantile` / `rm_stats_quantile_f32` | `data, p, kind` | value |
| `quantile_sorted` | `rm_stats_quantile_sorted` / `rm_stats_quantile_sorted_f32` | `sorted, p, kind` | value |
| `rank` | `rm_stats_rank` / `rm_stats_rank_f32` | `data, method` | column vector |
| `skewness` | `rm_stats_skewness` / `rm_stats_skewness_f32` | `data, bias` | value |
| `sn` | `rm_stats_sn` / `rm_stats_sn_f32` | `data` | value |
| `sort_values` | `rm_stats_sort_values` / `rm_stats_sort_values_f32` | `data` | column vector |
| `spearman` | `rm_stats_spearman` / `rm_stats_spearman_f32` | `x, y` | value |
| `spearman_test` | `rm_stats_spearman_test` / `rm_stats_spearman_test_f32` | `x, y, alternative` | struct: `statistic`, `p_value` |
| `trimmed_mean` | `rm_stats_trimmed_mean` / `rm_stats_trimmed_mean_f32` | `data, proportion` | value |
| `variance` | `rm_stats_variance` / `rm_stats_variance_f32` | `data, bias` | value |
| `version` | `rm_stats_version` | `none` | text (char) |
| `weighted_mean` | `rm_stats_weighted_mean` / `rm_stats_weighted_mean_f32` | `data, weights` | value |
| `weighted_median` | `rm_stats_weighted_median` / `rm_stats_weighted_median_f32` | `data, weights` | value |
| `weighted_quantile` | `rm_stats_weighted_quantile` / `rm_stats_weighted_quantile_f32` | `data, weights, p` | value |
| `weighted_quantile_sorted` | `rm_stats_weighted_quantile_sorted` / `rm_stats_weighted_quantile_sorted_f32` | `sorted, weights, p` | value |
| `weighted_variance` | `rm_stats_weighted_variance` / `rm_stats_weighted_variance_f32` | `data, weights` | value |
| `weighted_variance_frequency` | `rm_stats_weighted_variance_frequency` / `rm_stats_weighted_variance_frequency_f32` | `data, weights` | value |
| `weighted_variance_reliability` | `rm_stats_weighted_variance_reliability` / `rm_stats_weighted_variance_reliability_f32` | `data, weights` | value |
| `wilcoxon` | `rm_stats_wilcoxon` / `rm_stats_wilcoxon_f32` | `data, zero, alternative, method, continuity` | struct: `statistic`, `p_value` |
| `winsorized_mean` | `rm_stats_winsorized_mean` / `rm_stats_winsorized_mean_f32` | `data, proportion` | value |

`sort_values` and `rank` return one column per broadcast option value. `version()` takes no arguments and returns the crate version.

### Error forms

`out = ricemath.stats.quantile(data, p, kind)` throws on a C failure. `[out, err] = ricemath.stats.quantile(data, p, kind)` returns
`out = []` and an error struct instead; on success `err` is `[]`. `version()` has no error output.

C error identifiers share the prefix `ricemath:stats:`: `invalid_input`, `no_value`, `null_pointer`, `panic`, `unknown_error`.
Gateway checks (a non-numeric argument, a table that is not 2 by 2, sizes that do not broadcast) throw
`ricemath:stats:invalid_input` even when `err` is requested.

| Error field | Meaning |
|---|---|
| `status` | Complete C status code |
| `kind_name` | C kind name, such as `invalid_input` |
| `code` | The same C status code as a number |
| `set` | Mask of the numeric details present |
| `field` | Core parameter name, possibly empty |
| `reason` | Text copied from the C detail |
| `message` | Text built from kind, field and reason (set by the helper) |
| `expected`, `found`, `index` | `uint64` fields, present only when their mask bits are set |
| `expected_value`, `found_value` | `double` fields, present only when their mask bits are set |

Each call owns its buffers and its detail; no error state is kept between calls.

## Bits

The same input precision, argument bits and data give the same result bits as the Rust core: the MEX file calls the C library, and
transcendental math goes through `libm`. A `single` input selects the binary32 path, which can differ from the binary64 result. See
[the C API](c-api.md) for the bit contract.

## Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB steps are:

- Generated wrappers: `python3 -I tools/matlab/gen_mex.py --check`.
- `mh_style`, `mh_lint` and `mh_metric --ci` over `matlab/`.
- The gateway C lint: GCC warnings and analyzer, clang-tidy and cppcheck over `matlab/src/mex_core.c`.
- The MEX build and every `matlab/tests/test_*.m` through `run_tests()`.
- The replay of the fixture rows (bits, codes and details) from `RICEMATH_STATS_RESULTS`.
- `test_docs.m`: the script, its output, rejection of a changed output line, and every name of `--list`.
- `test_pkg.m`: build, install, load, call and uninstall in a fresh Octave process with a temporary package prefix.

Lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`; both need a reason.
The Octave tests finish in under one minute.

## Example

The complete script is [matlab/examples/example.m](../matlab/examples/example.m). `test_docs.m` keeps the block below equal to the
file, and the output equal to what the script prints.

```matlab
% Typical calls of several modules on small samples; the numbers are for demonstration only.
% Copyright (c) 2026 Kevin J. Rice
x = [2.5 3.1 4.7 5.0 6.2 7.8 9.4];
y = [1.9 3.5 4.1 6.6 6.9 8.8 9.0];
fprintf('mean: %.12g\n', ricemath.stats.mean(x));
fprintf('median: %.12g\n', ricemath.stats.median(x));
fprintf('quantile: %.12g\n', ricemath.stats.quantile(x, 0.9, 6));
fprintf('pearson single: %.12g\n', ricemath.stats.pearson(single(x), single(y)));
r = ricemath.stats.mann_whitney(x, y, 0, 0, 0);
fprintf('mann-whitney: %.12g %.12g\n', r.statistic, r.p_value);
[value, err] = ricemath.stats.quantile(x, 0.5, 9);
fprintf('error: %s (%s), empty=%d\n', err.kind_name, err.field, isempty(value));
```

<!-- expected output of matlab/examples/example.m -->
```text
mean: 5.52857142857
median: 5
quantile: 8.44
pearson single: 0.949458003044
mann-whitney: 23 0.901515151515
error: invalid_input (kind), empty=1
```
