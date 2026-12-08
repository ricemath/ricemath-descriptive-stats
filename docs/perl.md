# Perl

## Status

[Math::RiceMath::Stats](../perl/) is not on CPAN. The distribution exposes all
36 statistical functions through the C library, each with a binary64 function
and a binary32 `_f32` twin: 72 optional exports. Nothing is exported by default.
The distribution is licensed MIT OR Apache-2.0.

## Why this route

FFI::Platypus 2.x calls the existing C ABI without a compiled Perl extension.
The Rust core computes the statistics; the Perl layer handles arrays, options,
results and per-call errors. FFI::Platypus is the only runtime dependency.
Tests use Test2::V0. The shared C library must be built separately and made
available at runtime; it is not bundled in the Perl tarball.

## Setup

Use Perl 5.20 or newer. Install FFI::Platypus 2.00 or newer and Test2::V0 with
your Perl package manager. From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-descriptive-stats-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader defaults to `target/release/libricemath_descriptive_stats_capi.so` relative to
the checkout, or `libricemath_descriptive_stats_capi.dylib` on macOS. For an installed Perl
distribution, or another C build, set `RICEMATH_STATS_LIB` to the shared library's
absolute path before the first statistical call:

```sh
RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" \
  perl -Iperl/lib perl/examples/example.pl
```

To install the Perl distribution locally, run `perl Makefile.PL`, `make` and
`make install` from `perl/`, with your normal local-install options. Keep the
shared library installed separately and set the override above. Library loading
is lazy: importing names alone does not load the C library. An unavailable
library throws `Math::RiceMath::Stats::Error::LibraryNotFound` when first used;
its message names the selected path and repository fallback. The current loader
handles the Unix shared-library names above.

## API

Import selected names, for example `use Math::RiceMath::Stats qw(mean mad);`,
or call fully qualified names. All arguments are required and positional.
Samples, weights and workspace buffers are array references. A `table` is a
flat array reference of four unsigned 64-bit counts in row order, such as
`[1, 9, 11, 3]`, rather than an array of rows.

Input arrays are copied, so sorting operations preserve the caller's sample
order. `sort_values` returns a sorted array reference. `rank` fills `order`
and `out` in place and returns `out`; any extra tail of `out` is retained.
`scratch` is caller-sized workspace and is updated in place. Allocate the
stated capacity, for example `[(0) x (3 * @{$x})]` for Spearman correlation.
Lengths and scalar output pointers of the C interface are omitted in Perl.

The table lists every member of `@EXPORT_OK`. Both names in a row take the same
arguments. The unsuffixed function uses binary64; `_f32` rounds floating inputs
to binary32 and widens its binary32 results to Perl numbers. Counts, indices
and option codes keep their integer C types. Tests return a hash reference
with `statistic` and `p_value`; intervals return `lower` and `upper`.

