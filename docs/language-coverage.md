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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
