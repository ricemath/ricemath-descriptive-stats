# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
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
=======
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
>>>>>>> 814e61f8152c8c360af2bd46cf9729155537850e

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