| Functions | Arguments | Result |
|---|---|---|
| `pearson_test` / `pearson_test_f32` | `x, y, alternative` | Pearson r and p-value hash |
| `spearman_test` / `spearman_test_f32` | `x, y, alternative, scratch` | Spearman rho and p-value hash |
| `pearson` / `pearson_f32` | `x, y` | Pearson r |
| `spearman` / `spearman_f32` | `x, y, scratch` | Spearman rho |
| `kendall_tau_b` / `kendall_tau_b_f32` | `x, y` | Kendall tau-b |
| `kendall_tau_b_merge` / `kendall_tau_b_merge_f32` | `x, y, scratch` | Kendall tau-b by merge counting |
| `fisher_exact` / `fisher_exact_f32` | `table, alternative` | Sample odds ratio and exact p-value hash |
| `fisher_conditional_odds_ratio` / `fisher_conditional_odds_ratio_f32` | `table` | Conditional odds ratio |
| `fisher_odds_ratio_interval` / `fisher_odds_ratio_interval_f32` | `table, confidence, alternative` | Odds ratio interval hash |
| `mann_whitney` / `mann_whitney_f32` | `x, y, alternative, method, continuity, scratch` | U of x and p-value hash |
| `mean` / `mean_f32` | `data` | Arithmetic mean |
| `variance` / `variance_f32` | `data, bias` | Variance |
| `skewness` / `skewness_f32` | `data, bias` | Skewness |
| `kurtosis` / `kurtosis_f32` | `data, bias` | Excess kurtosis |
| `weighted_mean` / `weighted_mean_f32` | `data, weights` | Weighted mean |
| `weighted_variance` / `weighted_variance_f32` | `data, weights` | Biased weighted variance |
| `weighted_variance_frequency` / `weighted_variance_frequency_f32` | `data, weights` | Frequency-weight corrected variance |
| `weighted_variance_reliability` / `weighted_variance_reliability_f32` | `data, weights` | Reliability-weight corrected variance |
| `sort_values` / `sort_values_f32` | `data` | Sorted array reference |
| `median` / `median_f32` | `data` | Median |
| `rank` / `rank_f32` | `data, method, order, out` | Rank array reference; fills both buffers |
| `trimmed_mean` / `trimmed_mean_f32` | `data, proportion` | Trimmed mean |
| `winsorized_mean` / `winsorized_mean_f32` | `data, proportion` | Winsorized mean |
| `hodges_lehmann` / `hodges_lehmann_f32` | `data, scratch` | Hodges-Lehmann location |
| `hodges_lehmann_shift` / `hodges_lehmann_shift_f32` | `x, y, scratch` | Hodges-Lehmann shift |
| `quantile` / `quantile_f32` | `data, p, kind` | Sample quantile |
| `quantile_sorted` / `quantile_sorted_f32` | `sorted, p, kind` | Quantile of ascending data |
| `iqr` / `iqr_f32` | `data, kind` | Interquartile range |
| `weighted_quantile` / `weighted_quantile_f32` | `data, weights, p` | Weighted quantile |
| `weighted_quantile_sorted` / `weighted_quantile_sorted_f32` | `sorted, weights, p` | Weighted quantile of ascending data |
| `weighted_median` / `weighted_median_f32` | `data, weights` | Weighted median |
| `mad` / `mad_f32` | `data, scratch` | Raw median absolute deviation |
| `mad_normal` / `mad_normal_f32` | `data, scratch` | Normal-consistent MAD |
| `sn` / `sn_f32` | `data, scratch` | Sn scale |
| `qn` / `qn_f32` | `data, scratch` | Qn scale |
| `wilcoxon` / `wilcoxon_f32` | `data, zero, alternative, method, continuity, scratch` | T+ and p-value hash |

Options use the [C API](c-api.md) codes:

| Argument | Codes |
|---|---|
| `bias` | 0 biased, 1 corrected |
| rank `method` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| quantile `kind` | 0 through 8 select Hyndman-Fan types 1 through 9 |
| `alternative` | 0 two-sided, 1 less, 2 greater |
| test `method` | 0 exact, 1 asymptotic |
| `continuity` | 0 false, 1 true |
| Wilcoxon `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

For capacities, let n be the sample length, or length of x, and m the length of y.
`rank` needs n entries each in `order` and `out`. Spearman and merge Kendall
need 3n scratch entries; MAD needs n; Sn needs 2n; Qn needs n(n-1)/2;
Hodges-Lehmann location needs n(n+1)/2 and shift needs nm. Mann-Whitney needs
max(n+m, floor(nm/2)+1) for exact or n+m for asymptotic. Wilcoxon needs
max(n, floor(r(r+1)/4)+1) for exact, where r is the number of ranked nonzero
differences, or n for asymptotic. See the [specifications](../spec/) for exact
method restrictions, size limits, units and algorithm costs.

Data must be finite; paired samples and data/weights must have matching lengths.
Weights must be nonnegative with positive sum. Quantile p lies in [0, 1], and
cut proportions in [0, 1/2). Sorted APIs check ascending order. Exact rank tests
can reject ties or sizes beyond the selected precision's count limit. There is
no automatic method selection. Fisher sample odds ratios may be infinite or NaN
at zero cells. Sn and Qn use asymptotic normal constants without small-sample
corrections. Exact binary jump rules can differ from other libraries at quantile
and trimming boundaries.

## Errors

Nonzero C status codes throw a `Math::RiceMath::Stats::Error` object. Branch
with `->isa` or `->kind`, rather than matching explanation text. The subclasses
are `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` and
`LibraryNotFound`, all under `Math::RiceMath::Stats::Error::`. The example below
catches `InvalidInput` using `eval` and `->isa` and rethrows unexpected errors.

For C errors, accessors are `status` (the full code), `kind`, `kind_name`,
`position` (zero-based C argument position, or -1), `field` and `reason`.
`expected`, `found`, `index`, `expected_value` and `found_value` are present only
when the C detail marks them as set; otherwise their accessors return `undef`.
The exception string includes the kind, field and reason. Each call has its own
detail; there is no shared error state. `LibraryNotFound` carries a load message,
not C numeric details. Perl argument count or array-shape errors use ordinary
`croak` messages rather than C error objects.

## Lint and tests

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

## Example

Run [perl/examples/example.pl](../perl/examples/example.pl) using the setup above.
The following source and output are checked by `perl/t/20-docs.t`.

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
