# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
