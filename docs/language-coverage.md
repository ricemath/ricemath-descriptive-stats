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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
