## Count tests and p-value adjustments

These methods take counts and p-values. The plain call comes first. `double` and `float` overloads exist for each; the `float` forms of the tests that return no value end in `F32`.

- `Stats.ChiSquareGof(observed, expected, estimatedParameters)`, `Stats.ChiSquareGofUniform(observed)`, `Stats.ChiSquareIndependence(table, rows, cols, yates)`: chi-square tests of counts. Result: `CategoricalTest` with `Statistic`, `Df`, `PValue` and `MinExpected`, all unitless.
- `Stats.GTestGof(observed, expected, estimatedParameters)`, `Stats.GTestIndependence(table, rows, cols)`: G tests, same result.
- `Stats.ExpectedCounts(table, rows, cols, output)`: expected counts, written to `output` (rows times cols values).
- `Stats.CramersV(table, rows, cols)`, `Stats.PhiCoefficient(a, b, c, d)`: association measures, unitless.
- `Stats.Mcnemar(b, c, exact)`: McNemar test of the discordant counts. Result: `TestResult`.
- `Stats.PAdjust(p, method, output)`: adjusted p-values. `method` is an `AdjustMethod`: `Bonferroni`, `Sidak`, `Holm`, `HolmSidak`, `Hochberg`, `BenjaminiHochberg`, `BenjaminiYekutieli`.
- `Stats.Reject(p, alpha, method, flags)`: writes 1 or 0 to `flags` and returns the number of rejected tests.

A table is a flat row-major `ulong` span with its row and column counts. Each method throws `StatsException` when the library rejects the call (for example a p-value above 1, or a table with one row).

```csharp
var t = Stats.ChiSquareGofUniform([10, 20, 30]);
Console.WriteLine($"{t.Statistic:0.####} {t.Df:0.####}");
var adjusted = new double[4];
Stats.PAdjust([0.01, 0.04, 0.03, 0.005], AdjustMethod.Holm, adjusted);
Console.WriteLine(string.Join(" ", adjusted.Select(a => a.ToString("0.####", CultureInfo.InvariantCulture))));
```

Output:

```text
10 2
0.03 0.06 0.06 0.02
```


## Streaming classes

Four classes hold a running state that the object owns (a C struct of 64 bytes, no handle): `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments`, each with an `F32` twin for `float`. The constructor calls `init`; `Push`, `PushArray`, `Merge` and one getter per result follow. They are made by `csharp/generate_streaming.py`. A bad value raises `StatsException`. Two more classes keep a running histogram and a quantile sketch: `RunningHistogram` and `QuantileSketch`, each with an `F32` twin. They are written by hand, not generated, because the state points to count buffers that the object owns and keeps alive. `PushArray` adds a whole array, `PushArraySkipping` adds the finite values and returns how many it skipped, `merge` joins two objects with equal setup, and `QuantileBins` and `Quantile` read a percentile.

