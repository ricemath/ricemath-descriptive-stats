# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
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
