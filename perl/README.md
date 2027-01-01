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
