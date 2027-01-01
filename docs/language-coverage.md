# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
| ada | exponential_moments_count | the name is Streaming.Size for Exponential_Moments |
| ada | exponential_moments_init | the name is Streaming.Create for Exponential_Moments |
| ada | exponential_moments_mean | the name is Streaming.Mean for Exponential_Moments |
| ada | exponential_moments_push | the name is Streaming.Push for Exponential_Moments |
| ada | exponential_moments_push_array | the name is Streaming.Push_Slice for Exponential_Moments |
| ada | exponential_moments_standard_deviation | the name is Streaming.Standard_Deviation for Exponential_Moments |
| ada | exponential_moments_variance | the name is Streaming.Variance for Exponential_Moments |
| ada | running_covariance_correlation | the name is Streaming.Correlation for Running_Covariance |
| ada | running_covariance_count | the name is Streaming.Size for Running_Covariance |
| ada | running_covariance_covariance | the name is Streaming.Covariance for Running_Covariance |
| ada | running_covariance_init | the name is Streaming.Reset for Running_Covariance |
| ada | running_covariance_intercept | the name is Streaming.Intercept for Running_Covariance |
| ada | running_covariance_merge | the name is Streaming.Merge for Running_Covariance |
| ada | running_covariance_push | the name is Streaming.Push for Running_Covariance |
| ada | running_covariance_push_array | the name is Streaming.Push_Slice for Running_Covariance |
| ada | running_covariance_slope | the name is Streaming.Slope for Running_Covariance |
| ada | running_histogram_init | the name is Histogram.Create for Running_Histogram |
| ada | running_histogram_merge | the name is Histogram.Merge for Running_Histogram |
| ada | running_histogram_push_array | the name is Histogram.Push_Slice for Running_Histogram |
| ada | running_histogram_push_array_skipping | the name is Histogram.Push_Slice_Skipping for Running_Histogram |
| ada | running_histogram_quantile_bins | the name is Histogram.Quantile_Bins for Running_Histogram |
| ada | running_moments_count | the name is Streaming.Size for Running_Moments |
| ada | running_moments_init | the name is Streaming.Reset for Running_Moments |
| ada | running_moments_kurtosis | the name is Streaming.Kurtosis for Running_Moments |
| ada | running_moments_max | the name is Streaming.Maximum for Running_Moments |
| ada | running_moments_mean | the name is Streaming.Mean for Running_Moments |
| ada | running_moments_merge | the name is Streaming.Merge for Running_Moments |
| ada | running_moments_min | the name is Streaming.Minimum for Running_Moments |
| ada | running_moments_push | the name is Streaming.Push for Running_Moments |
| ada | running_moments_push_array | the name is Streaming.Push_Slice for Running_Moments |
| ada | running_moments_skewness | the name is Streaming.Skewness for Running_Moments |
| ada | running_moments_standard_deviation | the name is Streaming.Standard_Deviation for Running_Moments |
| ada | running_moments_standard_error | the name is Streaming.Standard_Error for Running_Moments |
| ada | running_moments_variance | the name is Streaming.Variance for Running_Moments |
| ada | running_moments_variance_population | the name is Streaming.Variance_Population for Running_Moments |
| ada | running_sketch_init | the name is Histogram.Create for Running_Sketch |
| ada | running_sketch_merge | the name is Histogram.Merge for Running_Sketch |
| ada | running_sketch_push_array | the name is Histogram.Push_Slice for Running_Sketch |
| ada | running_sketch_push_array_skipping | the name is Histogram.Push_Slice_Skipping for Running_Sketch |
| ada | running_sketch_quantile | the name is Histogram.Quantile for Running_Sketch |
| ada | running_weighted_count | the name is Streaming.Size for Running_Weighted |
| ada | running_weighted_init | the name is Streaming.Reset for Running_Weighted |
| ada | running_weighted_mean | the name is Streaming.Mean for Running_Weighted |
| ada | running_weighted_merge | the name is Streaming.Merge for Running_Weighted |
| ada | running_weighted_push | the name is Streaming.Push for Running_Weighted |
| ada | running_weighted_push_array | the name is Streaming.Push_Slice for Running_Weighted |
| ada | running_weighted_sum_of_weights | the name is Streaming.Sum_Of_Weights for Running_Weighted |
| ada | running_weighted_variance | the name is Streaming.Variance for Running_Weighted |
| excel | exponential_moments_count | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | exponential_moments_init | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | exponential_moments_mean | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | exponential_moments_push | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | exponential_moments_push_array | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | exponential_moments_standard_deviation | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | exponential_moments_variance | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | fit_work_len | The WebAssembly wrapper allocates the polynomial and multiple-fit work buffers internally; Office.js formulas accept no caller-owned work buffer, so its C buffer capacity has no worksheet counterpart. |
| excel | ks_one_sample_work_len | The WebAssembly wrapper allocates the exact KS matrix internally; Office.js KS_ONE_SAMPLE accepts no caller-owned matrix buffer, so its C buffer capacity has no worksheet counterpart. |
| excel | running_covariance_correlation | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_count | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_covariance | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_init | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_intercept | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_merge | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_push | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_push_array | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_covariance_slope | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_histogram_init | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_histogram_merge | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_histogram_push_array | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_histogram_push_array_skipping | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_histogram_quantile_bins | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_moments_count | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md, Running statistics). |
| excel | running_moments_init | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_kurtosis | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_max | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_mean | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_merge | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_min | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_push | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_push_array | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_skewness | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_standard_deviation | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_standard_error | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_variance | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_moments_variance_population | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_sketch_init | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_sketch_merge | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_sketch_push_array | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_sketch_push_array_skipping | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_sketch_quantile | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_count | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_init | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_mean | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_merge | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_push | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_push_array | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_sum_of_weights | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | running_weighted_variance | This operation requires a persistent mutable accumulator; Office.js worksheet functions return results from cell inputs and cannot retain or pass that accumulator. Use batch functions on ranges (docs/excel.md). |
| excel | theil_sen_work_len | The WebAssembly wrapper allocates the Theil-Sen slope work buffer internally; Office.js THEIL_SEN accepts no caller-owned work buffer, so its C buffer capacity has no worksheet counterpart. |
| excel-xll | exponential_moments_count | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | exponential_moments_init | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | exponential_moments_mean | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | exponential_moments_push | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | exponential_moments_push_array | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | exponential_moments_standard_deviation | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | exponential_moments_variance | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_correlation | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_count | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_covariance | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_init | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_intercept | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_merge | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_push | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_push_array | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_covariance_slope | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_histogram_init | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_histogram_merge | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_histogram_push_array | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_histogram_push_array_skipping | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_histogram_quantile_bins | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_count | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_init | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_kurtosis | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_max | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_mean | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_merge | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_min | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_push | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_push_array | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_skewness | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_standard_deviation | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_standard_error | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_variance | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_moments_variance_population | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_sketch_init | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_sketch_merge | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_sketch_push_array | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_sketch_push_array_skipping | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_sketch_quantile | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_count | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_init | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_mean | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_merge | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_push | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_push_array | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_sum_of_weights | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| excel-xll | running_weighted_variance | Requires caller-owned mutable C state; worksheet UDF arguments are copied numeric cells and cannot retain or mutate that state across recalculations. |
| go | exponential_moments_count | the name is ExponentialMoments.Count |
| go | exponential_moments_init | the name is NewExponentialMoments |
| go | exponential_moments_mean | the name is ExponentialMoments.Mean |
| go | exponential_moments_push | the name is ExponentialMoments.Push |
| go | exponential_moments_push_array | the name is ExponentialMoments.PushSlice |
| go | exponential_moments_standard_deviation | the name is ExponentialMoments.StandardDeviation |
| go | exponential_moments_variance | the name is ExponentialMoments.Variance |
| go | running_covariance_correlation | the name is RunningCovariance.Correlation |
| go | running_covariance_count | the name is RunningCovariance.Count |
| go | running_covariance_covariance | the name is RunningCovariance.Covariance |
| go | running_covariance_init | the name is NewRunningCovariance |
| go | running_covariance_intercept | the name is RunningCovariance.Intercept |
| go | running_covariance_merge | the name is RunningCovariance.Merge |
| go | running_covariance_push | the name is RunningCovariance.Push |
| go | running_covariance_push_array | the name is RunningCovariance.PushSlice |
| go | running_covariance_slope | the name is RunningCovariance.Slope |
| go | running_histogram_init | the name is NewRunningHistogram |
| go | running_histogram_merge | the name is RunningHistogram.Merge |
| go | running_histogram_push_array | the name is RunningHistogram.PushSlice |
| go | running_histogram_push_array_skipping | the name is RunningHistogram.PushSliceSkipping |
| go | running_histogram_quantile_bins | the name is RunningHistogram.QuantileBins |
| go | running_moments_count | the name is RunningMoments.Count |
| go | running_moments_init | the name is NewRunningMoments |
| go | running_moments_kurtosis | the name is RunningMoments.Kurtosis |
| go | running_moments_max | the name is RunningMoments.Max |
| go | running_moments_mean | the name is RunningMoments.Mean |
| go | running_moments_merge | the name is RunningMoments.Merge |
| go | running_moments_min | the name is RunningMoments.Min |
| go | running_moments_push | the name is RunningMoments.Push |
| go | running_moments_push_array | the name is RunningMoments.PushSlice |
| go | running_moments_skewness | the name is RunningMoments.Skewness |
| go | running_moments_standard_deviation | the name is RunningMoments.StandardDeviation |
| go | running_moments_standard_error | the name is RunningMoments.StandardError |
| go | running_moments_variance | the name is RunningMoments.Variance |
| go | running_moments_variance_population | the name is RunningMoments.VariancePopulation |
| go | running_sketch_init | the name is NewQuantileSketch |
| go | running_sketch_merge | the name is QuantileSketch.Merge |
| go | running_sketch_push_array | the name is QuantileSketch.PushSlice |
| go | running_sketch_push_array_skipping | the name is QuantileSketch.PushSliceSkipping |
| go | running_sketch_quantile | the name is QuantileSketch.Quantile |
| go | running_weighted_count | the name is RunningWeighted.Count |
| go | running_weighted_init | the name is NewRunningWeighted |
| go | running_weighted_mean | the name is RunningWeighted.Mean |
| go | running_weighted_merge | the name is RunningWeighted.Merge |
| go | running_weighted_push | the name is RunningWeighted.Push |
| go | running_weighted_push_array | the name is RunningWeighted.PushSlice |
| go | running_weighted_sum_of_weights | the name is RunningWeighted.SumOfWeights |
| go | running_weighted_variance | the name is RunningWeighted.Variance |
| java | running_histogram_init | the name is RunningHistogram(double[] edges) |
| java | running_histogram_merge | the name is RunningHistogram.merge |
| java | running_histogram_push_array | the name is RunningHistogram.pushArray |
| java | running_histogram_push_array_skipping | the name is RunningHistogram.pushArraySkipping |
| java | running_histogram_quantile_bins | the name is RunningHistogram.quantileBins |
| java | running_sketch_init | the name is QuantileSketch(double relativeError, double minAbs, int length) |
| java | running_sketch_merge | the name is QuantileSketch.merge |
| java | running_sketch_push_array | the name is QuantileSketch.pushArray |
| java | running_sketch_push_array_skipping | the name is QuantileSketch.pushArraySkipping |
| java | running_sketch_quantile | the name is QuantileSketch.quantile |
| matlab | exponential_moments_count | the name is ricemath.stats.exponential_moments.count |
| matlab | exponential_moments_init | the name is ricemath.stats.exponential_moments |
| matlab | exponential_moments_mean | the name is ricemath.stats.exponential_moments.mean |
| matlab | exponential_moments_push | the name is ricemath.stats.exponential_moments.push |
| matlab | exponential_moments_push_array | the name is ricemath.stats.exponential_moments.push_array |
| matlab | exponential_moments_standard_deviation | the name is ricemath.stats.exponential_moments.standard_deviation |
| matlab | exponential_moments_variance | the name is ricemath.stats.exponential_moments.variance |
| matlab | fit_work_len | the gateway sizes its work buffers itself with mxCalloc, so a caller has no length to ask for |
| matlab | ks_one_sample_work_len | the gateway sizes its work buffers itself with mxCalloc, so a caller has no length to ask for |
| matlab | running_covariance_correlation | the name is ricemath.stats.running_covariance.correlation |
| matlab | running_covariance_count | the name is ricemath.stats.running_covariance.count |
| matlab | running_covariance_covariance | the name is ricemath.stats.running_covariance.covariance |
| matlab | running_covariance_init | the name is ricemath.stats.running_covariance |
| matlab | running_covariance_intercept | the name is ricemath.stats.running_covariance.intercept |
| matlab | running_covariance_merge | the name is ricemath.stats.running_covariance.merge |
| matlab | running_covariance_push | the name is ricemath.stats.running_covariance.push |
| matlab | running_covariance_push_array | the name is ricemath.stats.running_covariance.push_array |
| matlab | running_covariance_slope | the name is ricemath.stats.running_covariance.slope |
| matlab | running_moments_count | the name is ricemath.stats.running_moments.count |
| matlab | running_moments_init | the name is ricemath.stats.running_moments |
| matlab | running_moments_kurtosis | the name is ricemath.stats.running_moments.kurtosis |
| matlab | running_moments_max | the name is ricemath.stats.running_moments.max |
| matlab | running_moments_mean | the name is ricemath.stats.running_moments.mean |
| matlab | running_moments_merge | the name is ricemath.stats.running_moments.merge |
| matlab | running_moments_min | the name is ricemath.stats.running_moments.min |
| matlab | running_moments_push | the name is ricemath.stats.running_moments.push |
| matlab | running_moments_push_array | the name is ricemath.stats.running_moments.push_array |
| matlab | running_moments_skewness | the name is ricemath.stats.running_moments.skewness |
| matlab | running_moments_standard_deviation | the name is ricemath.stats.running_moments.standard_deviation |
| matlab | running_moments_standard_error | the name is ricemath.stats.running_moments.standard_error |
| matlab | running_moments_variance | the name is ricemath.stats.running_moments.variance |
| matlab | running_moments_variance_population | the name is ricemath.stats.running_moments.variance_population |
| matlab | running_weighted_count | the name is ricemath.stats.running_weighted.count |
| matlab | running_weighted_init | the name is ricemath.stats.running_weighted |
| matlab | running_weighted_mean | the name is ricemath.stats.running_weighted.mean |
| matlab | running_weighted_merge | the name is ricemath.stats.running_weighted.merge |
| matlab | running_weighted_push | the name is ricemath.stats.running_weighted.push |
| matlab | running_weighted_push_array | the name is ricemath.stats.running_weighted.push_array |
| matlab | running_weighted_sum_of_weights | the name is ricemath.stats.running_weighted.sum_of_weights |
| matlab | running_weighted_variance | the name is ricemath.stats.running_weighted.variance |
| matlab | theil_sen_work_len | the gateway sizes and allocates the Theil–Sen work buffer internally, so callers pass only samples and the confidence level |
| perl | exponential_moments_count | the name is Math::RiceMath::Stats::ExponentialMoments->count |
| perl | exponential_moments_init | the name is Math::RiceMath::Stats::ExponentialMoments->new |
| perl | exponential_moments_mean | the name is Math::RiceMath::Stats::ExponentialMoments->mean |
| perl | exponential_moments_push | the name is Math::RiceMath::Stats::ExponentialMoments->push |
| perl | exponential_moments_push_array | the name is Math::RiceMath::Stats::ExponentialMoments->push_array |
| perl | exponential_moments_standard_deviation | the name is Math::RiceMath::Stats::ExponentialMoments->standard_deviation |
| perl | exponential_moments_variance | the name is Math::RiceMath::Stats::ExponentialMoments->variance |
| perl | running_covariance_correlation | the name is Math::RiceMath::Stats::RunningCovariance->correlation |
| perl | running_covariance_count | the name is Math::RiceMath::Stats::RunningCovariance->count |
| perl | running_covariance_covariance | the name is Math::RiceMath::Stats::RunningCovariance->covariance |
| perl | running_covariance_init | the name is Math::RiceMath::Stats::RunningCovariance->new |
| perl | running_covariance_intercept | the name is Math::RiceMath::Stats::RunningCovariance->intercept |
| perl | running_covariance_merge | the name is Math::RiceMath::Stats::RunningCovariance->merge |
| perl | running_covariance_push | the name is Math::RiceMath::Stats::RunningCovariance->push |
| perl | running_covariance_push_array | the name is Math::RiceMath::Stats::RunningCovariance->push_array |
| perl | running_covariance_slope | the name is Math::RiceMath::Stats::RunningCovariance->slope |
| perl | running_moments_count | the name is Math::RiceMath::Stats::RunningMoments->count |
| perl | running_moments_init | the name is Math::RiceMath::Stats::RunningMoments->new |
| perl | running_moments_kurtosis | the name is Math::RiceMath::Stats::RunningMoments->kurtosis |
| perl | running_moments_max | the name is Math::RiceMath::Stats::RunningMoments->max |
| perl | running_moments_mean | the name is Math::RiceMath::Stats::RunningMoments->mean |
| perl | running_moments_merge | the name is Math::RiceMath::Stats::RunningMoments->merge |
| perl | running_moments_min | the name is Math::RiceMath::Stats::RunningMoments->min |
| perl | running_moments_push | the name is Math::RiceMath::Stats::RunningMoments->push |
| perl | running_moments_push_array | the name is Math::RiceMath::Stats::RunningMoments->push_array |
| perl | running_moments_skewness | the name is Math::RiceMath::Stats::RunningMoments->skewness |
| perl | running_moments_standard_deviation | the name is Math::RiceMath::Stats::RunningMoments->standard_deviation |
| perl | running_moments_standard_error | the name is Math::RiceMath::Stats::RunningMoments->standard_error |
| perl | running_moments_variance | the name is Math::RiceMath::Stats::RunningMoments->variance |
| perl | running_moments_variance_population | the name is Math::RiceMath::Stats::RunningMoments->variance_population |
| perl | running_weighted_count | the name is Math::RiceMath::Stats::RunningWeighted->count |
| perl | running_weighted_init | the name is Math::RiceMath::Stats::RunningWeighted->new |
| perl | running_weighted_mean | the name is Math::RiceMath::Stats::RunningWeighted->mean |
| perl | running_weighted_merge | the name is Math::RiceMath::Stats::RunningWeighted->merge |
| perl | running_weighted_push | the name is Math::RiceMath::Stats::RunningWeighted->push |
| perl | running_weighted_push_array | the name is Math::RiceMath::Stats::RunningWeighted->push_array |
| perl | running_weighted_sum_of_weights | the name is Math::RiceMath::Stats::RunningWeighted->sum_of_weights |
| perl | running_weighted_variance | the name is Math::RiceMath::Stats::RunningWeighted->variance |
| r | exponential_moments_count | the name is `rm_exponential_moments(alpha)$count` |
| r | exponential_moments_init | the name is `rm_exponential_moments(alpha)`, the constructor |
| r | exponential_moments_mean | the name is `rm_exponential_moments(alpha)$mean` |
| r | exponential_moments_push | the name is `rm_exponential_moments(alpha)$push` |
| r | exponential_moments_push_array | the name is `rm_exponential_moments(alpha)$push_array` |
| r | exponential_moments_standard_deviation | the name is `rm_exponential_moments(alpha)$standard_deviation` |
| r | exponential_moments_variance | the name is `rm_exponential_moments(alpha)$variance` |
| r | running_covariance_correlation | the name is `rm_running_covariance()$correlation` |
| r | running_covariance_count | the name is `rm_running_covariance()$count` |
| r | running_covariance_covariance | the name is `rm_running_covariance()$covariance` |
| r | running_covariance_init | the name is `rm_running_covariance()`, the constructor |
| r | running_covariance_intercept | the name is `rm_running_covariance()$intercept` |
| r | running_covariance_merge | the name is `rm_running_covariance()$merge` |
| r | running_covariance_push | the name is `rm_running_covariance()$push` |
| r | running_covariance_push_array | the name is `rm_running_covariance()$push_array` |
| r | running_covariance_slope | the name is `rm_running_covariance()$slope` |
| r | running_moments_count | the name is `rm_running_moments()$count` |
| r | running_moments_init | the name is `rm_running_moments()`, the constructor |
| r | running_moments_kurtosis | the name is `rm_running_moments()$kurtosis` |
| r | running_moments_max | the name is `rm_running_moments()$max` |
| r | running_moments_mean | the name is `rm_running_moments()$mean` |
| r | running_moments_merge | the name is `rm_running_moments()$merge` |
| r | running_moments_min | the name is `rm_running_moments()$min` |
| r | running_moments_push | the name is `rm_running_moments()$push` |
| r | running_moments_push_array | the name is `rm_running_moments()$push_array` |
| r | running_moments_skewness | the name is `rm_running_moments()$skewness` |
| r | running_moments_standard_deviation | the name is `rm_running_moments()$standard_deviation` |
| r | running_moments_standard_error | the name is `rm_running_moments()$standard_error` |
| r | running_moments_variance | the name is `rm_running_moments()$variance` |
| r | running_moments_variance_population | the name is `rm_running_moments()$variance_population` |
| r | running_weighted_count | the name is `rm_running_weighted()$count` |
| r | running_weighted_init | the name is `rm_running_weighted()`, the constructor |
| r | running_weighted_mean | the name is `rm_running_weighted()$mean` |
| r | running_weighted_merge | the name is `rm_running_weighted()$merge` |
| r | running_weighted_push | the name is `rm_running_weighted()$push` |
| r | running_weighted_push_array | the name is `rm_running_weighted()$push_array` |
| r | running_weighted_sum_of_weights | the name is `rm_running_weighted()$sum_of_weights` |
| r | running_weighted_variance | the name is `rm_running_weighted()$variance` |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
