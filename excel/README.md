# Excel Office.js

The [Excel guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) documents installation, worksheet formulas, errors and examples.

| Formula | Result |
| --- | --- |
| `STATS.COMPARE_PAIRED` | One row: `count`, `mean_difference`, `sd_difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `effect_dz`, `dz_low`, `dz_high`. |
| `STATS.COMPARE_TWO_GROUPS` | One row: `count_x`, `count_y`, `mean_x`, `mean_y`, `difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `cohen_d`, `hedges_g`, `g_low`, `g_high`. |
| `STATS.DESCRIBE_SAMPLE` | One row: `count`, `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr`, `skewness`, `kurtosis`. |

The formulas flatten ranges in row order and preserve inputs. Paired differences are after minus before. Undefined skewness and kurtosis become `#N/A` cells.

Running accumulators require persistent mutable objects, which worksheet formulas cannot retain or pass. Their operations are documented individually in [language coverage](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/language-coverage.md). Work-buffer length helpers also have no worksheet counterpart because the WebAssembly wrapper owns those buffers.

Running moments, weighted moments and quantile sketches have the same state limitation. `STATS.THEIL_SEN` allocates its slope work buffer internally through WebAssembly; worksheet callers supply no work buffer. The individual operations and `theil_sen_work_len` are listed in language coverage.
