# Python

## Status

The `pyrmathstats` package is in [python/](../python/). The PyPI
name is `pyrmathstats`. The wheel uses the compiled module `pyrmathstats._native_pyo3`
(pyo3, built by maturin as one abi3 wheel for CPython 3.11 and later per platform);
it also holds the `ctypes` layer and the C library in `pyrmathstats/_lib/`, which
`import pyrmathstats` uses only when the compiled module is absent. It exposes all 61 statistical functions, with
an unsuffixed binary64 function and a binary32 `_f32` twin: 72 public functions.
The package and its example use the Python standard library only. The test suite
uses pytest; the gate also checks Python code with ruff when available.

## Install

```sh
pip install pyrmathstats
```

```python
import pyrmathstats
```

Python 3.11 or later is required (`requires-python = ">=3.11"` in `python/pyproject.toml`).
Each wheel is one abi3 file for one platform. The workflow `.github/workflows/wheels.yml`
builds wheels for Linux (x86_64 and aarch64), macOS (x86_64 and aarch64) and Windows (x64).
The wheel has no runtime dependency (`dependencies = []`).

An installed wheel imports its own `pyrmathstats/_native_pyo3` module. The `ctypes`
layer loads the library in this search order: `RICEMATH_STATS_LIB`, then `_lib/`
next to `_native.py`, then the repository's `target/release/`.

### Build from source

To build the wheel from a checkout, do these steps:

1. Run `cargo build --release -p ricemath-descriptive-stats-capi`.
2. Copy the C library from `target/release/` into `python/pyrmathstats/_lib/`.
3. In `python/`, run `maturin build --release --out ../target/wheels`.

