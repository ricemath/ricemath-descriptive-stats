# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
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

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
