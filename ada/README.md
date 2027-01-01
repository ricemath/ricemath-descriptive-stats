# Ada statistics API

The native child packages are generic over the floating type.
Instantiate a package with `Long_Float` or `Float`. Errors are returned as `Fault`.

The main guide is [the Ada package guide](../docs/ada.md).

| C header name | Ada operation | Replay test |
| --- | --- | --- |
| `anderson_darling_k_sample` | `Ecdf.Anderson_Darling_K_Sample` | `tests/check_ecdf.adb` |
| `anderson_darling_one_sample` | `Ecdf.Anderson_Darling_One_Sample` | `tests/check_ecdf.adb` |
| `anderson_darling_sf` | `Ecdf.Anderson_Darling_Sf` | `tests/check_ecdf.adb` |
| `anderson_darling_sf_at` | `Ecdf.Anderson_Darling_Sf_At` | `tests/check_ecdf.adb` |
| `brown_forsythe` | `Hypothesis.Brown_Forsythe` | `tests/check_hypothesis.adb` |
| `compare_paired` | `Whole_Task.Compare_Paired` | `tests/check_whole_task.adb` |
| `compare_two_groups` | `Whole_Task.Compare_Two_Groups` | `tests/check_whole_task.adb` |
| `describe_sample` | `Whole_Task.Describe_Sample` | `tests/check_whole_task.adb` |
| `exponential_moments_count` | `Streaming.Size for Exponential_Moments` | `tests/check_streaming.adb` |
| `exponential_moments_init` | `Streaming.Create for Exponential_Moments` | `tests/check_streaming.adb` |
| `exponential_moments_mean` | `Streaming.Mean for Exponential_Moments` | `tests/check_streaming.adb` |
| `exponential_moments_push` | `Streaming.Push for Exponential_Moments` | `tests/check_streaming.adb` |
| `exponential_moments_push_array` | `Streaming.Push_Slice for Exponential_Moments` | `tests/check_streaming.adb` |
| `exponential_moments_standard_deviation` | `Streaming.Standard_Deviation for Exponential_Moments` | `tests/check_streaming.adb` |
| `exponential_moments_variance` | `Streaming.Variance for Exponential_Moments` | `tests/check_streaming.adb` |
| `fit_work_len` | `Regression.Fit_Work_Len` | `tests/check_regression.adb` |
| `kruskal_wallis` | `Hypothesis.Kruskal_Wallis` | `tests/check_hypothesis.adb` |
| `levene` | `Hypothesis.Levene` | `tests/check_hypothesis.adb` |
| `linear_band` | `Regression.Linear_Band` | `tests/check_regression.adb` |
| `linear_fit` | `Regression.Linear_Fit` | `tests/check_regression.adb` |
| `linear_fit_origin` | `Regression.Linear_Fit_Origin` | `tests/check_regression.adb` |
| `linear_fit_weighted` | `Regression.Linear_Fit_Weighted` | `tests/check_regression.adb` |
| `multi_fit` | `Regression.Multi_Fit` | `tests/check_regression.adb` |
| `poly_fit` | `Regression.Poly_Fit` | `tests/check_regression.adb` |
| `running_covariance_correlation` | `Streaming.Correlation for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_count` | `Streaming.Size for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_covariance` | `Streaming.Covariance for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_init` | `Streaming.Reset for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_intercept` | `Streaming.Intercept for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_merge` | `Streaming.Merge for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_push` | `Streaming.Push for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_push_array` | `Streaming.Push_Slice for Running_Covariance` | `tests/check_streaming.adb` |
| `running_covariance_slope` | `Streaming.Slope for Running_Covariance` | `tests/check_streaming.adb` |
| `running_histogram_init` | `Histogram.Create for Running_Histogram` | `tests/check_histogram.adb` |
| `running_histogram_merge` | `Histogram.Merge for Running_Histogram` | `tests/check_histogram.adb` |
| `running_histogram_push_array` | `Histogram.Push_Slice for Running_Histogram` | `tests/check_histogram.adb` |
| `running_histogram_push_array_skipping` | `Histogram.Push_Slice_Skipping for Running_Histogram` | `tests/check_histogram.adb` |
| `running_histogram_quantile_bins` | `Histogram.Quantile_Bins for Running_Histogram` | `tests/check_histogram.adb` |
| `running_moments_count` | `Streaming.Size for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_init` | `Streaming.Reset for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_kurtosis` | `Streaming.Kurtosis for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_max` | `Streaming.Maximum for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_mean` | `Streaming.Mean for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_merge` | `Streaming.Merge for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_min` | `Streaming.Minimum for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_push` | `Streaming.Push for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_push_array` | `Streaming.Push_Slice for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_skewness` | `Streaming.Skewness for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_standard_deviation` | `Streaming.Standard_Deviation for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_standard_error` | `Streaming.Standard_Error for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_variance` | `Streaming.Variance for Running_Moments` | `tests/check_streaming.adb` |
| `running_moments_variance_population` | `Streaming.Variance_Population for Running_Moments` | `tests/check_streaming.adb` |
| `running_sketch_init` | `Histogram.Create for Running_Sketch` | `tests/check_histogram.adb` |
| `running_sketch_merge` | `Histogram.Merge for Running_Sketch` | `tests/check_histogram.adb` |
| `running_sketch_push_array` | `Histogram.Push_Slice for Running_Sketch` | `tests/check_histogram.adb` |
| `running_sketch_push_array_skipping` | `Histogram.Push_Slice_Skipping for Running_Sketch` | `tests/check_histogram.adb` |
| `running_sketch_quantile` | `Histogram.Quantile for Running_Sketch` | `tests/check_histogram.adb` |
| `running_weighted_count` | `Streaming.Size for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_init` | `Streaming.Reset for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_mean` | `Streaming.Mean for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_merge` | `Streaming.Merge for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_push` | `Streaming.Push for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_push_array` | `Streaming.Push_Slice for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_sum_of_weights` | `Streaming.Sum_Of_Weights for Running_Weighted` | `tests/check_streaming.adb` |
| `running_weighted_variance` | `Streaming.Variance for Running_Weighted` | `tests/check_streaming.adb` |
| `theil_sen` | `Regression.Theil_Sen` | `tests/check_regression.adb` |
| `theil_sen_work_len` | `Regression.Theil_Sen_Work_Len` | `tests/check_regression.adb` |

Regression returns coefficient errors, covariance, residual spread and degrees of freedom.
`Poly_Fit` and `Multi_Fit` write caller-owned output vectors.
`Describe_Sample` includes optional shape values through `Has_Skewness` and `Has_Kurtosis`.
`Compare_Paired` uses after minus before. Its effect interval is a normal approximation.
`Histogram.Create` owns copies of the edges and counters; no borrowed pointers remain.

`Histogram.Running_Sketch` owns its counters. Capacity is twice the number of
bins per sign plus five counters for zero and values outside the covered range.
`Bound_Holds` states whether the relative error bound applies to a quantile.
