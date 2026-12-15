# Math::RiceMath::Stats

Calculate means, quantiles, robust scales, correlations and statistical tests.
The Perl functions call the RiceMath C library through FFI::Platypus.

Get the C library from the [prebuilt archives](https://github.com/ricemath/ricemath-descriptive-stats/releases).
Extract the archive for your platform.
Set `RICEMATH_STATS_LIB` to the full path of the shared library.
Use the `.so`, `.dylib` or `.dll` file for your platform.
Install the Perl module:

```sh
cpanm Math::RiceMath::Stats
```

Calculate a mean:

```perl
use Math::RiceMath::Stats qw(mean);
print mean([1, 2, 3]), "\n";
```

The program prints `2`.
See the [Perl guide](https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/perl.md) for all functions.

License: MIT OR Apache-2.0.