The script `tools/gate.sh` does these steps.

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
| `describe_sample` / `describe_sample_f32` | `rm_stats_describe_sample` / `rm_stats_describe_sample_f32` | `SampleSummary` |
| `compare_two_groups` / `compare_two_groups_f32` | `rm_stats_compare_two_groups` / `rm_stats_compare_two_groups_f32` | `GroupComparison` |
| `compare_paired` / `compare_paired_f32` | `rm_stats_compare_paired` / `rm_stats_compare_paired_f32` | `PairedComparison` |
| `pearson_test` / `pearson_test_f32` | `rm_stats_pearson_test` / `rm_stats_pearson_test_f32` | `TestResult` |
| `spearman_test` / `spearman_test_f32` | `rm_stats_spearman_test` / `rm_stats_spearman_test_f32` | `TestResult` |
| `pearson` / `pearson_f32` | `rm_stats_pearson` / `rm_stats_pearson_f32` | `float` |
| `spearman` / `spearman_f32` | `rm_stats_spearman` / `rm_stats_spearman_f32` | `float` |
| `kendall_tau_b` / `kendall_tau_b_f32` | `rm_stats_kendall_tau_b` / `rm_stats_kendall_tau_b_f32` | `float` |
| `kendall_tau_b_merge` / `kendall_tau_b_merge_f32` | `rm_stats_kendall_tau_b_merge` / `rm_stats_kendall_tau_b_merge_f32` | `float` |
| `fisher_exact` / `fisher_exact_f32` | `rm_stats_fisher_exact` / `rm_stats_fisher_exact_f32` | `TestResult` |
| `fisher_conditional_odds_ratio` / `fisher_conditional_odds_ratio_f32` | `rm_stats_fisher_conditional_odds_ratio` / `rm_stats_fisher_conditional_odds_ratio_f32` | `float` |
| `fisher_odds_ratio_interval` / `fisher_odds_ratio_interval_f32` | `rm_stats_fisher_odds_ratio_interval` / `rm_stats_fisher_odds_ratio_interval_f32` | `Interval` |
| `chi_square_gof` / `chi_square_gof_f32` | `rm_stats_chi_square_gof` / `rm_stats_chi_square_gof_f32` | `CategoricalTest` |
| `chi_square_gof_uniform` / `chi_square_gof_uniform_f32` | `rm_stats_chi_square_gof_uniform` / `rm_stats_chi_square_gof_uniform_f32` | `CategoricalTest` |
| `chi_square_independence` / `chi_square_independence_f32` | `rm_stats_chi_square_independence` / `rm_stats_chi_square_independence_f32` | `CategoricalTest` |
| `expected_counts` / `expected_counts_f32` | `rm_stats_expected_counts` / `rm_stats_expected_counts_f32` | `list[list[float]]` |
| `g_test_gof` / `g_test_gof_f32` | `rm_stats_g_test_gof` / `rm_stats_g_test_gof_f32` | `CategoricalTest` |
| `g_test_independence` / `g_test_independence_f32` | `rm_stats_g_test_independence` / `rm_stats_g_test_independence_f32` | `CategoricalTest` |
| `cramers_v` / `cramers_v_f32` | `rm_stats_cramers_v` / `rm_stats_cramers_v_f32` | `float` |
| `phi_coefficient` / `phi_coefficient_f32` | `rm_stats_phi_coefficient` / `rm_stats_phi_coefficient_f32` | `float` |
| `mcnemar` / `mcnemar_f32` | `rm_stats_mcnemar` / `rm_stats_mcnemar_f32` | `TestResult` |
| `p_adjust` / `p_adjust_f32` | `rm_stats_p_adjust` / `rm_stats_p_adjust_f32` | `list[float]` |
| `reject` / `reject_f32` | `rm_stats_reject` / `rm_stats_reject_f32` | `list[bool]` |
| `RunningMoments` | `rm_stats_running_*` / `rm_stats_exponential_moments_*` (state struct, `_f32` twin) | class |
| `RunningWeighted` | `rm_stats_running_*` / `rm_stats_exponential_moments_*` (state struct, `_f32` twin) | class |
| `RunningCovariance` | `rm_stats_running_*` / `rm_stats_exponential_moments_*` (state struct, `_f32` twin) | class |
| `RunningHistogram`, `QuantileSketch` | `rm_stats_running_histogram_*` / `rm_stats_running_sketch_*` (state struct, buffers kept by the object) | class |
| `ExponentialMoments` | `rm_stats_running_*` / `rm_stats_exponential_moments_*` (state struct, `_f32` twin) | class |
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
| `autocovariance_biased` / `autocovariance_biased_f32` | `rm_stats_autocovariance_biased` / `rm_stats_autocovariance_biased_f32` | `list[float]` |
| `autocovariance_unbiased` / `autocovariance_unbiased_f32` | `rm_stats_autocovariance_unbiased` / `rm_stats_autocovariance_unbiased_f32` | `list[float]` |
| `autocorrelation_biased` / `autocorrelation_biased_f32` | `rm_stats_autocorrelation_biased` / `rm_stats_autocorrelation_biased_f32` | `list[float]` |
| `autocorrelation_unbiased` / `autocorrelation_unbiased_f32` | `rm_stats_autocorrelation_unbiased` / `rm_stats_autocorrelation_unbiased_f32` | `list[float]` |
| `ljung_box` / `ljung_box_f32` | `rm_stats_ljung_box` / `rm_stats_ljung_box_f32` | `float` |
| `kolmogorov_sf` / `kolmogorov_sf_f32` | `rm_stats_kolmogorov_sf` / `rm_stats_kolmogorov_sf_f32` | `float` |
| `kuiper_sf` / `kuiper_sf_f32` | `rm_stats_kuiper_sf` / `rm_stats_kuiper_sf_f32` | `float` |
| `kolmogorov_exact_sf` / `kolmogorov_exact_sf_f32` | `rm_stats_kolmogorov_exact_sf` / `rm_stats_kolmogorov_exact_sf_f32` | `float` |
| `anderson_darling_sf` / `anderson_darling_sf_f32` | `rm_stats_anderson_darling_sf` / `rm_stats_anderson_darling_sf_f32` | `float` |
| `anderson_darling_sf_at` / `anderson_darling_sf_at_f32` | `rm_stats_anderson_darling_sf_at` / `rm_stats_anderson_darling_sf_at_f32` | `float` |
| `kuiper_one_sample` / `kuiper_one_sample_f32` | `rm_stats_kuiper_one_sample` / `rm_stats_kuiper_one_sample_f32` | `TestResult` |
| `anderson_darling_one_sample` / `anderson_darling_one_sample_f32` | `rm_stats_anderson_darling_one_sample` / `rm_stats_anderson_darling_one_sample_f32` | `TestResult` |
| `ks_one_sample` / `ks_one_sample_f32` | `rm_stats_ks_one_sample` / `rm_stats_ks_one_sample_f32` | `TestResult` |
| `ks_two_sample` / `ks_two_sample_f32` | `rm_stats_ks_two_sample` / `rm_stats_ks_two_sample_f32` | `TestResult` |
| `kuiper_two_sample` / `kuiper_two_sample_f32` | `rm_stats_kuiper_two_sample` / `rm_stats_kuiper_two_sample_f32` | `TestResult` |
| `anderson_darling_k_sample` / `anderson_darling_k_sample_f32` | `rm_stats_anderson_darling_k_sample` / `rm_stats_anderson_darling_k_sample_f32` | `AdKSample` |
| `kaplan_meier` / `kaplan_meier_f32` | `rm_stats_kaplan_meier` / `rm_stats_kaplan_meier_f32` | `KaplanMeier` |
| `kaplan_meier_at` / `kaplan_meier_at_f32` | `rm_stats_kaplan_meier_at` / `rm_stats_kaplan_meier_at_f32` | `float` |
| `kaplan_meier_quantile` / `kaplan_meier_quantile_f32` | `rm_stats_kaplan_meier_quantile` / `rm_stats_kaplan_meier_quantile_f32` | `float` |
| `kaplan_meier_mean` / `kaplan_meier_mean_f32` | `rm_stats_kaplan_meier_mean` / `rm_stats_kaplan_meier_mean_f32` | `KaplanMeierMean` |
| `kaplan_meier_interval` / `kaplan_meier_interval_f32` | `rm_stats_kaplan_meier_interval` / `rm_stats_kaplan_meier_interval_f32` | `Interval` |
| `logrank_test` / `logrank_test_f32` | `rm_stats_logrank_test` / `rm_stats_logrank_test_f32` | `LogrankResult` |
| `ratio_of_means` / `ratio_of_means_f32` | `rm_stats_ratio_of_means` / `rm_stats_ratio_of_means_f32` | `RatioResult` |
| `ratio_of_means_from_summary` / `ratio_of_means_from_summary_f32` | `rm_stats_ratio_of_means_from_summary` / `rm_stats_ratio_of_means_from_summary_f32` | `RatioResult` |
| `ratio_of_means_paired` / `ratio_of_means_paired_f32` | `rm_stats_ratio_of_means_paired` / `rm_stats_ratio_of_means_paired_f32` | `RatioResult` |
| `generalized_kendall` / `generalized_kendall_f32` | `rm_stats_generalized_kendall` / `rm_stats_generalized_kendall_f32` | `CensoredKendall` |
| `bin_width_sturges` / `bin_width_sturges_f32` | `rm_stats_bin_width_sturges` / `rm_stats_bin_width_sturges_f32` | `float` |
| `bin_width_scott` / `bin_width_scott_f32` | `rm_stats_bin_width_scott` / `rm_stats_bin_width_scott_f32` | `float` |
| `bin_width_freedman_diaconis` / `bin_width_freedman_diaconis_f32` | `rm_stats_bin_width_freedman_diaconis` / `rm_stats_bin_width_freedman_diaconis_f32` | `float` |
| `bandwidth_scott` / `bandwidth_scott_f32` | `rm_stats_bandwidth_scott` / `rm_stats_bandwidth_scott_f32` | `float` |
| `bandwidth_silverman` / `bandwidth_silverman_f32` | `rm_stats_bandwidth_silverman` / `rm_stats_bandwidth_silverman_f32` | `float` |
| `kde_gaussian` / `kde_gaussian_f32` | `rm_stats_kde_gaussian` / `rm_stats_kde_gaussian_f32` | `float` |
| `kde_gaussian_cdf` / `kde_gaussian_cdf_f32` | `rm_stats_kde_gaussian_cdf` / `rm_stats_kde_gaussian_cdf_f32` | `float` |
| `histogram_counts` / `histogram_counts_f32` | `rm_stats_histogram_counts` / `rm_stats_histogram_counts_f32` | `HistogramCounts` |
| `histogram_density` / `histogram_density_f32` | `rm_stats_histogram_density` / `rm_stats_histogram_density_f32` | `HistogramDensity` |
| `histogram_equal_counts` / `histogram_equal_counts_f32` | `rm_stats_histogram_equal_counts` / `rm_stats_histogram_equal_counts_f32` | `HistogramCounts` |
| `histogram_equal_density` / `histogram_equal_density_f32` | `rm_stats_histogram_equal_density` / `rm_stats_histogram_equal_density_f32` | `HistogramDensity` |
| `histogram_weighted` / `histogram_weighted_f32` | `rm_stats_histogram_weighted` / `rm_stats_histogram_weighted_f32` | `WeightedHistogram` |
| `histogram_weighted_density` / `histogram_weighted_density_f32` | `rm_stats_histogram_weighted_density` / `rm_stats_histogram_weighted_density_f32` | `list[float]` |
| `linear_fit` / `linear_fit_f32` | `rm_stats_linear_fit` / `rm_stats_linear_fit_f32` | `LineFit` |
| `linear_fit_origin` / `linear_fit_origin_f32` | `rm_stats_linear_fit_origin` / `rm_stats_linear_fit_origin_f32` | `OriginFit` |
| `linear_fit_weighted` / `linear_fit_weighted_f32` | `rm_stats_linear_fit_weighted` / `rm_stats_linear_fit_weighted_f32` | `LineFit` |
| `linear_band` / `linear_band_f32` | `rm_stats_linear_band` / `rm_stats_linear_band_f32` | `Band` |
| `poly_fit` / `poly_fit_f32` | `rm_stats_poly_fit` / `rm_stats_poly_fit_f32` | `PolyFit` |
| `multi_fit` / `multi_fit_f32` | `rm_stats_multi_fit` / `rm_stats_multi_fit_f32` | `PolyFit` |
| `theil_sen` / `theil_sen_f32` | `rm_stats_theil_sen` / `rm_stats_theil_sen_f32` | `TheilSen` |
| `t_test_one_sample` / `t_test_one_sample_f32` | `rm_stats_t_test_one_sample` / `rm_stats_t_test_one_sample_f32` | `TTestResult` |
| `t_test_two_sample` / `t_test_two_sample_f32` | `rm_stats_t_test_two_sample` / `rm_stats_t_test_two_sample_f32` | `TTestResult` |
| `t_test_paired` / `t_test_paired_f32` | `rm_stats_t_test_paired` / `rm_stats_t_test_paired_f32` | `TTestResult` |
| `t_test_one_sample_from_summary` / `t_test_one_sample_from_summary_f32` | `rm_stats_t_test_one_sample_from_summary` / `rm_stats_t_test_one_sample_from_summary_f32` | `TTestResult` |
| `t_test_two_sample_from_summary` / `t_test_two_sample_from_summary_f32` | `rm_stats_t_test_two_sample_from_summary` / `rm_stats_t_test_two_sample_from_summary_f32` | `TTestResult` |
| `cohen_d` / `cohen_d_f32` | `rm_stats_cohen_d` / `rm_stats_cohen_d_f32` | `float` |
| `hedges_g` / `hedges_g_f32` | `rm_stats_hedges_g` / `rm_stats_hedges_g_f32` | `float` |
| `anova_one_way` / `anova_one_way_f32` | `rm_stats_anova_one_way` / `rm_stats_anova_one_way_f32` | `AnovaResult` |
| `anova_one_way_from_summary` / `anova_one_way_from_summary_f32` | `rm_stats_anova_one_way_from_summary` / `rm_stats_anova_one_way_from_summary_f32` | `AnovaResult` |
| `kruskal_wallis` / `kruskal_wallis_f32` | `rm_stats_kruskal_wallis` / `rm_stats_kruskal_wallis_f32` | `KruskalWallisResult` |
| `f_test_variances` / `f_test_variances_f32` | `rm_stats_f_test_variances` / `rm_stats_f_test_variances_f32` | `FTestResult` |
| `levene` / `levene_f32` | `rm_stats_levene` / `rm_stats_levene_f32` | `LeveneResult` |
| `brown_forsythe` / `brown_forsythe_f32` | `rm_stats_brown_forsythe` / `rm_stats_brown_forsythe_f32` | `LeveneResult` |
| `bartlett` / `bartlett_f32` | `rm_stats_bartlett` / `rm_stats_bartlett_f32` | `BartlettResult` |
| `bartlett_from_summary` / `bartlett_from_summary_f32` | `rm_stats_bartlett_from_summary` / `rm_stats_bartlett_from_summary_f32` | `BartlettResult` |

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

## Missing: running percentiles and histograms

This language does not have `RunningHistogram`, `QuantileSketch` or `push_slice_skipping` yet. Go and JavaScript have them.