- `rm_stats_running_moments_init`
- `rm_stats_running_moments_init_f32`
- `rm_stats_running_moments_push`
- `rm_stats_running_moments_push_f32`
- `rm_stats_running_moments_push_array`
- `rm_stats_running_moments_push_array_f32`
- `rm_stats_running_moments_merge`
- `rm_stats_running_moments_merge_f32`
- `rm_stats_running_moments_count`
- `rm_stats_running_moments_count_f32`
- `rm_stats_running_moments_mean`
- `rm_stats_running_moments_mean_f32`
- `rm_stats_running_moments_variance`
- `rm_stats_running_moments_variance_f32`
- `rm_stats_running_moments_variance_population`
- `rm_stats_running_moments_variance_population_f32`
- `rm_stats_running_moments_standard_deviation`
- `rm_stats_running_moments_standard_deviation_f32`
- `rm_stats_running_moments_standard_error`
- `rm_stats_running_moments_standard_error_f32`
- `rm_stats_running_moments_min`
- `rm_stats_running_moments_min_f32`
- `rm_stats_running_moments_max`
- `rm_stats_running_moments_max_f32`
- `rm_stats_running_moments_skewness`
- `rm_stats_running_moments_skewness_f32`
- `rm_stats_running_moments_kurtosis`
- `rm_stats_running_moments_kurtosis_f32`
- `rm_stats_running_weighted_init`
- `rm_stats_running_weighted_init_f32`
- `rm_stats_running_weighted_push`
- `rm_stats_running_weighted_push_f32`
- `rm_stats_running_weighted_push_array`
- `rm_stats_running_weighted_push_array_f32`
- `rm_stats_running_weighted_merge`
- `rm_stats_running_weighted_merge_f32`
- `rm_stats_running_weighted_count`
- `rm_stats_running_weighted_count_f32`
- `rm_stats_running_weighted_sum_of_weights`
- `rm_stats_running_weighted_sum_of_weights_f32`
- `rm_stats_running_weighted_mean`
- `rm_stats_running_weighted_mean_f32`
- `rm_stats_running_weighted_variance`
- `rm_stats_running_weighted_variance_f32`
- `rm_stats_running_covariance_init`
- `rm_stats_running_covariance_init_f32`
- `rm_stats_running_covariance_push`
- `rm_stats_running_covariance_push_f32`
- `rm_stats_running_covariance_push_array`
- `rm_stats_running_covariance_push_array_f32`
- `rm_stats_running_covariance_merge`
- `rm_stats_running_covariance_merge_f32`
- `rm_stats_running_covariance_count`
- `rm_stats_running_covariance_count_f32`
- `rm_stats_running_covariance_covariance`
- `rm_stats_running_covariance_covariance_f32`
- `rm_stats_running_covariance_correlation`
- `rm_stats_running_covariance_correlation_f32`
- `rm_stats_running_covariance_slope`
- `rm_stats_running_covariance_slope_f32`
- `rm_stats_running_covariance_intercept`
- `rm_stats_running_covariance_intercept_f32`
- `rm_stats_exponential_moments_init`
- `rm_stats_exponential_moments_init_f32`
- `rm_stats_exponential_moments_push`
- `rm_stats_exponential_moments_push_f32`
- `rm_stats_exponential_moments_push_array`
- `rm_stats_exponential_moments_push_array_f32`
- `rm_stats_exponential_moments_count`
- `rm_stats_exponential_moments_count_f32`
- `rm_stats_exponential_moments_mean`
- `rm_stats_exponential_moments_mean_f32`
- `rm_stats_exponential_moments_variance`
- `rm_stats_exponential_moments_variance_f32`
- `rm_stats_exponential_moments_standard_deviation`
- `rm_stats_exponential_moments_standard_deviation_f32`
- `rm_stats_running_histogram_init`
- `rm_stats_running_histogram_init_f32`
- `rm_stats_running_histogram_merge`
- `rm_stats_running_histogram_merge_f32`
- `rm_stats_running_histogram_push_array`
- `rm_stats_running_histogram_push_array_f32`
- `rm_stats_running_histogram_push_array_skipping`
- `rm_stats_running_histogram_push_array_skipping_f32`
- `rm_stats_running_histogram_quantile_bins`
- `rm_stats_running_histogram_quantile_bins_f32`
- `rm_stats_running_sketch_init`
- `rm_stats_running_sketch_init_f32`
- `rm_stats_running_sketch_merge`
- `rm_stats_running_sketch_merge_f32`
- `rm_stats_running_sketch_push_array`
- `rm_stats_running_sketch_push_array_f32`
- `rm_stats_running_sketch_push_array_skipping`
- `rm_stats_running_sketch_push_array_skipping_f32`
- `rm_stats_running_sketch_quantile`
- `rm_stats_running_sketch_quantile_f32`

## Missing: running percentiles and histograms

This language does not have `RunningHistogram`, `QuantileSketch` or `push_slice_skipping` yet. Go and JavaScript have them.


## Release notes

Version 0.1.2 provides all 36 statistical operations in double and float precision,
with record structs for test and interval results and one exception type with the C error detail.

More about C# and .NET: https://github.com/ricemath/ricemath-descriptive-stats/tree/main/csharp

