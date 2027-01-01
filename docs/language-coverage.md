# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
