# Math::RiceMath::Stats

Calculate means, quantiles, robust scales, correlations and statistical tests.
The Perl functions call the RiceMath C library through FFI::Platypus.

Get the C library from the [prebuilt archives](https://github.com/ricemath/ricemath-descriptive-stats/releases).
Extract the archive for your platform.
Set `RICEMATH_STATS_LIB` to the full path of the shared library.
Use the `.so`, `.dylib` or `.dll` file for your platform.
```sh
cpanm Math::RiceMath::Stats@0.1.2
```

If the registry does not have this version, build it from the source: see the [Perl guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/perl.md#install).

Calculate a mean:

```perl
use Math::RiceMath::Stats qw(mean);
print mean([1, 2, 3]), "\n";
```

The program prints `2`.
See the [Perl guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/perl.md) for all functions.

License: MIT OR Apache-2.0.

## Streaming classes

`Math::RiceMath::Stats::RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments` (each with an `F32` twin) hold a running state of 64 bytes that the object owns. `new` calls `init` (`ExponentialMoments->new($alpha)`); `push`, `push_array` and `merge` return the object; one getter per result follows. A bad value dies with a `Math::RiceMath::Stats::Error` object.

```perl
my $m = Math::RiceMath::Stats::RunningMoments->new->push_array( [ 1, 2, 3, 4 ] );
print $m->mean, "\n";    # 2.5
```

## Group tests and sample records

All functions below are exported on request from `Math::RiceMath::Stats`.
Group inputs use a flat values array and an array of group sizes.

- `anova_one_way($values, $sizes)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `anova_one_way_from_summary($counts, $means, $standard_deviations)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `bartlett($values, $sizes)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `bartlett_from_summary($counts, $variances)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `brown_forsythe($values, $sizes)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `cohen_d($x, $y)`: Returns a scalar effect size.
- `compare_paired($before, $after, $confidence)`: Returns a hash reference with counts, differences, test results, intervals and effect size.
- `compare_two_groups($x, $y, $confidence)`: Returns a hash reference with counts, means, test results, intervals and effect sizes.
- `describe_sample($data, $confidence)`: Returns a hash reference with the C summary fields; absent skewness and kurtosis are undef.
- `f_test_variances($x, $y)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `fit_work_len($n, $p)`: Returns the number of workspace values for a fit; overflow returns the C size limit.
- `hedges_g($x, $y)`: Returns a scalar effect size.
- `kruskal_wallis($values, $sizes)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `levene($values, $sizes, $centre, $trim)`: Returns a hash reference with the named C result fields; workspace is allocated internally.
- `running_histogram_init($edges)`: Returns an opaque state hash that owns the C state and its edge and count buffers. Keep it unchanged until the last call. The input edges are copied.
- `running_histogram_merge($state, $other)`: Adds the other histogram to state and returns state. Both histograms must have identical edges.
- `running_histogram_push_array($state, $data)`: Adds finite values and returns state. A rejected array leaves the histogram unchanged.
- `running_histogram_push_array_skipping($state, $data)`: Adds finite values and returns the number of nonfinite values skipped.
- `running_histogram_quantile_bins($state, $q)`: Returns a hash reference with lower and upper, the edges of the bin that holds the quantile $q in [0, 1].
- `running_sketch_init($relative_error, $min_abs, $length)`: Returns an opaque state hash that owns the C state and two count buffers of $length values each. Keep it unchanged until the last call.
- `running_sketch_merge($state, $other)`: Adds the other sketch to state and returns state. Error, range and length must be equal.
- `running_sketch_push_array($state, $data)`: Adds finite values and returns state. A rejected array leaves the sketch unchanged.
- `running_sketch_push_array_skipping($state, $data)`: Adds finite values and returns the number of nonfinite values skipped.
- `running_sketch_quantile($state, $q)`: Returns a hash reference with value and bound_holds (1 when the relative error bound holds, else 0) for the quantile $q in [0, 1].
- `t_test_one_sample($x, $mu0, $confidence)`: Returns a hash reference with statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low and ci_high.
- `t_test_one_sample_from_summary($mean, $sd, $n, $mu0, $confidence)`: Returns the t test hash reference (see t_test_one_sample) from a mean, standard deviation and count.
- `t_test_paired($x, $y, $confidence)`: Returns the t test hash reference (see t_test_one_sample) for x minus y.
- `t_test_two_sample($x, $y, $variances, $confidence)`: Returns the t test hash reference (see t_test_one_sample). $variances is 0 for pooled and 1 for Welch.
- `t_test_two_sample_from_summary($mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence)`: Returns the t test hash reference (see t_test_one_sample) from two summaries. $variances is 0 for pooled and 1 for Welch.
- `theil_sen_work_len($n)`: Returns the number of workspace values of a Theil-Sen fit of n points.

The `RunningMoments` methods are `new`, `push`, `push_array`, `merge`, `count`, `mean`, `variance`, `variance_population`, `standard_deviation`, `standard_error`, `min`, `max`, `skewness` and `kurtosis`. The `RunningWeighted` methods are `new`, `push`, `push_array`, `merge`, `count`, `sum_of_weights`, `mean` and `variance`. The existing `RunningCovariance` methods are `new`, `push`, `push_array`, `merge`,
`count`, `covariance`, `correlation`, `slope` and `intercept`. The existing
`ExponentialMoments` methods are `new($alpha)`, `push`, `push_array`, `count`,
`mean`, `variance` and `standard_deviation`. See the [Perl guide](../docs/perl.md).
