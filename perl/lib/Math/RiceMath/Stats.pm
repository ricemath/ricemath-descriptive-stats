package Math::RiceMath::Stats;

use 5.020;
use strict;
use warnings;

use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;

our $VERSION = 'v0.1.1';
our @EXPORT_OK;
use Math::RiceMath::Stats::FFI;
my @table = (
    'pearson_test rm_stats_pearson_test x y alternative',
    'spearman_test rm_stats_spearman_test x y alternative scratch',
    'pearson rm_stats_pearson x y',
    'spearman rm_stats_spearman x y scratch',
    'kendall_tau_b rm_stats_kendall_tau_b x y',
    'kendall_tau_b_merge rm_stats_kendall_tau_b_merge x y scratch',
    'fisher_exact rm_stats_fisher_exact table alternative',
    'fisher_conditional_odds_ratio rm_stats_fisher_conditional_odds_ratio table',
    'fisher_odds_ratio_interval rm_stats_fisher_odds_ratio_interval table confidence alternative',
    'mann_whitney rm_stats_mann_whitney x y alternative method continuity scratch',
    'mean rm_stats_mean data',
    'variance rm_stats_variance data bias',
    'skewness rm_stats_skewness data bias',
    'kurtosis rm_stats_kurtosis data bias',
    'weighted_mean rm_stats_weighted_mean data weights',
    'weighted_variance rm_stats_weighted_variance data weights',
    'weighted_variance_frequency rm_stats_weighted_variance_frequency data weights',
    'weighted_variance_reliability rm_stats_weighted_variance_reliability data weights',
    'sort_values rm_stats_sort_values data',
    'median rm_stats_median data',
    'rank rm_stats_rank data method order out',
    'trimmed_mean rm_stats_trimmed_mean data proportion',
    'winsorized_mean rm_stats_winsorized_mean data proportion',
    'hodges_lehmann rm_stats_hodges_lehmann data scratch',
    'hodges_lehmann_shift rm_stats_hodges_lehmann_shift x y scratch',
    'quantile rm_stats_quantile data p kind',
    'quantile_sorted rm_stats_quantile_sorted sorted p kind',
    'iqr rm_stats_iqr data kind',
    'weighted_quantile rm_stats_weighted_quantile data weights p',
    'weighted_quantile_sorted rm_stats_weighted_quantile_sorted sorted weights p',
    'weighted_median rm_stats_weighted_median data weights',
    'mad rm_stats_mad data scratch',
    'mad_normal rm_stats_mad_normal data scratch',
    'sn rm_stats_sn data scratch',
    'qn rm_stats_qn data scratch',
    'wilcoxon rm_stats_wilcoxon data zero alternative method continuity scratch',
);

for my $row (@table) {
    my ( $name, $cname, @args ) = split /\s+/xms, $row;
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : '' );
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public functions.
        my $bound;
        *{$public} = sub {
            $bound //= Math::RiceMath::Stats::FFI::binding( $cname . ( $single ? '_f32' : '' ),
                \@args, $single );
            return $bound->(@_);
        };
    }
}

sub library_names {
    my ($os) = @_;
    return qw(ricemath_descriptive_stats_capi.dll libricemath_descriptive_stats_capi.dll)
        if $os eq 'MSWin32';
    return ('libricemath_descriptive_stats_capi.dylib') if $os eq 'darwin';
    return ('libricemath_descriptive_stats_capi.so');
}

