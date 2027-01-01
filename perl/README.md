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

The existing `RunningCovariance` methods are `new`, `push`, `push_array`, `merge`,
`count`, `covariance`, `correlation`, `slope` and `intercept`. The existing
`ExponentialMoments` methods are `new($alpha)`, `push`, `push_array`, `count`,
`mean`, `variance` and `standard_deviation`. See the [Perl guide](../docs/perl.md).
