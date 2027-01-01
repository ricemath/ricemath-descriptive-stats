# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
| go | exponential_moments_count | the name is ExponentialMoments.Count |
| go | exponential_moments_init | the name is NewExponentialMoments |
| go | exponential_moments_mean | the name is ExponentialMoments.Mean |
| go | exponential_moments_push | the name is ExponentialMoments.Push |
| go | exponential_moments_push_array | the name is ExponentialMoments.PushSlice |
| go | exponential_moments_standard_deviation | the name is ExponentialMoments.StandardDeviation |
| go | exponential_moments_variance | the name is ExponentialMoments.Variance |
| go | running_covariance_correlation | the name is RunningCovariance.Correlation |
| go | running_covariance_count | the name is RunningCovariance.Count |
| go | running_covariance_covariance | the name is RunningCovariance.Covariance |
| go | running_covariance_init | the name is NewRunningCovariance |
| go | running_covariance_intercept | the name is RunningCovariance.Intercept |
| go | running_covariance_merge | the name is RunningCovariance.Merge |
| go | running_covariance_push | the name is RunningCovariance.Push |
| go | running_covariance_push_array | the name is RunningCovariance.PushSlice |
| go | running_covariance_slope | the name is RunningCovariance.Slope |
| go | running_histogram_init | the name is NewRunningHistogram |
| go | running_histogram_merge | the name is RunningHistogram.Merge |
| go | running_histogram_push_array | the name is RunningHistogram.PushSlice |
| go | running_histogram_push_array_skipping | the name is RunningHistogram.PushSliceSkipping |
| go | running_histogram_quantile_bins | the name is RunningHistogram.QuantileBins |
| go | running_moments_count | the name is RunningMoments.Count |
| go | running_moments_init | the name is NewRunningMoments |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