sub in_directories {
    my ( $names, @directories ) = @_;
    for my $directory (@directories) {
        next if !defined $directory || ref $directory || !length $directory;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $directory, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub library_path {
    my @names = library_names($^O);
    my $root  = dirname( File::Spec->rel2abs(__FILE__) );
    $root = dirname($root) for 1 .. 4;
    my $release  = File::Spec->catdir( $root, 'target', 'release' );
    my $override = $ENV{RICEMATH_STATS_LIB};
    if ( defined $override && length $override ) {
        return $override if -f $override;
    }
    else {
        my @alien = eval { require Alien::RiceMath; Alien::RiceMath->dynamic_libs(); };
        for my $path (@alien) { return $path if defined $path && -f $path; }
        my $path = in_directories( \@names,
            map { ref $_ ? () : File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Stats) ) }
                @INC );
        return $path if defined $path;
        $path = eval {
            require FFI::CheckLib;
            FFI::CheckLib::find_lib( lib => 'ricemath_descriptive_stats_capi' );
        };
        return $path if defined $path && -f $path;
        my $variable
            = $^O eq 'MSWin32' ? 'PATH' : $^O eq 'darwin' ? 'DYLD_LIBRARY_PATH' : 'LD_LIBRARY_PATH';
        my $separator = $^O eq 'MSWin32' ? qr/;/xms : qr/:/xms;
        $path = in_directories(
            \@names,
            split( $separator, $ENV{$variable} // '' ),
            qw(/usr/local/lib /usr/lib /opt/homebrew/lib), $release
        );
        return $path if defined $path;
    }
    (   bless {
                  message => 'LibraryNotFound: RICEMATH_STATS_LIB='
                . ( $override // '' )
                . '; platform library='
                . join( ', ', @names )
                . "; repository library=$release; get prebuilt archives: "
                . 'https://github.com/ricemath/ricemath-descriptive-stats/releases'
        },
        'Math::RiceMath::Stats::Error::LibraryNotFound'
    )->throw;
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::Stats - Statistics through the RiceMath C library

=head1 DESCRIPTION

This distribution provides the foundation for Perl bindings to the RiceMath
statistics C library through FFI::Platypus 2.x. Functions accept positional
arguments. Slices and scratch are array references; table is four row-major
unsigned counts. Scratch must have the capacity required by the Rust API and
is updated in place. Inputs must be finite. Functions return a number or a hash
with statistic/p_value (tests), or lower/upper (intervals). The _f32 variants
round inputs and outputs to single precision. Nothing is exported by default.

Scratch needs 3*n for rank correlations, with n = length(x). Mann-Whitney
needs max(m+n, floor(m*n/2)+1) for exact or m+n for asymptotic tests.

Options use C codes: alternative 0 two-sided, 1 less, 2 greater; bias 0 biased,
1 corrected; method 0 exact, 1 asymptotic; continuity 0 false, 1 true.
Rank method is 0 average, 1 min, 2 max, 3 dense, 4 ordinal. Quantile kind 0
through 8 selects Hyndman-Fan types 1 through 9. Wilcoxon zero is 0 Wilcox,
1 Pratt, 2 Zsplit. Data given to quantile, median, trimmed and winsorized means,
iqr, weighted quantile, weighted median and mad is copied, so the caller keeps
the original order. Wilcoxon returns statistic and p_value.

=head1 FUNCTIONS

    pearson_test / pearson_test_f32 (x, y, alternative): Pearson coefficient and p-value.
    spearman_test / spearman_test_f32 (x, y, alternative, scratch): Spearman coefficient and p-value; scratch: 3*n.
    pearson / pearson_f32 (x, y): Pearson coefficient.
    spearman / spearman_f32 (x, y, scratch): Spearman coefficient; scratch: 3*n.
    kendall_tau_b / kendall_tau_b_f32 (x, y): Kendall tau-b.
    kendall_tau_b_merge / kendall_tau_b_merge_f32 (x, y, scratch): Merge tau-b; scratch: 3*n.
    fisher_exact / fisher_exact_f32 (table, alternative): Sample odds ratio and exact p-value.
    fisher_conditional_odds_ratio / fisher_conditional_odds_ratio_f32 (table): Conditional odds ratio.
    fisher_odds_ratio_interval / fisher_odds_ratio_interval_f32 (table, confidence, alternative): Odds ratio interval.
    mann_whitney / mann_whitney_f32 (x, y, alternative, method, continuity, scratch): U of x and p-value.
    mean / mean_f32 (data): Arithmetic mean.
    variance / variance_f32 (data, bias): Variance.
    skewness / skewness_f32 (data, bias): Skewness.
    kurtosis / kurtosis_f32 (data, bias): Excess kurtosis.
    weighted_mean / weighted_mean_f32 (data, weights): Weighted mean.
    weighted_variance / weighted_variance_f32 (data, weights): Biased weighted variance.
    weighted_variance_frequency / weighted_variance_frequency_f32 (data, weights): Frequency-weight corrected variance.
    weighted_variance_reliability / weighted_variance_reliability_f32 (data, weights): Reliability-weight corrected variance.
    sort_values / sort_values_f32 (data): Sorted copy of the values, ascending; the input is unchanged.
    median / median_f32 (data): Median.
    rank / rank_f32 (data, method, order, out): Ranks; order and out are filled in place, each with length(data); returns out.
    trimmed_mean / trimmed_mean_f32 (data, proportion): Trimmed mean.
    winsorized_mean / winsorized_mean_f32 (data, proportion): Winsorized mean.
    hodges_lehmann / hodges_lehmann_f32 (data, scratch): Hodges-Lehmann location; scratch: n*(n+1)/2.
    hodges_lehmann_shift / hodges_lehmann_shift_f32 (x, y, scratch): Hodges-Lehmann shift; scratch: m*n.
    quantile / quantile_f32 (data, p, kind): Quantile of type kind.
    quantile_sorted / quantile_sorted_f32 (sorted, p, kind): Quantile of sorted data.
    iqr / iqr_f32 (data, kind): Interquartile range.
    weighted_quantile / weighted_quantile_f32 (data, weights, p): Weighted quantile.
    weighted_quantile_sorted / weighted_quantile_sorted_f32 (sorted, weights, p): Weighted quantile of sorted data.
    weighted_median / weighted_median_f32 (data, weights): Weighted median.
    mad / mad_f32 (data, scratch): Median absolute deviation; scratch: n.
    mad_normal / mad_normal_f32 (data, scratch): Normal-consistent MAD; scratch: n.
    sn / sn_f32 (data, scratch): Sn scale; scratch: n.
    qn / qn_f32 (data, scratch): Qn scale; scratch: n*(n-1)/2.
    wilcoxon / wilcoxon_f32 (data, zero, alternative, method, continuity, scratch): Signed-rank statistic and p-value; scratch: n for asymptotic, more for exact.

=head1 NATIVE LIBRARY

Set RICEMATH_STATS_LIB to a shared library file to select it directly.
A missing override raises LibraryNotFound without a fallback search.
Otherwise, the loader checks Alien::RiceMath, installed distribution share
folders, FFI::CheckLib, system library paths, and the repository release folder.
The Alien and CheckLib modules are optional.
Linux uses .so files. macOS uses .dylib files. Windows uses .dll files.
Get prebuilt archives from
L<https://github.com/ricemath/ricemath-descriptive-stats/releases>.

=head1 ERRORS

Nonzero C codes throw a L<Math::RiceMath::Stats::Error> subclass with that
call's detail. Inspect kind or class to branch, rather than reason text.
LibraryNotFound names the override and repository locations when loading fails.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
