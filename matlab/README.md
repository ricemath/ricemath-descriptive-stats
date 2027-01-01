# MATLAB and Octave

The `ricemath.stats` package calls the C library through a MEX gateway.
See [the user guide](../docs/matlab.md) for the build commands, examples, input units and errors.
Add `matlab/src`, `matlab/generated` and the directory of the built MEX files to your path.

Grouped samples use one flat vector followed by a vector of group lengths.
Contingency tables use a flat vector in row order followed by the row and column counts.
Pass counts as `uint64` to preserve their exact values. Probability and real sample vectors
accept double or single precision. A single input selects the C float implementation.
Work buffers belong to the gateway; callers do not need `fit_work_len` or `ks_one_sample_work_len`.

The following batch functions are available. Their calls and results are in the user guide.

- `ricemath.stats.anova_one_way`
- `ricemath.stats.anova_one_way_from_summary`
- `ricemath.stats.bartlett`
- `ricemath.stats.bartlett_from_summary`
- `ricemath.stats.brown_forsythe`
- `ricemath.stats.chi_square_gof`
- `ricemath.stats.chi_square_gof_uniform`
- `ricemath.stats.chi_square_independence`
- `ricemath.stats.cramers_v`
- `ricemath.stats.describe_sample`
- `ricemath.stats.expected_counts`
- `ricemath.stats.g_test_gof`
- `ricemath.stats.g_test_independence`
- `ricemath.stats.kruskal_wallis`
- `ricemath.stats.levene`
- `ricemath.stats.mcnemar`
- `ricemath.stats.p_adjust`
- `ricemath.stats.phi_coefficient`
- `ricemath.stats.reject`

Streaming statistics own their C state in an object:

- `ricemath.stats.exponential_moments(alpha)` initializes exponential moments.
  Its methods are `count`, `push`, `push_array`, `mean`, `variance`, and `standard_deviation`.
- `ricemath.stats.running_covariance()` initializes running paired statistics.
  Its `count` and `correlation` methods report the sample count and correlation.

Calling `push` or `push_array` updates the object and returns it for chained calls.
The optional constructor argument `'single'` selects float precision.

`matlab/tests/test_language_gaps.m` replays generated reference data for the batch functions.
`matlab/tests/test_streaming.m` replays the streaming reference data through the object methods.
