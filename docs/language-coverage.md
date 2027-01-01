# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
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
