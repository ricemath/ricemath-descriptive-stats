# Math::RiceMath::Stats, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

This page covers the Perl module `Math::RiceMath::Stats`. It has 61 functions. Each has a double-precision form and a single-precision form with the suffix `_f32`, so there are 72 optional exports. The module exports nothing by default. It is licensed MIT OR Apache-2.0.

## Install

The module needs Perl 5.20 or newer and `FFI::Platypus` 2.00 or newer (the only runtime dependency). For the tests, you also need `Test2::V0`. It runs on Linux and macOS, where the loader knows the shared-library names.

The module needs the C shared library. Get a prebuilt library from the releases page: `https://github.com/ricemath/ricemath-descriptive-stats/releases`. Or install it into a system path. Then set `RICEMATH_STATS_LIB` to the absolute path of the library file.

```sh
cpanm Math::RiceMath::Stats@0.1.2
```

If the registry does not have this version, build it from the source: build the C library with `cargo build --release -p ricemath-descriptive-stats-capi` in a copy of this repository. Add `perl/lib` to `PERL5LIB`. Set `RICEMATH_STATS_LIB` to the library file. For example:

```sh
export PERL5LIB="$PWD/perl/lib"
export RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so"
```

The CPAN page for the module is at `https://metacpan.org/pod/Math::RiceMath::Stats`.

Set `RICEMATH_STATS_LIB` before your program makes its first call. Then load the module in your program with `use Math::RiceMath::Stats qw(mean mad);`.

To build from source instead, use a checkout. Build the library first. Then run the example.

```sh
git clone https://github.com/ricemath/ricemath-descriptive-stats.git
cd ricemath-descriptive-stats
cargo build --release -p ricemath-descriptive-stats-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader looks for `target/release/libricemath_descriptive_stats_capi.so` in the checkout, or the `.dylib` file on macOS. For another build or an installed module, set `RICEMATH_STATS_LIB` to the absolute path of the shared library before the first call.

Without the library, a call of a function dies with one sentence that names the missing file, the variable `RICEMATH_STATS_LIB`, and where to get the C archive. The tests that call the library skip with the reason `C library not present` until the library is found, so `make test` of an unpacked package passes with no C library and with it.

Without the C library, a call dies with one line that names the missing file (`libricemath_descriptive_stats_capi.so`, or the platform file), the variable `RICEMATH_STATS_LIB` (and its value, if set), the build command `cargo build --release -p ricemath-descriptive-stats-capi` and the release page. The tests that call the library skip with the reason `C library not present`; the gate checks that no test skips for that reason when the library is present.

```sh
RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" \
  perl -Iperl/lib perl/examples/example.pl
```

To install the module for your user, run `perl Makefile.PL`, `make` and `make install` inside `perl/`. Install the shared library on its own and set the variable above. The library loads on the first call. If it is missing, the first call throws `Math::RiceMath::Stats::Error::LibraryNotFound`, and the message names the path that the loader tried.

Import line: `use Math::RiceMath::Stats qw(mean mad);`. You can also call fully qualified names.

## Quick start

This program gets results and catches an error. Its output follows it.

```perl
package main;

use 5.020;
use strict;
use warnings;

use Carp                  qw(croak);
use Math::RiceMath::Stats qw(mean quantile mad pearson fisher_exact);

my $data = [ 9, 1, 5, 3, 7 ];
printf "mean: %.2f\n",          mean($data);
printf "type 7 median: %.2f\n", quantile( $data, 0.5, 6 );
printf "raw MAD: %.2f\n",       mad( $data, [ (0) x @{$data} ] );
printf "Pearson r: %.2f\n",     pearson( [ 1, 2, 3 ], [ 2, 4, 6 ] );
my $test = fisher_exact( [ 1, 9, 11, 3 ], 0 );
printf "Fisher odds ratio: %.6f; p-value: %.6f\n", $test->{statistic}, $test->{p_value};

my $ok    = eval { mean( [] ); 1; };
my $error = $@;
if ( !$ok ) {
    croak $error if !ref($error) || !$error->isa('Math::RiceMath::Stats::Error::InvalidInput');
    printf "caught: %s (%s)\n", $error->kind_name, $error->field;
}
else { croak 'Expected empty data to fail'; }

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
mean: 5.00
type 7 median: 5.00
raw MAD: 2.00
Pearson r: 1.00
Fisher odds ratio: 0.030303; p-value: 0.002759
caught: invalid_input (data)
```

This program shows only the error handling:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Stats qw(mean);

my $ok = eval { mean( [] ); 1; };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Stats::Error::InvalidInput') ) {
    printf "caught: %s (%s)\n", $error->kind_name, $error->field;
}
```

```text
caught: invalid_input (data)
```

## Functions

All arguments are required and positional. Samples, weights and work space are array references. A `table` is a flat array reference of four counts in row order, such as `[1, 9, 11, 3]`. The module copies input arrays, so sorting functions keep the order of your array. Lengths and output pointers of the C interface do not appear in Perl.

| Functions | Arguments | Result |
|---|---|---|
| [`pearson_test`](#pearson_test) / `pearson_test_f32` | `x, y, alternative` | Pearson r and p-value hash |
| [`spearman_test`](#spearman_test) / `spearman_test_f32` | `x, y, alternative, scratch` | Spearman rho and p-value hash |
| [`pearson`](#pearson) / `pearson_f32` | `x, y` | Pearson r |
| [`spearman`](#spearman) / `spearman_f32` | `x, y, scratch` | Spearman rho |
| [`kendall_tau_b`](#kendall_tau_b) / `kendall_tau_b_f32` | `x, y` | Kendall tau-b |
| [`kendall_tau_b_merge`](#kendall_tau_b_merge) / `kendall_tau_b_merge_f32` | `x, y, scratch` | Kendall tau-b by merge counting |
| [`fisher_exact`](#fisher_exact) / `fisher_exact_f32` | `table, alternative` | Sample odds ratio and exact p-value hash |
| [`fisher_conditional_odds_ratio`](#fisher_conditional_odds_ratio) / `fisher_conditional_odds_ratio_f32` | `table` | Conditional odds ratio |
| [`fisher_odds_ratio_interval`](#fisher_odds_ratio_interval) / `fisher_odds_ratio_interval_f32` | `table, confidence, alternative` | Odds ratio interval hash |
| [`mann_whitney`](#mann_whitney) / `mann_whitney_f32` | `x, y, alternative, method, continuity, scratch` | U of x and p-value hash |
| [`mean`](#mean) / `mean_f32` | `data` | Arithmetic mean |
| [`variance`](#variance) / `variance_f32` | `data, bias` | Variance |
| [`skewness`](#skewness) / `skewness_f32` | `data, bias` | Skewness |
| [`kurtosis`](#kurtosis) / `kurtosis_f32` | `data, bias` | Excess kurtosis |
| [`weighted_mean`](#weighted_mean) / `weighted_mean_f32` | `data, weights` | Weighted mean |
| [`weighted_variance`](#weighted_variance) / `weighted_variance_f32` | `data, weights` | Biased weighted variance |
| [`weighted_variance_frequency`](#weighted_variance_frequency) / `weighted_variance_frequency_f32` | `data, weights` | Frequency-weight corrected variance |
| [`weighted_variance_reliability`](#weighted_variance_reliability) / `weighted_variance_reliability_f32` | `data, weights` | Reliability-weight corrected variance |
| [`sort_values`](#sort_values) / `sort_values_f32` | `data` | Sorted array reference |
| [`median`](#median) / `median_f32` | `data` | Median |
| [`rank`](#rank) / `rank_f32` | `data, method, order, out` | Rank array reference; fills both buffers |
| [`trimmed_mean`](#trimmed_mean) / `trimmed_mean_f32` | `data, proportion` | Trimmed mean |
| [`winsorized_mean`](#winsorized_mean) / `winsorized_mean_f32` | `data, proportion` | Winsorized mean |
| [`hodges_lehmann`](#hodges_lehmann) / `hodges_lehmann_f32` | `data, scratch` | Hodges-Lehmann location |
| [`hodges_lehmann_shift`](#hodges_lehmann_shift) / `hodges_lehmann_shift_f32` | `x, y, scratch` | Hodges-Lehmann shift |
| [`quantile`](#quantile) / `quantile_f32` | `data, p, kind` | Sample quantile |
| [`quantile_sorted`](#quantile_sorted) / `quantile_sorted_f32` | `sorted, p, kind` | Quantile of ascending data |
| [`iqr`](#iqr) / `iqr_f32` | `data, kind` | Interquartile range |
| [`weighted_quantile`](#weighted_quantile) / `weighted_quantile_f32` | `data, weights, p` | Weighted quantile |
| [`weighted_quantile_sorted`](#weighted_quantile_sorted) / `weighted_quantile_sorted_f32` | `sorted, weights, p` | Weighted quantile of ascending data |
| [`weighted_median`](#weighted_median) / `weighted_median_f32` | `data, weights` | Weighted median |
| [`mad`](#mad) / `mad_f32` | `data, scratch` | Raw median absolute deviation |
| [`mad_normal`](#mad_normal) / `mad_normal_f32` | `data, scratch` | Normal-consistent MAD |
| [`sn`](#sn) / `sn_f32` | `data, scratch` | Sn scale |
| [`qn`](#qn) / `qn_f32` | `data, scratch` | Qn scale |
| [`wilcoxon`](#wilcoxon) / `wilcoxon_f32` | `data, zero, alternative, method, continuity, scratch` | T+ and p-value hash |
| [`autocovariance_biased`](#autocovariance_biased) / `autocovariance_biased_f32` | `data, max_lag` | Measure how a series moves together with its own past |
| [`autocovariance_unbiased`](#autocovariance_unbiased) / `autocovariance_unbiased_f32` | `data, max_lag` | Measure how a series moves together with its own past, with the divisor n minus the lag |
| [`autocorrelation_biased`](#autocorrelation_biased) / `autocorrelation_biased_f32` | `data, max_lag` | Scale the biased autocovariance so lag 0 is 1 |
| [`autocorrelation_unbiased`](#autocorrelation_unbiased) / `autocorrelation_unbiased_f32` | `data, max_lag` | Scale the unbiased autocovariance so lag 0 is 1 |
| [`ljung_box`](#ljung_box) / `ljung_box_f32` | `data, max_lag` | Test whether a series has serial correlation up to a lag |
| [`bin_width_sturges`](#bin_width_sturges) / `bin_width_sturges_f32` | `data` | Choose a histogram bin width from the count of values |
| [`bin_width_scott`](#bin_width_scott) / `bin_width_scott_f32` | `data` | Choose a histogram bin width from the spread of the data |
| [`bin_width_freedman_diaconis`](#bin_width_freedman_diaconis) / `bin_width_freedman_diaconis_f32` | `data` | Choose a histogram bin width that resists outliers |
| [`bandwidth_scott`](#bandwidth_scott) / `bandwidth_scott_f32` | `data` | Choose a kernel bandwidth for a density estimate from the spread of the data |
| [`bandwidth_silverman`](#bandwidth_silverman) / `bandwidth_silverman_f32` | `data` | Choose a kernel bandwidth for a density estimate that resists outliers |
| [`kde_gaussian`](#kde_gaussian) / `kde_gaussian_f32` | `data, bandwidth, at` | Estimate the density of the data at one point with a Gaussian kernel |
| [`kde_gaussian_cdf`](#kde_gaussian_cdf) / `kde_gaussian_cdf_f32` | `data, bandwidth, at` | Estimate the cumulative distribution of the data at one point with a Gaussian kernel |
| [`histogram_counts`](#histogram_counts) / `histogram_counts_f32` | `data, edges` | Count how many values fall in each bin |
| [`histogram_density`](#histogram_density) / `histogram_density_f32` | `data, edges` | Scale bin counts so the histogram has area 1 |
| [`histogram_equal_counts`](#histogram_equal_counts) / `histogram_equal_counts_f32` | `data, lo, hi, bins` | Count values in equal-width bins from lo to hi |
| [`histogram_equal_density`](#histogram_equal_density) / `histogram_equal_density_f32` | `data, lo, hi, bins` | Scale counts in equal-width bins so the histogram has area 1 |
| [`histogram_weighted`](#histogram_weighted) / `histogram_weighted_f32` | `data, weights, edges` | Add up the weights of the values in each bin |
| [`histogram_weighted_density`](#histogram_weighted_density) / `histogram_weighted_density_f32` | `data, weights, edges` | Scale weighted bin sums so the histogram has area 1 |
| [`linear_fit`](#linear_fit) / `linear_fit_f32` | `x, y` | Fit a straight line to y against x |
| [`linear_fit_origin`](#linear_fit_origin) / `linear_fit_origin_f32` | `x, y` | Fit a straight line through the origin |
| [`linear_fit_weighted`](#linear_fit_weighted) / `linear_fit_weighted_f32` | `x, y, weights` | Fit a straight line where some points count more than others |
| [`linear_band`](#linear_band) / `linear_band_f32` | `x, y, at, level` | Give the fitted value at one x with confidence and prediction limits |
| [`poly_fit`](#poly_fit) / `poly_fit_f32` | `x, y, degree, center` | Fit a polynomial in powers of x minus a center |
| [`multi_fit`](#multi_fit) / `multi_fit_f32` | `design, y` | Fit y on several columns of a design matrix |
| [`theil_sen`](#theil_sen) / `theil_sen_f32` | `x, y, level` | Fit a line that resists outliers by taking the median of pairwise slopes, with a slope range |

### Common input rules

- Data values must be finite. A finite number is neither infinity nor NaN.
- A data array must have fewer than 2^24 values for single precision and fewer than 2^53 values for double precision. Each function section gives its minimum length.
- `n` is the number of data values. `U` is the unit of your data. Option inputs have no unit.
- A scratch array is work space that the function may overwrite. Its length counts elements. Its first contents do not matter.
- A broken rule gives an invalid-input error. Valid inputs with no finite result give a no-value error. The two Fisher odds results may be infinite or NaN without an error.

, let n be the sample length, or length of x, and m the length of y.
`rank` needs n entries each in `order` and `out`. Spearman and merge Kendall
need 3n scratch entries; MAD needs n; Sn needs 2n; Qn needs n(n-1)/2;
Hodges-Lehmann location needs n(n+1)/2 and shift needs nm. Mann-Whitney needs
max(n+m, floor(nm/2)+1) for exact or n+m for asymptotic. Wilcoxon needs
max(n, floor(r(r+1)/4)+1) for exact, where r is the number of ranked nonzero
differences, or n for asymptotic. See the [specifications](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/spec/) for exact
method restrictions, size limits, units and algorithm costs.

Data must be finite; paired samples and data/weights must have matching lengths.
Weights must be nonnegative with positive sum. Quantile p lies in [0, 1], and
cut proportions in [0, 1/2). Sorted APIs check ascending order. Exact rank tests
can reject ties or sizes beyond the selected precision's count limit. There is
no automatic method selection. Fisher sample odds ratios may be infinite or NaN
at zero cells. Sn and Qn use asymptotic normal constants without small-sample
corrections. Exact binary jump rules can differ from other libraries at quantile
and trimming boundaries.

### `sort_values`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:** `use Math::RiceMath::Stats qw(sort_values);` then `sort_values( $data )`. For single precision, call `sort_values_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | zero or more finite values, subject to the common count limit |

**Result:** An array reference with the sorted values. No value; it sorts `data` in place, with negative zero before positive zero.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(sort_values);
my $sorted = sort_values( [ 9, 1, 5, 3, 7 ] );
print "[", join( ' ', @{$sorted} ), "]\n";
```

```text
[1 3 5 7 9]
```


**Method:** Check the input, then sort by the total order of floating-point values.

### `median`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:** `use Math::RiceMath::Stats qw(median);` then `median( $data )`. For single precision, call `median_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |

**Result:** A Perl number. The median in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(median);
my $result = median( [ 9, 1, 5, 3, 7 ] );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `rank`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `use Math::RiceMath::Stats qw(rank);` then `rank( $data, $method, $order, $out )`. For single precision, call `rank_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `method` | integer code | none | unit-free `Average`, `Min`, `Max`, `Dense` or `Ordinal` | common input rules |
| `order` | array ref | none | writable index storage, at least n elements | no unit |
| `out` | array ref | none | writable rank storage, at least n elements | no unit |

**Result:** The `out` array reference, filled with the ranks. No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Either output buffer is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(rank);
my $data  = [ 9, 1, 5, 3, 7 ];
my $order = [ (0) x @{$data} ];
my $out   = [ (0) x @{$data} ];
rank( $data, 0, $order, $out );
print "[", join( ' ', @{$out} ), "]\n";
```

```text
[5 1 3 2 4]
```


**Method:** Sort input positions and assign ranks to each group of equal values.

### `quantile`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:** `use Math::RiceMath::Stats qw(quantile);` then `quantile( $data, $p, $kind )`. For single precision, call `quantile_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `p` | number | none | a unit-free fraction | finite and in [0, 1] |
| `kind` | integer code | none | a unit-free quantile rule, `Type1` through `Type9` | common input rules |

**Result:** A Perl number. A quantile in U. It sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The probability is invalid. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(quantile);
my $result = quantile( [ 9, 1, 5, 3, 7 ], 0.25, 6 );
printf "%.6g\n", $result;
```

```text
3
```


**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `quantile_sorted`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:** `use Math::RiceMath::Stats qw(quantile_sorted);` then `quantile_sorted( $sorted, $p, $kind )`. For single precision, call `quantile_sorted_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit. Values must be in increasing order |
| `p` | number | none | a unit-free fraction | finite and in [0, 1] |
| `kind` | integer code | none | a unit-free quantile rule, `Type1` through `Type9` | common input rules |

**Result:** A Perl number. A quantile in U. The input stays unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The probability is invalid. The input is not in increasing order. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(quantile_sorted);
my $result = quantile_sorted( [ 1, 3, 5, 7, 9 ], 0.25, 6 );
printf "%.6g\n", $result;
```

```text
3
```


**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `iqr`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:** `use Math::RiceMath::Stats qw(iqr);` then `iqr( $data, $kind )`. For single precision, call `iqr_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `kind` | integer code | none | a unit-free quantile rule, `Type1` through `Type9` | common input rules |

**Result:** A Perl number. The interquartile range in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(iqr);
my $result = iqr( [ 9, 1, 5, 3, 7 ], 6 );
printf "%.6g\n", $result;
```

```text
4
```


**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `weighted_quantile`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `use Math::RiceMath::Stats qw(weighted_quantile);` then `weighted_quantile( $data, $weights, $p )`. For single precision, call `weighted_quantile_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |
| `p` | number | none | a unit-free fraction | finite and in [0, 1] |

**Result:** A Perl number. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). A weight rule is broken. The probability is invalid. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_quantile);
my $result = weighted_quantile( [ 9, 1, 5, 3, 7 ], [ 1, 2, 3, 4, 5 ], 0.5 );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_quantile_sorted`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `use Math::RiceMath::Stats qw(weighted_quantile_sorted);` then `weighted_quantile_sorted( $sorted, $weights, $p )`. For single precision, call `weighted_quantile_sorted_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit. Values must be in increasing order |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |
| `p` | number | none | a unit-free fraction | finite and in [0, 1] |

**Result:** A Perl number. A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). A weight rule is broken. The probability is invalid. Values are not sorted. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_quantile_sorted);
my $result = weighted_quantile_sorted( [ 1, 3, 5, 7, 9 ], [ 1, 2, 3, 4, 5 ], 0.5 );
printf "%.6g\n", $result;
```

```text
7
```


**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weighted_median`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:** `use Math::RiceMath::Stats qw(weighted_median);` then `weighted_median( $data, $weights )`. For single precision, call `weighted_median_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A Perl number. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). A weight rule is broken. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_median);
my $result = weighted_median( [ 9, 1, 5, 3, 7 ], [ 1, 2, 3, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### `mean`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:** `use Math::RiceMath::Stats qw(mean);` then `mean( $data )`. For single precision, call `mean_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |

**Result:** A Perl number. The arithmetic mean in U; data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(mean);
my $result = mean( [ 9, 1, 5, 3, 7 ] );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Sum with rounding compensation and correct the mean in a second pass.

### `variance`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:** `use Math::RiceMath::Stats qw(variance);` then `variance( $data, $bias )`. For single precision, call `variance_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required |
| `bias` | integer code | none | the unit-free choice `Biased` or `Corrected` | common input rules |

**Result:** A Perl number. The variance in U squared; constant data give zero. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(variance);
my $result = variance( [ 9, 1, 5, 3, 7 ], 1 );
printf "%.6g\n", $result;
```

```text
10
```


**Method:** Use corrected two-pass squared distances from the mean.

### `skewness`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:** `use Math::RiceMath::Stats qw(skewness);` then `skewness( $data, $bias )`. For single precision, call `skewness_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required |
| `bias` | integer code | none | the unit-free choice `Biased` or `Corrected` | common input rules |

**Result:** A Perl number. Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Zero spread prevents this result. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(skewness);
my $result = skewness( [ 9, 1, 5, 3, 7 ], 0 );
printf "%.6g\n", $result;
```

```text
0
```


**Method:** Use scaled third and second moments, with the selected bias adjustment.

### `kurtosis`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:** `use Math::RiceMath::Stats qw(kurtosis);` then `kurtosis( $data, $bias )`. For single precision, call `kurtosis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required |
| `bias` | integer code | none | the unit-free choice `Biased` or `Corrected` | common input rules |

**Result:** A Perl number. Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Zero spread prevents this result. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(kurtosis);
my $result = kurtosis( [ 9, 1, 5, 3, 7 ], 1 );
printf "%.6g\n", $result;
```

```text
-1.2
```


**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `weighted_mean`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:** `use Math::RiceMath::Stats qw(weighted_mean);` then `weighted_mean( $data, $weights )`. For single precision, call `weighted_mean_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A Perl number. The weighted mean in U. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_mean);
my $result = weighted_mean( [ 9, 1, 5, 3, 7 ], [ 1, 2, 3, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
4.86667
```


**Method:** Use compensated weighted sums and a second correction pass.

### `weighted_variance`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:** `use Math::RiceMath::Stats qw(weighted_variance);` then `weighted_variance( $data, $weights )`. For single precision, call `weighted_variance_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A Perl number. The weighted variance in U squared. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_variance);
my $result = weighted_variance( [ 9, 1, 5, 3, 7 ], [ 1, 2, 3, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
5.58222
```


**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `weighted_variance_frequency`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:** `use Math::RiceMath::Stats qw(weighted_variance_frequency);` then `weighted_variance_frequency( $data, $weights )`. For single precision, call `weighted_variance_frequency_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted |

**Result:** A Perl number. The weighted variance in U squared. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. The total weight is at most one. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_variance_frequency);
my $result = weighted_variance_frequency( [ 9, 1, 5, 3, 7 ], [ 1, 2, 3, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
5.98095
```


**Method:** Divide weighted squared distances by the total weight minus one.

### `weighted_variance_reliability`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:** `use Math::RiceMath::Stats qw(weighted_variance_reliability);` then `weighted_variance_reliability( $data, $weights )`. For single precision, call `weighted_variance_reliability_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | array ref of numbers | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A Perl number. The weighted variance in U squared. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(weighted_variance_reliability);
my $result = weighted_variance_reliability( [ 9, 1, 5, 3, 7 ], [ 1, 2, 3, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
7.38824
```


**Method:** Adjust the weighted variance denominator using the sum of squared weights.

### `trimmed_mean`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:** `use Math::RiceMath::Stats qw(trimmed_mean);` then `trimmed_mean( $data, $proportion )`. For single precision, call `trimmed_mean_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `proportion` | number | none | unit-free fraction to cut from each end | finite, at least 0 and below 0.5 |

**Result:** A Perl number. A mean in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The cut proportion is invalid. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(trimmed_mean);
my $result = trimmed_mean( [ 9, 1, 5, 3, 7 ], 0.2 );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Sort and remove the chosen count at each end before averaging.

### `winsorized_mean`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:** `use Math::RiceMath::Stats qw(winsorized_mean);` then `winsorized_mean( $data, $proportion )`. For single precision, call `winsorized_mean_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `proportion` | number | none | unit-free fraction to cut from each end | finite, at least 0 and below 0.5 |

**Result:** A Perl number. A mean in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The cut proportion is invalid. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(winsorized_mean);
my $result = winsorized_mean( [ 9, 1, 5, 3, 7 ], 0.2 );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `hodges_lehmann`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:** `use Math::RiceMath::Stats qw(hodges_lehmann);` then `hodges_lehmann( $data, $scratch )`. For single precision, call `hodges_lehmann_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | array ref of numbers | U | writable storage in U | at least n * (n + 1) / 2 elements |

**Result:** A Perl number. The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The pair count overflows or reaches the common count limit, or scratch is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(hodges_lehmann);
my $result = hodges_lehmann( [ 9, 1, 5, 3, 7 ], [ (0) x 15 ] );
printf "%.6g\n", $result;
```

```text
5
```


**Method:** Build all pair midpoints in scratch and take their median.

### `hodges_lehmann_shift`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:** `use Math::RiceMath::Stats qw(hodges_lehmann_shift);` then `hodges_lehmann_shift( $x, $y, $scratch )`. For single precision, call `hodges_lehmann_shift_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | nonempty finite samples in the same unit U, under the common count limit | common input rules |
| `y` | array ref of numbers | U | nonempty finite samples in the same unit U, under the common count limit | common input rules |
| `scratch` | array ref of numbers | U | writable storage in U | at least x.len() * y.len() elements |

**Result:** A Perl number. The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(hodges_lehmann_shift);
my $result = hodges_lehmann_shift( [ 9, 1, 5, 3, 7 ], [ 2, 4, 6, 8 ], [ (0) x 20 ] );
printf "%.6g\n", $result;
```

```text
0
```


**Method:** Form all cross-sample differences and take their median.

### `mad`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:** `use Math::RiceMath::Stats qw(mad);` then `mad( $data, $scratch )`. For single precision, call `mad_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | array ref of numbers | U | writable storage in U | at least n elements |

**Result:** A Perl number. A nonnegative spread in U. It sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(mad);
my $result = mad( [ 9, 1, 5, 3, 7 ], [ (0) x 5 ] );
printf "%.6g\n", $result;
```

```text
2
```


**Method:** Take the median of absolute distances from the sample median.

### `mad_normal`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:** `use Math::RiceMath::Stats qw(mad_normal);` then `mad_normal( $data, $scratch )`. For single precision, call `mad_normal_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | array ref of numbers | U | writable storage in U | at least n elements |

**Result:** A Perl number. A nonnegative spread in U. It sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(mad_normal);
my $result = mad_normal( [ 9, 1, 5, 3, 7 ], [ (0) x 5 ] );
printf "%.6g\n", $result;
```

```text
2.9652
```


**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `sn`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:** `use Math::RiceMath::Stats qw(sn);` then `sn( $data, $scratch )`. For single precision, call `sn_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least two finite value, subject to the common count limit |
| `scratch` | array ref of numbers | U | writable storage in U | at least 2 * n elements |

**Result:** A Perl number. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(sn);
my $result = sn( [ 9, 1, 5, 3, 7 ], [ (0) x 10 ] );
printf "%.6g\n", $result;
```

```text
2.3852
```


**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `qn`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:** `use Math::RiceMath::Stats qw(qn);` then `qn( $data, $scratch )`. For single precision, call `qn_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | values in U | at least two finite value, subject to the common count limit |
| `scratch` | array ref of numbers | U | writable storage in U | at least n * (n - 1) / 2 elements |

**Result:** A Perl number. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(qn);
my $result = qn( [ 9, 1, 5, 3, 7 ], [ (0) x 10 ] );
printf "%.6g\n", $result;
```

```text
4.43829
```


**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### `mann_whitney`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:** `use Math::RiceMath::Stats qw(mann_whitney);` then `mann_whitney( $x, $y, $alternative, $method, $continuity, $scratch )`. For single precision, call `mann_whitney_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | nonempty finite independent samples in the same unit U, under the common count limit | common input rules |
| `y` | array ref of numbers | U | nonempty finite independent samples in the same unit U, under the common count limit | common input rules |
| `alternative` | integer code | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |
| `method` | integer code | none | the unit-free choice `Exact` or `Asymptotic` | common input rules |
| `continuity` | integer code | none | a unit-free boolean, `true` or `false`, for the half-step correction | common input rules |
| `scratch` | array ref of numbers | none | writable work space for pooled values in U and unit-free counts | at least m + n elements, where m and n are the two sample lengths; Exact also needs floor(m * n / 2) + 1 elements |

**Result:** A hash reference. Keys: `statistic` (number; the test statistic, no unit) and `p_value` (number; a probability from 0 to 1, no unit). A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(mann_whitney);
my $result = mann_whitney( [ 1.5, 2.5, 3.5, 6.5 ], [ 4.5, 5.5, 7.5, 8.5, 9.5 ], 0, 0, 0, [ (0) x 11 ] );
printf "%.6g %.6g\n", $result->{statistic}, $result->{p_value};
```

```text
2 0.0634921
```


**Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `wilcoxon`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:** `use Math::RiceMath::Stats qw(wilcoxon);` then `wilcoxon( $data, $zero, $alternative, $method, $continuity, $scratch )`. For single precision, call `wilcoxon_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | finite paired differences in U, at least one, under the common count limit | common input rules |
| `zero` | integer code | none | unit-free `Wilcox` drops zero differences, `Pratt` ranks then omits zeros, and `Zsplit` shares zero ranks equally between signs | common input rules |
| `alternative` | integer code | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |
| `method` | integer code | none | the unit-free choice `Exact` or `Asymptotic` | common input rules |
| `continuity` | integer code | none | a unit-free boolean, `true` or `false`, for the half-step correction | common input rules |
| `scratch` | array ref of numbers | none | writable work space for magnitudes in U and unit-free counts | at least n elements; Exact also needs floor(r * (r + 1) / 4) + 1, where r excludes zeros for Wilcox only |

**Result:** A hash reference. Keys: `statistic` (number; the test statistic, no unit) and `p_value` (number; a probability from 0 to 1, no unit). A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(wilcoxon);
my $result = wilcoxon( [ 1.5, -0.5, 2.5, 3.5, -1.0, 4.5 ], 0, 0, 0, 0, [ (0) x 12 ] );
printf "%.6g %.6g\n", $result->{statistic}, $result->{p_value};
```

```text
18 0.15625
```


**Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `fisher_exact`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:** `use Math::RiceMath::Stats qw(fisher_exact);` then `fisher_exact( $table, $alternative )`. For single precision, call `fisher_exact_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | array ref of 4 counts | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |
| `alternative` | integer code | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |

**Result:** A hash reference. Keys: `statistic` (number; the test statistic, no unit) and `p_value` (number; a probability from 0 to 1, no unit). A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**Errors:** The table total overflows or exceeds its permitted range. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(fisher_exact);
my $result = fisher_exact( [ 1, 9, 11, 3 ], 0 );
printf "%.6g %.6g\n", $result->{statistic}, $result->{p_value};
```

```text
0.030303 0.00275946
```


**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `fisher_conditional_odds_ratio`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:** `use Math::RiceMath::Stats qw(fisher_conditional_odds_ratio);` then `fisher_conditional_odds_ratio( $table )`. For single precision, call `fisher_conditional_odds_ratio_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | array ref of 4 counts | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |

**Result:** A Perl number. A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**Errors:** The table total overflows or exceeds its permitted range. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(fisher_conditional_odds_ratio);
my $result = fisher_conditional_odds_ratio( [ 1, 9, 11, 3 ] );
printf "%.6g\n", $result;
```

```text
0.0372091
```


**Method:** Search log odds until the conditional expected count equals the observed count.

### `fisher_odds_ratio_interval`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:** `use Math::RiceMath::Stats qw(fisher_odds_ratio_interval);` then `fisher_odds_ratio_interval( $table, $confidence, $alternative )`. For single precision, call `fisher_odds_ratio_interval_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | array ref of 4 counts | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |
| `confidence` | number | none | unit-free confidence level | finite and strictly between 0 and 1 |
| `alternative` | integer code | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |

**Result:** A hash reference. Keys: `lower` and `upper` (numbers; no unit). Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**Errors:** The table total overflows or exceeds its permitted range. Confidence is invalid. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(fisher_odds_ratio_interval);
my $result = fisher_odds_ratio_interval( [ 1, 9, 11, 3 ], 0.95, 0 );
printf "%.6g %.6g\n", $result->{lower}, $result->{upper};
```

```text
0.000636003 0.425866
```


**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### `pearson`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:** `use Math::RiceMath::Stats qw(pearson);` then `pearson( $x, $y )`. For single precision, call `pearson_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |

**Result:** A Perl number. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(pearson);
my $result = pearson( [ 1, 2, 3, 4, 5 ], [ 2, 4, 5, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
0.774597
```


**Method:** Use corrected sums of distances from the two means.

### `pearson_test`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:** `use Math::RiceMath::Stats qw(pearson_test);` then `pearson_test( $x, $y, $alternative )`. For single precision, call `pearson_test_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `y` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `alternative` | integer code | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |

**Result:** A hash reference. Keys: `statistic` (number; the test statistic, no unit) and `p_value` (number; a probability from 0 to 1, no unit). A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(pearson_test);
my $result = pearson_test( [ 1, 2, 3, 4, 5 ], [ 2, 4, 5, 4, 5 ], 0 );
printf "%.6g %.6g\n", $result->{statistic}, $result->{p_value};
```

```text
0.774597 0.124027
```


**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `spearman`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:** `use Math::RiceMath::Stats qw(spearman);` then `spearman( $x, $y, $scratch )`. For single precision, call `spearman_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `scratch` | array ref of numbers | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

**Result:** A Perl number. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(spearman);
my $result = spearman( [ 1, 2, 3, 4, 5 ], [ 2, 4, 5, 4, 5 ], [ (0) x 15 ] );
printf "%.6g\n", $result;
```

```text
0.737865
```


**Method:** Compute Pearson correlation of tie-averaged ranks.

### `spearman_test`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:** `use Math::RiceMath::Stats qw(spearman_test);` then `spearman_test( $x, $y, $alternative, $scratch )`. For single precision, call `spearman_test_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `y` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `alternative` | integer code | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |
| `scratch` | array ref of numbers | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

**Result:** A hash reference. Keys: `statistic` (number; the test statistic, no unit) and `p_value` (number; a probability from 0 to 1, no unit). A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(spearman_test);
my $result = spearman_test( [ 1, 2, 3, 4, 5 ], [ 2, 4, 5, 4, 5 ], 0, [ (0) x 15 ] );
printf "%.6g %.6g\n", $result->{statistic}, $result->{p_value};
```

```text
0.737865 0.154619
```


**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### `kendall_tau_b`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:** `use Math::RiceMath::Stats qw(kendall_tau_b);` then `kendall_tau_b( $x, $y )`. For single precision, call `kendall_tau_b_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |

**Result:** A Perl number. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(kendall_tau_b);
my $result = kendall_tau_b( [ 1, 2, 3, 4, 5 ], [ 2, 4, 5, 4, 5 ] );
printf "%.6g\n", $result;
```

```text
0.67082
```


**Method:** Compare every pair and adjust agreement counts for ties.

### `kendall_tau_b_merge`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:** `use Math::RiceMath::Stats qw(kendall_tau_b_merge);` then `kendall_tau_b_merge( $x, $y, $scratch )`. For single precision, call `kendall_tau_b_merge_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | array ref of numbers | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `scratch` | array ref of numbers | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

**Result:** A Perl number. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object for a broken input rule, and a `Math::RiceMath::Stats::Error::NoValue` object when valid inputs have no finite result. Correct the input that the `field` and `reason` accessors name.

**Example:**

```perl
use Math::RiceMath::Stats qw(kendall_tau_b_merge);
my $result = kendall_tau_b_merge( [ 1, 2, 3, 4, 5 ], [ 2, 4, 5, 4, 5 ], [ (0) x 15 ] );
printf "%.6g\n", $result;
```

```text
0.67082
```


**Method:** Sort paired values and count reversed pairs with merge sorting.

Not in this language: isfinite, isnan, totalcmp, from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary, t_test_one_sample, t_test_two_sample, t_test_paired, t_test_one_sample_from_summary, t_test_two_sample_from_summary, cohen_d, hedges_g, anova_one_way, anova_one_way_from_summary, kruskal_wallis

### `chi_square_gof`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:** `use Math::RiceMath::Stats qw(chi_square_gof);` then call `chi_square_gof` with the inputs below. For single precision, call `chi_square_gof_f32` with the same arguments.

**Inputs:**

- `observed`: counts per class, u64 values; total below 2^24 for f32 or 2^53 for f64.
- `expected`: expected counts, finite values above 0, the length of `observed`, with the same sum within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Sum the terms with compensation and take the upper tail of the chi-square distribution.

### `chi_square_gof_uniform`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:** `use Math::RiceMath::Stats qw(chi_square_gof_uniform);` then call `chi_square_gof_uniform` with the inputs below. For single precision, call `chi_square_gof_uniform_f32` with the same arguments.

**Inputs:**

- `observed`: counts per class, at least 2 u64 values with a total above 0; total below 2^24 for f32 or 2^53 for f64.

**Result:** A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Set E = N / k for every class, sum (O - E)^2 / E and take the chi-square tail.

### `chi_square_independence`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:** `use Math::RiceMath::Stats qw(chi_square_independence);` then call `chi_square_independence` with the inputs below. For single precision, call `chi_square_independence_f32` with the same arguments.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; each row and each column sum above 0; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.
- `yates`: true applies the continuity correction; allowed for 2 x 2 only.

**Result:** A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Form each expected count from the integer margins and each difference from exact integers, sum the terms, and take the upper tail of the chi-square distribution with the incomplete gamma function.

### `g_test_gof`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `use Math::RiceMath::Stats qw(g_test_gof);` then call `g_test_gof` with the inputs below. For single precision, call `g_test_gof_f32` with the same arguments.

**Inputs:**

- `observed`: counts per class, u64 values.
- `expected`: expected counts, finite values above 0, with the same sum as `observed` within 1e-8 relative.
- `estimated_parameters`: unit-free count of parameters estimated from the data.

**Result:** A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** The same inputs as `chi_square_gof` are rejected. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Sum each term as O (ln(1 + x) - x) + (O - E)^2 / E with x = (O - E) / E, which is equal and does not cancel, add back the sum of O - E, and take the chi-square tail.

### `g_test_independence`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `use Math::RiceMath::Stats qw(g_test_independence);` then call `g_test_independence` with the inputs below. For single precision, call `g_test_independence_f32` with the same arguments.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum; total below 2^24 for f32 or 2^53 for f64.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Sum each cell as O ln(O / E) - (O - E), which has the same total because the sums of O and E are equal, double it and take the chi-square tail.

### `expected_counts`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:** `use Math::RiceMath::Stats qw(expected_counts);` then call `expected_counts` with the inputs below. For single precision, call `expected_counts_f32` with the same arguments.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 1.
- `out`: output slice of at least `rows * cols` values of type T.

**Result:** Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Divide the product of the integer margins by the total in the type T.

### `cramers_v`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:** `use Math::RiceMath::Stats qw(cramers_v);` then call `cramers_v` with the inputs below. For single precision, call `cramers_v_f32` with the same arguments.

**Inputs:**

- `table`: counts, row by row, `rows * cols` values of type u64; no zero row or column sum.
- `rows`, `cols`: unit-free sizes, each at least 2.

**Result:** A unit-free value in [0, 1]. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** The table is rejected for the reasons of `chi_square_independence`. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Divide the chi-square statistic by N times min(rows - 1, cols - 1) and take the square root.

### `phi_coefficient`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:** `use Math::RiceMath::Stats qw(phi_coefficient);` then call `phi_coefficient` with the inputs below. For single precision, call `phi_coefficient_f32` with the same arguments.

**Inputs:**

- `a`, `b`, `c`, `d`: the four cells of [[a, b], [c, d]], u64 counts; no margin is 0.

**Result:** A unit-free value in [-1, 1]. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** A margin of the table is 0 (no value), or a product of counts is too large. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Form a d - b c from exact integers and divide by the root of the product of the margins.

### `mcnemar`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:** `use Math::RiceMath::Stats qw(mcnemar);` then call `mcnemar` with the inputs below. For single precision, call `mcnemar_f32` with the same arguments.

**Inputs:**

- `b`, `c`: the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64.
- `exact`: true for the exact binomial p-value, false for the chi-square form.

**Result:** A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1]. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** b + c is 0, or it overflows or is too large for the type. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Exact: p = min(1, 2 P(X <= min(b, c))) with X binomial(b + c, 1/2); beyond 1000 use the regularised incomplete beta function.

### `p_adjust`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Call:** `use Math::RiceMath::Stats qw(p_adjust);` then call `p_adjust` with the inputs below. For single precision, call `p_adjust_f32` with the same arguments.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

### `reject`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Call:** `use Math::RiceMath::Stats qw(reject);` then call `reject` with the inputs below. For single precision, call `reject_f32` with the same arguments.

**Inputs:**

- `p`: unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices.
- `alpha` (for `reject` only): unit-free level, above 0 and below 1.
- `out` (or `out_flags`) and `work`: writable slices of at least `p.len()` elements each; the crate does not allocate.

**Result:** `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections. Tables are array references of row array references; a result list is an array reference; a record is a hash reference.

**It fails when:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`. Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object; a method name that p_adjust or reject does not know is a plain `croak` text.

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.


### `autocovariance_biased`

**In plain words:** Measure how a series moves together with its own past. Use this to see lagged dependence in the unit of the data squared.

**Call:** `use Math::RiceMath::Stats qw(autocovariance_biased);` then `autocovariance_biased( $data, $max_lag )`. For single precision, call `autocovariance_biased_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `max_lag` | integer | none | The largest lag; less than the number of values. | see Meaning |

**Result:** an array reference of numbers: one value per lag (or bin). Unit: U squared.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(autocovariance_biased);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { join " ", map { sprintf "%.6g", $_ } @{ autocovariance_biased($data, 3) } };
print "$text\n";
```

```text
4.9375 3.16406 1.40625 -0.132812
```

**Method:** Biased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.

### `autocovariance_unbiased`

**In plain words:** Measure how a series moves together with its own past, with the divisor n minus the lag.

**Call:** `use Math::RiceMath::Stats qw(autocovariance_unbiased);` then `autocovariance_unbiased( $data, $max_lag )`. For single precision, call `autocovariance_unbiased_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `max_lag` | integer | none | The largest lag; less than the number of values. | see Meaning |

**Result:** an array reference of numbers: one value per lag (or bin). Unit: U squared.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(autocovariance_unbiased);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { join " ", map { sprintf "%.6g", $_ } @{ autocovariance_unbiased($data, 3) } };
print "$text\n";
```

```text
4.9375 3.61607 1.875 -0.2125
```

**Method:** Unbiased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.

### `autocorrelation_biased`

**In plain words:** Scale the biased autocovariance so lag 0 is 1. Use this to compare series of different units.

**Call:** `use Math::RiceMath::Stats qw(autocorrelation_biased);` then `autocorrelation_biased( $data, $max_lag )`. For single precision, call `autocorrelation_biased_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `max_lag` | integer | none | The largest lag; less than the number of values. | see Meaning |

**Result:** an array reference of numbers: one value per lag (or bin). Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(autocorrelation_biased);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { join " ", map { sprintf "%.6g", $_ } @{ autocorrelation_biased($data, 3) } };
print "$text\n";
```

```text
1 0.640823 0.28481 -0.0268987
```

**Method:** Biased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.

### `autocorrelation_unbiased`

**In plain words:** Scale the unbiased autocovariance so lag 0 is 1. Use this to compare series of different units.

**Call:** `use Math::RiceMath::Stats qw(autocorrelation_unbiased);` then `autocorrelation_unbiased( $data, $max_lag )`. For single precision, call `autocorrelation_unbiased_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `max_lag` | integer | none | The largest lag; less than the number of values. | see Meaning |

**Result:** an array reference of numbers: one value per lag (or bin). Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(autocorrelation_unbiased);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { join " ", map { sprintf "%.6g", $_ } @{ autocorrelation_unbiased($data, 3) } };
print "$text\n";
```

```text
1 0.732369 0.379747 -0.043038
```

**Method:** Unbiased lagged sum of products of mean-centred values, divided by n (biased) or n minus the lag (unbiased), for lags 0 to max_lag.

### `ljung_box`

**In plain words:** Test whether a series has serial correlation up to a lag. A large value points to dependence.

**Call:** `use Math::RiceMath::Stats qw(ljung_box);` then `ljung_box( $data, $max_lag )`. For single precision, call `ljung_box_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `max_lag` | integer | none | The largest lag; less than the number of values. | see Meaning |

**Result:** a number. Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(ljung_box);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", ljung_box($data, 3) };
print "$text\n";
```

```text
5.78632
```

**Method:** Sum of squared biased autocorrelations at lags 1 to max_lag, each weighted by n(n+2)/(n minus lag).

### `bin_width_sturges`

**In plain words:** Choose a histogram bin width from the count of values.

**Call:** `use Math::RiceMath::Stats qw(bin_width_sturges);` then `bin_width_sturges( $data )`. For single precision, call `bin_width_sturges_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |

**Result:** a number. Unit: U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(bin_width_sturges);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", bin_width_sturges($data) };
print "$text\n";
```

```text
1.625
```

**Method:** Range divided by 1 plus log2 of n.

### `bin_width_scott`

**In plain words:** Choose a histogram bin width from the spread of the data.

**Call:** `use Math::RiceMath::Stats qw(bin_width_scott);` then `bin_width_scott( $data )`. For single precision, call `bin_width_scott_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |

**Result:** a number. Unit: U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(bin_width_scott);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", bin_width_scott($data) };
print "$text\n";
```

```text
4.14618
```

**Method:** 3.49 times the standard deviation, divided by the cube root of n.

### `bin_width_freedman_diaconis`

**In plain words:** Choose a histogram bin width that resists outliers. The C function sorts a copy, so your list stays unchanged.

**Call:** `use Math::RiceMath::Stats qw(bin_width_freedman_diaconis);` then `bin_width_freedman_diaconis( $data )`. For single precision, call `bin_width_freedman_diaconis_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |

**Result:** a number. Unit: U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(bin_width_freedman_diaconis);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", bin_width_freedman_diaconis($data) };
print "$text\n";
```

```text
3.5
```

**Method:** 2 times the interquartile range, divided by the cube root of n.

### `bandwidth_scott`

**In plain words:** Choose a kernel bandwidth for a density estimate from the spread of the data.

**Call:** `use Math::RiceMath::Stats qw(bandwidth_scott);` then `bandwidth_scott( $data )`. For single precision, call `bandwidth_scott_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |

**Result:** a number. Unit: U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(bandwidth_scott);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", bandwidth_scott($data) };
print "$text\n";
```

```text
1.56723
```

**Method:** Scott's rule: standard deviation times n to the power minus one fifth.

### `bandwidth_silverman`

**In plain words:** Choose a kernel bandwidth for a density estimate that resists outliers.

**Call:** `use Math::RiceMath::Stats qw(bandwidth_silverman);` then `bandwidth_silverman( $data )`. For single precision, call `bandwidth_silverman_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |

**Result:** a number. Unit: U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(bandwidth_silverman);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", bandwidth_silverman($data) };
print "$text\n";
```

```text
1.66004
```

**Method:** Silverman's rule of thumb from the standard deviation and the interquartile range.

### `kde_gaussian`

**In plain words:** Estimate the density of the data at one point with a Gaussian kernel.

**Call:** `use Math::RiceMath::Stats qw(kde_gaussian);` then `kde_gaussian( $data, $bandwidth, $at )`. For single precision, call `kde_gaussian_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `bandwidth` | number | U | The kernel bandwidth, above 0. | see Meaning |
| `at` | number | U | The point where the estimate is made. | see Meaning |

**Result:** a number. Unit: 1 per U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kde_gaussian);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", kde_gaussian($data, 1.5, 4.0) };
print "$text\n";
```

```text
0.125286
```

**Method:** Mean of Gaussian bumps of the given bandwidth centred on each value.

### `kde_gaussian_cdf`

**In plain words:** Estimate the cumulative distribution of the data at one point with a Gaussian kernel.

**Call:** `use Math::RiceMath::Stats qw(kde_gaussian_cdf);` then `kde_gaussian_cdf( $data, $bandwidth, $at )`. For single precision, call `kde_gaussian_cdf_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `bandwidth` | number | U | The kernel bandwidth, above 0. | see Meaning |
| `at` | number | U | The point where the estimate is made. | see Meaning |

**Result:** a number. Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kde_gaussian_cdf);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { sprintf "%.6g", kde_gaussian_cdf($data, 1.5, 4.0) };
print "$text\n";
```

```text
0.413072
```

**Method:** Mean of Gaussian cumulative distributions of the given bandwidth centred on each value.

### `histogram_counts`

**In plain words:** Count how many values fall in each bin. Use this for a plain histogram with your own bin edges.

**Call:** `use Math::RiceMath::Stats qw(histogram_counts);` then `histogram_counts( $data, $edges )`. For single precision, call `histogram_counts_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `edges` | array ref of numbers | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `counts` (array ref of integers, one per bin) and `inside` (int, the number of values inside the edges). Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(histogram_counts);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = histogram_counts($data, [0, 3, 6, 9]); "counts=@{$r->{counts}} inside=$r->{inside}" };
print "$text\n";
```

```text
counts=2 3 3 inside=8
```

**Method:** Each bin is half open, lower edge included; the last bin includes its upper edge. Values outside the edges are not counted.

### `histogram_density`

**In plain words:** Scale bin counts so the histogram has area 1. Use this to compare data sets of different sizes.

**Call:** `use Math::RiceMath::Stats qw(histogram_density);` then `histogram_density( $data, $edges )`. For single precision, call `histogram_density_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `edges` | array ref of numbers | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `counts` (array ref of integers) and `density` (array ref of numbers, 1 per U). Unit: 1 per U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(histogram_density);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = histogram_density($data, [0, 3, 6, 9]); "counts=@{$r->{counts}} density=" . join " ", map { sprintf "%.6g", $_ } @{$r->{density}} };
print "$text\n";
```

```text
counts=2 3 3 density=0.0833333 0.125 0.125
```

**Method:** Count in a bin divided by the count inside the edges and by the bin width.

### `histogram_equal_counts`

**In plain words:** Count values in equal-width bins from lo to hi.

**Call:** `use Math::RiceMath::Stats qw(histogram_equal_counts);` then `histogram_equal_counts( $data, $lo, $hi, $bins )`. For single precision, call `histogram_equal_counts_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `lo` | number | U | The lower end of the binned range. | see Meaning |
| `hi` | number | U | The upper end of the binned range; above lo. | see Meaning |
| `bins` | integer | none | The number of equal bins; at least 1. | see Meaning |

**Result:** a hash reference: `counts` (array ref of integers, one per bin) and `inside` (int, the number of values inside the edges). Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(histogram_equal_counts);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = histogram_equal_counts($data, 0, 9, 3); "counts=@{$r->{counts}} inside=$r->{inside}" };
print "$text\n";
```

```text
counts=2 3 3 inside=8
```

**Method:** Bins of width (hi minus lo) divided by bins; same edge rule as histogram_counts.

### `histogram_equal_density`

**In plain words:** Scale counts in equal-width bins so the histogram has area 1.

**Call:** `use Math::RiceMath::Stats qw(histogram_equal_density);` then `histogram_equal_density( $data, $lo, $hi, $bins )`. For single precision, call `histogram_equal_density_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `lo` | number | U | The lower end of the binned range. | see Meaning |
| `hi` | number | U | The upper end of the binned range; above lo. | see Meaning |
| `bins` | integer | none | The number of equal bins; at least 1. | see Meaning |

**Result:** a hash reference: `counts` (array ref of integers) and `density` (array ref of numbers, 1 per U). Unit: 1 per U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(histogram_equal_density);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = histogram_equal_density($data, 0, 9, 3); "counts=@{$r->{counts}} density=" . join " ", map { sprintf "%.6g", $_ } @{$r->{density}} };
print "$text\n";
```

```text
counts=2 3 3 density=0.0833333 0.125 0.125
```

**Method:** Count divided by the count inside and by the bin width.

### `histogram_weighted`

**In plain words:** Add up the weights of the values in each bin.

**Call:** `use Math::RiceMath::Stats qw(histogram_weighted);` then `histogram_weighted( $data, $weights, $edges )`. For single precision, call `histogram_weighted_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `weights` | array ref of numbers | weight | One weight per value; not negative. | finite values; a broken rule raises InvalidInput |
| `edges` | array ref of numbers | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `sums` (array ref of numbers, one per bin) and `total` (float, the weight inside the edges). Unit: weight.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(histogram_weighted);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = histogram_weighted($data, [1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 2.0], [0, 3, 6, 9]); "sums=@{$r->{sums}} total=$r->{total}" };
print "$text\n";
```

```text
sums=1.5 4 3.5 total=9
```

**Method:** Sum of the weights of the values in each bin; total is the weight inside the edges.

### `histogram_weighted_density`

**In plain words:** Scale weighted bin sums so the histogram has area 1.

**Call:** `use Math::RiceMath::Stats qw(histogram_weighted_density);` then `histogram_weighted_density( $data, $weights, $edges )`. For single precision, call `histogram_weighted_density_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | array ref of numbers | U | The sample. | finite values; a broken rule raises InvalidInput |
| `weights` | array ref of numbers | weight | One weight per value; not negative. | finite values; a broken rule raises InvalidInput |
| `edges` | array ref of numbers | U | Bin edges in increasing order; at least two. | finite values; a broken rule raises InvalidInput |

**Result:** an array reference of numbers: one value per lag (or bin). Unit: 1 per U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(histogram_weighted_density);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { join " ", map { sprintf "%.6g", $_ } @{ histogram_weighted_density($data, [1.0, 0.5, 2.0, 1.0, 1.0, 0.5, 1.0, 2.0], [0, 3, 6, 9]) } };
print "$text\n";
```

```text
0.0555556 0.148148 0.12963
```

**Method:** Weight in a bin divided by the total weight inside and by the bin width.

### `linear_fit`

**In plain words:** Fit a straight line to y against x. Use this for a plain trend with error estimates and a slope test.

**Call:** `use Math::RiceMath::Stats qw(linear_fit);` then `linear_fit( $x, $y )`. For single precision, call `linear_fit_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | X | The x values. | finite values; a broken rule raises InvalidInput |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `slope`, `intercept`, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope`, `df`. Unit: Y per X.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(linear_fit);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = linear_fit([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1]); sprintf "%.6g %.6g %.6g", @{$r}{qw(slope intercept r_squared)} };
print "$text\n";
```

```text
1.99 0.05 0.997305
```

**Method:** Ordinary least squares; the slope test uses Student's t with n minus 2 degrees of freedom.

### `linear_fit_origin`

**In plain words:** Fit a straight line through the origin. Use this only when y must be 0 at x = 0.

**Call:** `use Math::RiceMath::Stats qw(linear_fit_origin);` then `linear_fit_origin( $x, $y )`. For single precision, call `linear_fit_origin_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | X | The x values. | finite values; a broken rule raises InvalidInput |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `slope`, `slope_se`, `r_squared`, `residual_sd`, `t_slope`, `p_slope`, `df`. Unit: Y per X.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(linear_fit_origin);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = linear_fit_origin([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1]); sprintf "%.6g %.6g", @{$r}{qw(slope r_squared)} };
print "$text\n";
```

```text
2.00364 0.999505
```

**Method:** Least squares with no intercept; n minus 1 degrees of freedom.

### `linear_fit_weighted`

**In plain words:** Fit a straight line where some points count more than others. Weights are not negative.

**Call:** `use Math::RiceMath::Stats qw(linear_fit_weighted);` then `linear_fit_weighted( $x, $y, $weights )`. For single precision, call `linear_fit_weighted_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | X | The x values. | finite values; a broken rule raises InvalidInput |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |
| `weights` | array ref of numbers | weight | One weight per value; not negative. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `slope`, `intercept`, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope`, `df`. Unit: Y per X.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(linear_fit_weighted);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = linear_fit_weighted([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], [1.0, 1.0, 2.0, 2.0, 1.0]); sprintf "%.6g %.6g %.6g", @{$r}{qw(slope intercept r_squared)} };
print "$text\n";
```

```text
1.97105 0.105263 0.995763
```

**Method:** Weighted least squares; points of weight 0 are dropped from the degrees of freedom.

### `linear_band`

**In plain words:** Give the fitted value at one x with confidence and prediction limits.

**Call:** `use Math::RiceMath::Stats qw(linear_band);` then `linear_band( $x, $y, $at, $level )`. For single precision, call `linear_band_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | X | The x values. | finite values; a broken rule raises InvalidInput |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |
| `at` | number | U | The point where the estimate is made. | see Meaning |
| `level` | number | none | The confidence level, between 0 and 1, not including 0 or 1. | see Meaning |

**Result:** a hash reference: `estimate`, `conf_lower`, `conf_upper`, `pred_lower`, `pred_upper`, all in the unit of y. Unit: Y.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(linear_band);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = linear_band([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], 3.5, 0.95); sprintf "%.6g %.6g %.6g", @{$r}{qw(estimate conf_lower conf_upper)} };
print "$text\n";
```

```text
7.015 6.72991 7.30009
```

**Method:** Fitted value plus or minus a Student's t quantile times the standard error of the mean (confidence) or of a new point (prediction).

### `poly_fit`

**In plain words:** Fit a polynomial in powers of x minus a center. Use a center near the middle of x for better numeric stability.

**Call:** `use Math::RiceMath::Stats qw(poly_fit);` then `poly_fit( $x, $y, $degree, $center )`. For single precision, call `poly_fit_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | X | The x values. | finite values; a broken rule raises InvalidInput |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |
| `degree` | integer | none | The polynomial degree. | see Meaning |
| `center` | number | X | The center subtracted from x; finite. | see Meaning |

**Result:** a hash reference: `coef` and `se` (array refs, one per coefficient), `r_squared`, `residual_sd`, `df`. Unit: Y.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(poly_fit);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = poly_fit([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], 2, 3); join " ", map { sprintf "%.6g", $_ } @{$r->{coef}} };
print "$text\n";
```

```text
5.97714 1.99 0.0214286
```

**Method:** QR least squares; coef[k] multiplies (x minus center) to the power k.

### `multi_fit`

**In plain words:** Fit y on several columns of a design matrix. Include a column of ones for an intercept.

**Call:** `use Math::RiceMath::Stats qw(multi_fit);` then `multi_fit( $design, $y )`. For single precision, call `multi_fit_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `design` | array ref of row array refs | mixed | Rows of the design matrix; every row has the same length. | see Meaning |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |

**Result:** a hash reference: `coef` and `se` (array refs, one per coefficient), `r_squared`, `residual_sd`, `df`. Unit: Y.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(multi_fit);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = multi_fit([[1, 1], [1, 2], [1, 3], [1, 4], [1, 5]], [2.1, 3.9, 6.2, 7.8, 10.1]); join " ", map { sprintf "%.6g", $_ } @{$r->{coef}} };
print "$text\n";
```

```text
0.05 1.99
```

**Method:** QR least squares on the row-major design matrix.

### `theil_sen`

**In plain words:** Fit a line that resists outliers by taking the median of pairwise slopes, with a slope range.

**Call:** `use Math::RiceMath::Stats qw(theil_sen);` then `theil_sen( $x, $y, $level )`. For single precision, call `theil_sen_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | X | The x values. | finite values; a broken rule raises InvalidInput |
| `y` | array ref of numbers | Y | The y values, one per x. | finite values; a broken rule raises InvalidInput |
| `level` | number | none | The confidence level, between 0 and 1, not including 0 or 1. | see Meaning |

**Result:** a hash reference: `slope`, `intercept`, `slope_lower`, `slope_upper`. Unit: Y per X.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(theil_sen);
my $data = [1.5, 2.5, 3.0, 4.0, 5.5, 6.0, 7.5, 8.0];
my $text = do { my $r = theil_sen([1.0, 2.0, 3.0, 4.0, 5.0], [2.1, 3.9, 6.2, 7.8, 10.1], 0.9); sprintf "%.6g %.6g %.6g %.6g", @{$r}{qw(slope intercept slope_lower slope_upper)} };
print "$text\n";
```

```text
1.975 0.125 1.8 2.3
```

**Method:** Median of all pairwise slopes; the range comes from order statistics of the slopes.

## Sample tests and data with upper limits

These functions test whether samples come from one law, and estimate a distribution from data that have upper limits (a value that is only known to be below a bound). Each has an `_f32` twin for single precision. Sample arrays are array references of numbers. A flag array holds 1 for a measured value and 0 for a limit; any other flag throws `Math::RiceMath::Stats::Error::InvalidInput` with the field name, for example `x_detected`. `censoring` is 0 for right-hand limits and 1 for left-hand limits. `method` is 0 for the exact law and 1 for the normal or asymptotic one. `weight` is 0 for log-rank and 1 for Gehan. The input arrays are never changed. A result with several values is a hash reference. A broken input throws `Math::RiceMath::Stats::Error::InvalidInput`; a result that is not defined throws `Math::RiceMath::Stats::Error::NoValue`.

| Function | Arguments | What it does |
|---|---|---|
| `kolmogorov_sf` / `kolmogorov_sf_f32` | `x` | Tail probability of the Kolmogorov limit law. |
| `kuiper_sf` / `kuiper_sf_f32` | `x` | Tail probability of the Kuiper limit law. |
| `kolmogorov_exact_sf` / `kolmogorov_exact_sf_f32` | `n, d` | Exact tail probability of the Kolmogorov statistic `d` for `n` values. |
| `anderson_darling_sf` / `anderson_darling_sf_f32` | `x, copies` | Tail probability of the Anderson-Darling limit law. |
| `anderson_darling_sf_at` / `anderson_darling_sf_at_f32` | `x, copies, c` | The same, with the contour position `c`. |
| `ks_one_sample` / `ks_one_sample_f32` | `cdf, method` | Kolmogorov-Smirnov test of CDF values; result `statistic`, `p_value`. |
| `kuiper_one_sample` / `kuiper_one_sample_f32` | `cdf` | Kuiper test of CDF values; result `statistic`, `p_value`. |
| `anderson_darling_one_sample` / `anderson_darling_one_sample_f32` | `cdf` | Anderson-Darling test of CDF values; result `statistic`, `p_value`. |
| `ks_two_sample` / `ks_two_sample_f32` | `x, y, method` | Kolmogorov-Smirnov test of two samples; result `statistic`, `p_value`. |
| `kuiper_two_sample` / `kuiper_two_sample_f32` | `x, y` | Kuiper test of two samples; result `statistic`, `p_value`. |
| `anderson_darling_k_sample` / `anderson_darling_k_sample_f32` | `data, sizes` | Anderson-Darling test of pooled data cut into samples by `sizes`; result `statistic`, `mean`, `variance`, `p_value`. |
| `kaplan_meier` / `kaplan_meier_f32` | `values, detected, censoring` | Product-limit estimate for data with upper limits; result `values`, `cdf`, `variance`, `below_first`, `below_first_variance`. |
| `kaplan_meier_at` / `kaplan_meier_at_f32` | `t, values, cdf, below_first` | Product-limit estimate of P(X < t). |
| `kaplan_meier_quantile` / `kaplan_meier_quantile_f32` | `p, values, cdf, below_first` | Quantile of the product-limit estimate. |
| `kaplan_meier_mean` / `kaplan_meier_mean_f32` | `values, detected, censoring` | Mean of the estimate; result `mean`, `variance`, `restricted`. |
| `kaplan_meier_interval` / `kaplan_meier_interval_f32` | `cdf, variance, censoring, level` | Confidence interval; result `lower`, `upper`. |
| `logrank_test` / `logrank_test_f32` | `x, x_detected, y, y_detected, censoring, weight, alternative` | Two-sample test with limits; result `score`, `variance`, `statistic`, `p_value`. |
| `generalized_kendall` / `generalized_kendall_f32` | `x, x_detected, x_censoring, y, y_detected, y_censoring, alternative` | Kendall test with limits; result `tau`, `score`, `variance`, `statistic`, `p_value`. |

**Example:** the plain call comes first and the options come after it.

```perl
use Math::RiceMath::Stats qw(ks_two_sample logrank_test);
my $r = ks_two_sample( [ 1.0, 2.0, 3.0, 4.0 ], [ 2.5, 3.5, 5.0, 6.0, 7.0 ], 0 );
printf "%.6g %.6g\n", @{$r}{qw(statistic p_value)};
my $t = logrank_test( [ 1, 3, 5, 8 ], [ 1, 1, 0, 1 ], [ 2, 4, 6, 9 ], [ 1, 0, 1, 1 ], 0, 0, 0 );
printf "%.6g %.6g\n", @{$t}{qw(statistic p_value)};
```

<!-- expected output of the sample tests example -->

```text
0.6 0.285714
-0.66903 0.503476
```

### `kaplan_meier`

**In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

**Call:** `use Math::RiceMath::Stats qw(kaplan_meier);` then `kaplan_meier( $values, $detected, $censoring )`. For single precision, call `kaplan_meier_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array ref of numbers | U | The values and the limits. | finite values; a broken rule raises InvalidInput |
| `detected` | array ref of 0 and 1 | none | One flag per value of `values`: 1 measured, 0 limit. | each 0 or 1 |
| `censoring` | number | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |

**Result:** a hash ref with `values`, `cdf` and `variance` (array refs, one entry per step), `below_first` and `below_first_variance`. Unit: `values` in U, the rest none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kaplan_meier);
my $r = kaplan_meier([1.0, 2.0, 2.0, 3.0, 4.0], [1, 1, 0, 1, 0], 0);
print join( q{ }, map { ref $r->{$_} ? q{[} . join( q{,}, @{ $r->{$_} } ) . q{]} : $r->{$_} } sort keys %{$r} ), "\n";
```

```text
0 0 [0.2,0.4,0.7] [1,2,3] [0.032,0.048,0.057]
```

**Method:** Product of the survival fractions at each measured value; Greenwood variance.

### `kaplan_meier_at`

**In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

**Call:** `use Math::RiceMath::Stats qw(kaplan_meier_at);` then `kaplan_meier_at( $t, $values, $cdf, $below_first )`. For single precision, call `kaplan_meier_at_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | U | The point. | finite |
| `steps_values` | number | U | The step values, increasing. | finite values; a broken rule raises InvalidInput |
| `steps_cdf` | number | U | The estimate after each step. | finite values; a broken rule raises InvalidInput |
| `below_first` | number | none | The estimate below the first step. | 0 to 1 |

**Result:** a number. Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kaplan_meier_at);
my $r = kaplan_meier_at(1.5, [1.0, 2.0], [0.2, 0.5], 0.0);
print "$r\n";
```

```text
0.2
```

**Method:** Estimate of P(X < t) read from the steps.

### `kaplan_meier_quantile`

**In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

**Call:** `use Math::RiceMath::Stats qw(kaplan_meier_quantile);` then `kaplan_meier_quantile( $p, $values, $cdf, $below_first )`. For single precision, call `kaplan_meier_quantile_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The probability. | 0 to 1 |
| `steps_values` | number | U | The step values, increasing. | finite values; a broken rule raises InvalidInput |
| `steps_cdf` | number | U | The estimate after each step. | finite values; a broken rule raises InvalidInput |
| `below_first` | number | none | The estimate below the first step. | 0 to 1 |

**Result:** a number. Unit: U.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kaplan_meier_quantile);
my $r = kaplan_meier_quantile(0.3, [1.0, 2.0], [0.2, 0.5], 0.0);
print "$r\n";
```

```text
2
```

**Method:** Smallest step value whose estimate reaches p.

### `kaplan_meier_mean`

**In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

**Call:** `use Math::RiceMath::Stats qw(kaplan_meier_mean);` then `kaplan_meier_mean( $values, $detected, $censoring )`. For single precision, call `kaplan_meier_mean_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array ref of numbers | U | The values and the limits. | finite values; a broken rule raises InvalidInput |
| `detected` | array ref of 0 and 1 | none | One flag per value of `values`: 1 measured, 0 limit. | each 0 or 1 |
| `censoring` | number | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |

**Result:** a hash ref with `mean` (U), `variance` (U squared) and `restricted` (1 or 0).

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kaplan_meier_mean);
my $r = kaplan_meier_mean([1.0, 2.0, 2.0, 3.0, 4.0], [1, 1, 0, 1, 0], 0);
print join( q{ }, map { ref $r->{$_} ? q{[} . join( q{,}, @{ $r->{$_} } ) . q{]} : $r->{$_} } sort keys %{$r} ), "\n";
```

```text
2.7 1 0.257
```

**Method:** Area under the estimate; `restricted` is true when the largest value is a limit.

### `kaplan_meier_interval`

**In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

**Call:** `use Math::RiceMath::Stats qw(kaplan_meier_interval);` then `kaplan_meier_interval( $cdf, $variance, $censoring, $level )`. For single precision, call `kaplan_meier_interval_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cdf` | array ref of numbers | none | The estimate. | 0 to 1 |
| `variance` | number | none | Its Greenwood variance. | 0 or more |
| `censoring` | number | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
| `level` | number | none | The confidence level. | above 0 and below 1 |

**Result:** a hash ref with `lower` and `upper`. Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(kaplan_meier_interval);
my $r = kaplan_meier_interval(0.4, 0.02, 0, 0.5);
print join( q{ }, map { ref $r->{$_} ? q{[} . join( q{,}, @{ $r->{$_} } ) . q{]} : $r->{$_} } sort keys %{$r} ), "\n";
```

```text
0.31216546762102 0.502083140341445
```

**Method:** Normal interval on a transformed scale, kept inside 0 to 1.

### `logrank_test`

**In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

**Call:** `use Math::RiceMath::Stats qw(logrank_test);` then `logrank_test( $x, $x_detected, $y, $y_detected, $censoring, $weight, $alternative )`. For single precision, call `logrank_test_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | The first sample. | finite values; a broken rule raises InvalidInput |
| `x_detected` | array ref of 0 and 1 | none | One flag per value of `x`: 1 measured, 0 limit. | each 0 or 1 |
| `y` | array ref of numbers | U | The second sample. | finite values; a broken rule raises InvalidInput |
| `y_detected` | array ref of 0 and 1 | none | One flag per value of `y`: 1 measured, 0 limit. | each 0 or 1 |
| `censoring` | number | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
| `weight` | number | none | 0 log-rank, 1 Gehan (`stats.CensoredWeight`). | 0 or 1 |
| `alternative` | number | none | 0 two-sided, 1 less, 2 greater (`stats.Alternative`). | 0 to 2 |

**Result:** a hash ref with `score`, `variance`, `statistic` and `p_value`. Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(logrank_test);
my $r = logrank_test([2.0, 3.0, 3.0, 5.0, 7.0], [1, 1, 0, 1, 0], [4.0, 6.0, 6.0, 8.0, 9.0, 10.0], [1, 1, 0, 1, 1, 0], 0, 0, 0);
print join( q{ }, map { ref $r->{$_} ? q{[} . join( q{,}, @{ $r->{$_} } ) . q{]} : $r->{$_} } sort keys %{$r} ), "\n";
```

```text
0.152724288952835 1.44307359307359 -1.42997467067187 1.01840440583947
```

**Method:** Weighted sum of observed minus expected events of the first sample, scaled by its variance.

### `generalized_kendall`

**In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

**Call:** `use Math::RiceMath::Stats qw(generalized_kendall);` then `generalized_kendall( $x, $x_detected, $x_censoring, $y, $y_detected, $y_censoring, $alternative )`. For single precision, call `generalized_kendall_f32` with the same arguments.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref of numbers | U | The first variable. | finite values; a broken rule raises InvalidInput |
| `x_detected` | array ref of 0 and 1 | none | One flag per value of `x`: 1 measured, 0 limit. | each 0 or 1 |
| `x_censoring` | number | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
| `y` | array ref of numbers | U | The second variable. | finite values; a broken rule raises InvalidInput |
| `y_detected` | array ref of 0 and 1 | none | One flag per value of `y`: 1 measured, 0 limit. | each 0 or 1 |
| `y_censoring` | number | none | 0 for lower limits, 1 for upper limits (`stats.Censoring`). | 0 or 1 |
| `alternative` | number | none | 0 two-sided, 1 less, 2 greater (`stats.Alternative`). | 0 to 2 |

**Result:** a hash ref with `tau`, `score`, `variance`, `statistic` and `p_value`. Unit: none.

**Errors:** An input is NaN or infinite, too short, of unequal length, or outside the limits in Inputs: Perl throws a `Math::RiceMath::Stats::Error::InvalidInput` object. The result is not defined, for example the data have no spread: Perl throws a `Math::RiceMath::Stats::Error::NoValue` object.

**Example:**

```perl
use Math::RiceMath::Stats qw(generalized_kendall);
my $r = generalized_kendall([1.0, 2.0, 2.0, 3.0, 4.0, 5.0], [1, 1, 0, 1, 0, 1], 0, [2.0, 1.0, 3.0, 3.0, 5.0, 4.0], [1, 1, 0, 1, 1, 0], 0, 0);
print join( q{ }, map { ref $r->{$_} ? q{[} . join( q{,}, @{ $r->{$_} } ) . q{]} : $r->{$_} } sort keys %{$r} ), "\n";
```

```text
0.040611807710742 16 2.04747154754132 0.762770071396474 61.0666666666667
```

**Method:** Sum of pair scores that are decided by the data; the variance counts the ties and the limits.

## Ratio of two sample means

These functions give the limits of mean(x) / mean(y) (the Fieller set). A limit that does not exist is `undef` in the result hash, never a number; the key `kind` names which limits exist: `bounded` (`lower` and `upper` exist), `outside` (`up_to` and `from` exist), `at_most` (only `upper`), `at_least` (only `lower`) or `unlimited` (no limit). The three forms below also have a single-precision form with the suffix `_f32`.

| Function | Arguments | Result |
|---|---|---|
| `ratio_of_means` / `ratio_of_means_f32` | `x, y, variances, confidence` | `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from`, `kind`. |
| `ratio_of_means_from_summary` / `ratio_of_means_from_summary_f32` | `mean1, sd1, n1, mean2, sd2, n2, variances, confidence` | The same keys. |
| `ratio_of_means_paired` / `ratio_of_means_paired_f32` | `x, y, confidence` | The same keys. |

### `ratio_of_means`

**Call:** `use Math::RiceMath::Stats qw(ratio_of_means);` then `ratio_of_means( $x, $y, $variances, $confidence )`. `variances` is 0 for pooled and 1 for Welch; `confidence` is in (0, 1).

**Result:** a hash ref. `ratio`, `df` and `t_quantile` are numbers. `lower`, `upper`, `up_to` and `from` are numbers or `undef`. `kind` is a text.

**Errors:** a mean of y that is zero, a value that is not finite, a count that is too small or a confidence outside (0, 1) throws `Math::RiceMath::Stats::Error::InvalidInput` or `Math::RiceMath::Stats::Error::NoValue`.

```perl
use Math::RiceMath::Stats qw(ratio_of_means);
my $r = ratio_of_means([12, 13.5, 11.8, 12.9, 13.1], [6.1, 5.8, 6.4, 6, 5.7], 0, 0.95);
print defined $r->{up_to} ? 'outside' : 'no half-line', q{ }, $r->{kind}, "\n";
```

### `ratio_of_means_from_summary`

**Call:** `use Math::RiceMath::Stats qw(ratio_of_means_from_summary);` then `ratio_of_means_from_summary( $mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence )`. The result is as for `ratio_of_means`.

### `ratio_of_means_paired`

**Call:** `use Math::RiceMath::Stats qw(ratio_of_means_paired);` then `ratio_of_means_paired( $x, $y, $confidence )`. `x` and `y` have equal length. The result is as for `ratio_of_means`.

## Errors

A failed call throws a `Math::RiceMath::Stats::Error` object. Catch it with `eval`, then test it with `->isa` or `->kind`. Do not match the explanation text. The subclasses are `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`, all under `Math::RiceMath::Stats::Error::`.

- `status`: the full status code.
- `kind` and `kind_name`: the class of the error, as a number and as text, such as `invalid_input`.
- `position`: the zero-based position of the argument, or -1.
- `field` and `reason`: the name of the input and the cause.
- `expected`, `found`, `index`, `expected_value` and `found_value`: set only when the C detail has them; otherwise they return `undef`.

The text of the exception holds the kind, the field and the reason. Each call has its own detail, so no error state is shared. `LibraryNotFound` has a load message and no numeric details. A wrong argument count or array shape throws an ordinary `croak` message, not an error object. The second Quick start program shows `eval` with `->isa`.

## Number types

All results are Perl numbers. A function without a suffix uses 64-bit binary floating point. A function with the suffix `_f32` rounds each floating input to 32-bit binary floating point and widens the result to a Perl number. Counts, indices and option codes are integers.

Option codes:

| Argument | Codes |
|---|---|
| `bias` | 0 biased, 1 corrected |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` | 0 through 8 select Hyndman-Fan types 1 through 9 |
| `alternative` | 0 two-sided, 1 less, 2 greater |
| test `method` | 0 exact, 1 asymptotic |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

## Accuracy

The tests compared every result of the underlying library with a high-precision reference value. The largest error of all functions in the shared validation report is 1.12 times the unit of rounding of the number type, scaled for the case. The Perl module adds no arithmetic: the Perl tests replay the Rust results through the module and compare them.

## Missing: running percentiles and histograms

This language does not have `RunningHistogram`, `QuantileSketch` or `push_slice_skipping` yet. Go and JavaScript have them.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

- **Unreleased:** The Perl module is in this repository. Install it with `cpanm Math::RiceMath::Stats@0.1.2`, or build it from a checkout as the Install section shows.
- **Unreleased:** This page now has a plain-words section for every function. It lists inputs, units, limits, results and errors, with examples that the tests run.
- **Rust 0.1.1 (2026-12-08):** The Perl module has the same 36 functions as this Rust release, with weighted percentiles, corrected weighted variances, the Hodges-Lehmann shift, correlation tests with p-values, a faster Kendall correlation and the conditional odds ratio with its interval.
- **Rust 0.1.0 (2026-12-08):** First release of the functions. Sorting, ranks, quantiles, means, spread measures, group tests, Fisher tests and correlations.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

## Group tests and sample records

These functions return Perl hash references for C result records and allocate scratch space internally.

### anova_one_way

`anova_one_way($values, $sizes)`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data; `confidence` is a fraction. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A hash reference with the named C result fields.

**It fails when:** A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `anova_one_way`; see the function reference.

### anova_one_way_from_summary

`anova_one_way_from_summary($counts, $means, $standard_deviations)`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Inputs:** `n`; `mean`; `sd`; `group_count`. Units are those of your data; `confidence` is a fraction.

**Result:** A hash reference with the named C result fields.

**It fails when:** `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `anova_one_way_from_summary`; see the function reference.

### bartlett

`bartlett($values, $sizes)`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Inputs:** `values`; `sizes`; `group_count`. Units are those of your data; `confidence` is a fraction. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A hash reference with the named C result fields.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `bartlett`; see the function reference.

### bartlett_from_summary

`bartlett_from_summary($counts, $variances)`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Inputs:** `n`; `variance`; `group_count`. Units are those of your data; `confidence` is a fraction.

**Result:** A hash reference with the named C result fields.

**It fails when:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `bartlett_from_summary`; see the function reference.

### brown_forsythe

`brown_forsythe($values, $sizes)`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Inputs:** `values`; `sizes`; `group_count`; `work`. Units are those of your data; `confidence` is a fraction. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A hash reference with the named C result fields.

**It fails when:** the inputs of `levene` are invalid. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `brown_forsythe`; see the function reference.

### cohen_d

`cohen_d($x, $y)`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** Returns a scalar effect size.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `cohen_d`; see the function reference.

### compare_paired

Call `compare_paired` with the arguments below.

`compare_paired($before, $after, $confidence)`

**In plain words:** Compare before and after values of the same items in one record.

Returns a hash reference with counts, differences, test results, intervals and effect size.

### compare_two_groups

Call `compare_two_groups` with the arguments below.

`compare_two_groups($x, $y, $confidence)`

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.

Returns a hash reference with counts, means, test results, intervals and effect sizes.

### describe_sample

Call `describe_sample` with the arguments below.

`describe_sample($data, $confidence)`

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

Returns a hash reference with the C summary fields; absent skewness and kurtosis are undef.

### f_test_variances

`f_test_variances($x, $y)`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** A hash reference with the named C result fields.

**It fails when:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `f_test_variances`; see the function reference.

### fit_work_len

Call `fit_work_len` with the arguments below.

`fit_work_len($n, $p)`

**In plain words:** Tell how much work memory a QR fit needs. Use this to size the work slice.

Returns the number of workspace values for a fit; overflow returns the C size limit.

### hedges_g

`hedges_g($x, $y)`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Inputs:** `x`; `y`. Units are those of your data; `confidence` is a fraction.

**Result:** Returns a scalar effect size.

**It fails when:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `hedges_g`; see the function reference.

### kruskal_wallis

`kruskal_wallis($values, $sizes)`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Inputs:** `values`; `sizes`; `group_count`; `scratch`; `order`. Units are those of your data; `confidence` is a fraction. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A hash reference with the named C result fields.

**It fails when:** A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `kruskal_wallis`; see the function reference.

### levene

`levene($values, $sizes, $centre, $trim)`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Inputs:** `values`; `sizes`; `group_count`; `centre`; `trim`; `work`. Units are those of your data; `confidence` is a fraction. `centre`: 0 mean, 1 median, 2 trimmed by the fraction `trim`. `scratch`, `order` and `work` are buffers that you own; see the Rust page for their sizes. The groups are one flat array `values` of all groups end to end and an array `sizes` with the length of each group; `group_count` is the number of groups.

**Result:** A hash reference with the named C result fields.

**It fails when:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal. A library error throws a Math::RiceMath::Stats::Error object.

**Method:** The same method as the Rust function `levene`; see the function reference.

### running_histogram_init

Call `running_histogram_init` with the arguments below.

`running_histogram_init($edges)`

Returns an opaque state hash that owns the C state and its edge and count buffers. Keep it unchanged until the last call. The input edges are copied.

### running_histogram_merge

Call `running_histogram_merge` with the arguments below.

`running_histogram_merge($state, $other)`

Adds the other histogram to state and returns state. Both histograms must have identical edges.

### running_histogram_push_array

Call `running_histogram_push_array` with the arguments below.

`running_histogram_push_array($state, $data)`

Adds finite values and returns state. A rejected array leaves the histogram unchanged.

### running_histogram_push_array_skipping

Call `running_histogram_push_array_skipping` with the arguments below.

`running_histogram_push_array_skipping($state, $data)`

Adds finite values and returns the number of nonfinite values skipped.

### running_histogram_quantile_bins

Call `running_histogram_quantile_bins` with the arguments below.

`running_histogram_quantile_bins($state, $q)`

Returns a hash reference with `lower` and `upper`, the edges of the bin that holds the quantile `$q` in [0, 1].

### running_sketch_init

Call `running_sketch_init` with the arguments below.

`running_sketch_init($relative_error, $min_abs, $length)`

Returns an opaque state hash that owns the C state and two count buffers of `$length` values each. Keep it unchanged until the last call.

### running_sketch_merge

Call `running_sketch_merge` with the arguments below.

`running_sketch_merge($state, $other)`

Adds the other sketch to state and returns state. Error, range and length must be equal.

### running_sketch_push_array

Call `running_sketch_push_array` with the arguments below.

`running_sketch_push_array($state, $data)`

Adds finite values and returns state. A rejected array leaves the sketch unchanged.

### running_sketch_push_array_skipping

Call `running_sketch_push_array_skipping` with the arguments below.

`running_sketch_push_array_skipping($state, $data)`

Adds finite values and returns the number of nonfinite values skipped.

### running_sketch_quantile

Call `running_sketch_quantile` with the arguments below.

`running_sketch_quantile($state, $q)`

Returns a hash reference with `value` and `bound_holds` (1 when the relative error bound holds, else 0) for the quantile `$q` in [0, 1].

### t_test_one_sample

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

Call `t_test_one_sample` with the arguments below.

`t_test_one_sample($x, $mu0, $confidence)`

Returns a hash reference with statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low and ci_high.

### t_test_one_sample_from_summary

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

Call `t_test_one_sample_from_summary` with the arguments below.

`t_test_one_sample_from_summary($mean, $sd, $n, $mu0, $confidence)`

Returns the t test hash reference (see t_test_one_sample) from a mean, standard deviation and count.

### t_test_paired

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

Call `t_test_paired` with the arguments below.

`t_test_paired($x, $y, $confidence)`

Returns the t test hash reference (see t_test_one_sample) for x minus y.

### t_test_two_sample

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

Call `t_test_two_sample` with the arguments below.

`t_test_two_sample($x, $y, $variances, $confidence)`

Returns the t test hash reference (see t_test_one_sample). `$variances` is 0 for pooled and 1 for Welch.

### t_test_two_sample_from_summary

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

Call `t_test_two_sample_from_summary` with the arguments below.

`t_test_two_sample_from_summary($mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence)`

Returns the t test hash reference (see t_test_one_sample) from two summaries. `$variances` is 0 for pooled and 1 for Welch.

### theil_sen_work_len

Call `theil_sen_work_len` with the arguments below.

`theil_sen_work_len($n)`

Returns the number of workspace values of a Theil-Sen fit of n points.

The running moments and running weighted C functions use the existing class methods `RunningMoments` and `RunningWeighted` (`new`, `push`, `push_array`, `merge` and one getter per result).

The covariance and exponential streaming C functions use the existing class methods listed in the Perl README. Constructors call the C init functions.

## Technical notes

FFI::Platypus 2.x calls the existing C ABI without a compiled Perl extension.
The Rust core computes the statistics; the Perl layer handles arrays, options,
results and per-call errors. FFI::Platypus is the only runtime dependency.
Tests use Test2::V0. The shared C library must be built separately and made
available at runtime; it is not bundled in the Perl tarball.

Run the repository gate from its root with `bash tools/gate.sh`. Its Perl steps:

- Compile every `.pm`, `.t`, `.pl` and `Makefile.PL` with `perl -c`, and check
  module POD with `podchecker`.
- Run `perlcritic --profile perl/.perlcriticrc` at severity 3 when installed.
- Compare each file with `perltidy --profile=perl/.perltidyrc -st` when installed.
- Build the release C library and Rust fixture results, then run
  `prove -I perl/lib -r perl/t` with `RICEMATH_STATS_LIB` and
  `RICEMATH_STATS_RESULTS` pointing at those outputs.

The gate prints a skip reason when an optional linter or required Perl test
module is unavailable. Lint exceptions use only
`## no critic (Policy::Name) -- reason` on the smallest affected item.
`20-docs.t` checks the example source, every output line and every export name.
`21-dist.t` copies the distribution to a temporary directory outside the checkout,
runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks the tarball.
It skips with a reason when make is unavailable. It leaves no distribution build
files in the checkout. No CPAN upload is part of these checks.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
