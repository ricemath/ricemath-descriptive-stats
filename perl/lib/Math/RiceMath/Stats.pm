package Math::RiceMath::Stats;

use 5.020;
use strict;
use warnings;

use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;

our $VERSION = 'v0.1.2';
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

sub _install_table {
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
    return;
}

sub _reexport {
    my ($module) = @_;
    for my $public ( $module->names() ) {
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Re-export the functions of a module.
        *{$public} = \&{ $module . '::' . $public };
    }
    return;
}

_install_table();
require Math::RiceMath::Stats::Analysis;
_reexport('Math::RiceMath::Stats::Analysis');
require Math::RiceMath::Stats::Counts;
_reexport('Math::RiceMath::Stats::Counts');
require Math::RiceMath::Stats::Streaming;
require Math::RiceMath::Stats::Samples;
_reexport('Math::RiceMath::Stats::Samples');
require Math::RiceMath::Stats::Ratio;
_reexport('Math::RiceMath::Stats::Ratio');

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
    my $why
        = defined $override && length $override
        ? "RICEMATH_STATS_LIB=$override does not exist"
        : 'RICEMATH_STATS_LIB is not set';
    (   bless {
                  message => "LibraryNotFound: $why, so the C library file $names[0] is missing; "
                . 'set RICEMATH_STATS_LIB to its path, or build it with '
                . 'cargo build --release -p ricemath-descriptive-stats-capi into '
                . "$release, or download the C archive from "
                . 'https://github.com/ricemath/ricemath-descriptive-stats/releases'
        },
        'Math::RiceMath::Stats::Error::LibraryNotFound'
    )->throw;
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::Stats - Descriptive statistics, rank tests and robust scale estimates from the verified RiceMath Rust core

=head1 VERSION

This document describes version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Stats qw(mean quantile pearson);

    my $data = [ 9, 1, 5, 3, 7 ];
    printf "mean: %.2f\n",          mean($data);
    printf "type 7 median: %.2f\n", quantile( $data, 0.5, 6 );
    printf "Pearson r: %.2f\n",     pearson( [ 1, 2, 3 ], [ 2, 4, 6 ] );

=head1 DESCRIPTION

This module calculates descriptive statistics, correlations, rank tests,
quantiles and robust scale estimates. It calls the verified Rust core
through the C<ricemath-descriptive-stats-capi> C shared library with
L<FFI::Platypus>. Get prebuilt binaries at
L<https://github.com/ricemath/ricemath-descriptive-stats/releases>, or set
C<RICEMATH_STATS_LIB> to the library file.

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

=head1 INSTALLATION

Install the prebuilt C<ricemath-descriptive-stats-capi> shared library from
L<https://github.com/ricemath/ricemath-descriptive-stats/releases>, or set
C<RICEMATH_STATS_LIB>. Then run:

    cpanm Math::RiceMath::Stats

This needs Perl 5.20 or later and C<FFI::Platypus> 2.00 or later.

=head1 EXPORTS

Nothing is exported by default. Name each function in the import list:

    use Math::RiceMath::Stats qw(mean median);

All functions are in C<@EXPORT_OK>.

=head1 FUNCTIONS

=head2 pearson_test

Pearson coefficient and p-value.

The L</pearson_test_f32> form is the single-precision variant.

Call form:

    pearson_test($x, $y, $alternative)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(pearson_test);
    my $result = pearson_test($x, $y, $alternative);

=head2 pearson_test_f32

Pearson coefficient and p-value.

This is the single-precision form of L</pearson_test>. It rounds inputs and outputs to single precision.

Call form:

    pearson_test_f32($x, $y, $alternative)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(pearson_test_f32);
    my $result = pearson_test_f32($x, $y, $alternative);

=head2 spearman_test

Spearman coefficient and p-value; scratch: 3*n.

The L</spearman_test_f32> form is the single-precision variant.

Call form:

    spearman_test($x, $y, $alternative, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(spearman_test);
    my $result = spearman_test($x, $y, $alternative, $scratch);

=head2 spearman_test_f32

Spearman coefficient and p-value; scratch: 3*n.

This is the single-precision form of L</spearman_test>. It rounds inputs and outputs to single precision.

Call form:

    spearman_test_f32($x, $y, $alternative, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(spearman_test_f32);
    my $result = spearman_test_f32($x, $y, $alternative, $scratch);

=head2 pearson

Pearson coefficient.

The L</pearson_f32> form is the single-precision variant.

Call form:

    pearson($x, $y)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(pearson);
    my $result = pearson($x, $y);

=head2 pearson_f32

Pearson coefficient.

This is the single-precision form of L</pearson>. It rounds inputs and outputs to single precision.

Call form:

    pearson_f32($x, $y)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(pearson_f32);
    my $result = pearson_f32($x, $y);

=head2 spearman

Spearman coefficient; scratch: 3*n.

The L</spearman_f32> form is the single-precision variant.

Call form:

    spearman($x, $y, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(spearman);
    my $result = spearman($x, $y, $scratch);

=head2 spearman_f32

Spearman coefficient; scratch: 3*n.

This is the single-precision form of L</spearman>. It rounds inputs and outputs to single precision.

Call form:

    spearman_f32($x, $y, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(spearman_f32);
    my $result = spearman_f32($x, $y, $scratch);

=head2 kendall_tau_b

Kendall tau-b.

The L</kendall_tau_b_f32> form is the single-precision variant.

Call form:

    kendall_tau_b($x, $y)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(kendall_tau_b);
    my $result = kendall_tau_b($x, $y);

=head2 kendall_tau_b_f32

Kendall tau-b.

This is the single-precision form of L</kendall_tau_b>. It rounds inputs and outputs to single precision.

Call form:

    kendall_tau_b_f32($x, $y)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(kendall_tau_b_f32);
    my $result = kendall_tau_b_f32($x, $y);

=head2 kendall_tau_b_merge

Merge tau-b; scratch: 3*n.

The L</kendall_tau_b_merge_f32> form is the single-precision variant.

Call form:

    kendall_tau_b_merge($x, $y, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(kendall_tau_b_merge);
    my $result = kendall_tau_b_merge($x, $y, $scratch);

=head2 kendall_tau_b_merge_f32

Merge tau-b; scratch: 3*n.

This is the single-precision form of L</kendall_tau_b_merge>. It rounds inputs and outputs to single precision.

Call form:

    kendall_tau_b_merge_f32($x, $y, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(kendall_tau_b_merge_f32);
    my $result = kendall_tau_b_merge_f32($x, $y, $scratch);

=head2 fisher_exact

Sample odds ratio and exact p-value.

The L</fisher_exact_f32> form is the single-precision variant.

Call form:

    fisher_exact($table, $alternative)

Inputs: C<$table> is an array reference of four row-major unsigned counts. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(fisher_exact);
    my $result = fisher_exact($table, $alternative);

=head2 fisher_exact_f32

Sample odds ratio and exact p-value.

This is the single-precision form of L</fisher_exact>. It rounds inputs and outputs to single precision.

Call form:

    fisher_exact_f32($table, $alternative)

Inputs: C<$table> is an array reference of four row-major unsigned counts. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(fisher_exact_f32);
    my $result = fisher_exact_f32($table, $alternative);

=head2 fisher_conditional_odds_ratio

Conditional odds ratio.

The L</fisher_conditional_odds_ratio_f32> form is the single-precision variant.

Call form:

    fisher_conditional_odds_ratio($table)

Inputs: C<$table> is an array reference of four row-major unsigned counts. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(fisher_conditional_odds_ratio);
    my $result = fisher_conditional_odds_ratio($table);

=head2 fisher_conditional_odds_ratio_f32

Conditional odds ratio.

This is the single-precision form of L</fisher_conditional_odds_ratio>. It rounds inputs and outputs to single precision.

Call form:

    fisher_conditional_odds_ratio_f32($table)

Inputs: C<$table> is an array reference of four row-major unsigned counts. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(fisher_conditional_odds_ratio_f32);
    my $result = fisher_conditional_odds_ratio_f32($table);

=head2 fisher_odds_ratio_interval

Odds ratio interval.

The L</fisher_odds_ratio_interval_f32> form is the single-precision variant.

Call form:

    fisher_odds_ratio_interval($table, $confidence, $alternative)

Inputs: C<$table> is an array reference of four row-major unsigned counts. C<$confidence> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<lower> and C<upper>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(fisher_odds_ratio_interval);
    my $result = fisher_odds_ratio_interval($table, $confidence, $alternative);

=head2 fisher_odds_ratio_interval_f32

Odds ratio interval.

This is the single-precision form of L</fisher_odds_ratio_interval>. It rounds inputs and outputs to single precision.

Call form:

    fisher_odds_ratio_interval_f32($table, $confidence, $alternative)

Inputs: C<$table> is an array reference of four row-major unsigned counts. C<$confidence> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<lower> and C<upper>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(fisher_odds_ratio_interval_f32);
    my $result = fisher_odds_ratio_interval_f32($table, $confidence, $alternative);

=head2 mann_whitney

U of x and p-value.

The L</mann_whitney_f32> form is the single-precision variant.

Call form:

    mann_whitney($x, $y, $alternative, $method, $continuity, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$method> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$continuity> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mann_whitney);
    my $result = mann_whitney($x, $y, $alternative, $method, $continuity, $scratch);

=head2 mann_whitney_f32

U of x and p-value.

This is the single-precision form of L</mann_whitney>. It rounds inputs and outputs to single precision.

Call form:

    mann_whitney_f32($x, $y, $alternative, $method, $continuity, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$method> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$continuity> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mann_whitney_f32);
    my $result = mann_whitney_f32($x, $y, $alternative, $method, $continuity, $scratch);

=head2 mean

Arithmetic mean.

The L</mean_f32> form is the single-precision variant.

Call form:

    mean($data)

Inputs: C<$data> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mean);
    my $result = mean($data);

=head2 mean_f32

Arithmetic mean.

This is the single-precision form of L</mean>. It rounds inputs and outputs to single precision.

Call form:

    mean_f32($data)

Inputs: C<$data> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mean_f32);
    my $result = mean_f32($data);

=head2 variance

Variance.

The L</variance_f32> form is the single-precision variant.

Call form:

    variance($data, $bias)

Inputs: C<$data> is an array reference of finite numbers. C<$bias> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(variance);
    my $result = variance($data, $bias);

=head2 variance_f32

Variance.

This is the single-precision form of L</variance>. It rounds inputs and outputs to single precision.

Call form:

    variance_f32($data, $bias)

Inputs: C<$data> is an array reference of finite numbers. C<$bias> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(variance_f32);
    my $result = variance_f32($data, $bias);

=head2 skewness

Skewness.

The L</skewness_f32> form is the single-precision variant.

Call form:

    skewness($data, $bias)

Inputs: C<$data> is an array reference of finite numbers. C<$bias> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(skewness);
    my $result = skewness($data, $bias);

=head2 skewness_f32

Skewness.

This is the single-precision form of L</skewness>. It rounds inputs and outputs to single precision.

Call form:

    skewness_f32($data, $bias)

Inputs: C<$data> is an array reference of finite numbers. C<$bias> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(skewness_f32);
    my $result = skewness_f32($data, $bias);

=head2 kurtosis

Excess kurtosis.

The L</kurtosis_f32> form is the single-precision variant.

Call form:

    kurtosis($data, $bias)

Inputs: C<$data> is an array reference of finite numbers. C<$bias> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(kurtosis);
    my $result = kurtosis($data, $bias);

=head2 kurtosis_f32

Excess kurtosis.

This is the single-precision form of L</kurtosis>. It rounds inputs and outputs to single precision.

Call form:

    kurtosis_f32($data, $bias)

Inputs: C<$data> is an array reference of finite numbers. C<$bias> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(kurtosis_f32);
    my $result = kurtosis_f32($data, $bias);

=head2 weighted_mean

Weighted mean.

The L</weighted_mean_f32> form is the single-precision variant.

Call form:

    weighted_mean($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_mean);
    my $result = weighted_mean($data, $weights);

=head2 weighted_mean_f32

Weighted mean.

This is the single-precision form of L</weighted_mean>. It rounds inputs and outputs to single precision.

Call form:

    weighted_mean_f32($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_mean_f32);
    my $result = weighted_mean_f32($data, $weights);

=head2 weighted_variance

Biased weighted variance.

The L</weighted_variance_f32> form is the single-precision variant.

Call form:

    weighted_variance($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_variance);
    my $result = weighted_variance($data, $weights);

=head2 weighted_variance_f32

Biased weighted variance.

This is the single-precision form of L</weighted_variance>. It rounds inputs and outputs to single precision.

Call form:

    weighted_variance_f32($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_variance_f32);
    my $result = weighted_variance_f32($data, $weights);

=head2 weighted_variance_frequency

Frequency-weight corrected variance.

The L</weighted_variance_frequency_f32> form is the single-precision variant.

Call form:

    weighted_variance_frequency($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_variance_frequency);
    my $result = weighted_variance_frequency($data, $weights);

=head2 weighted_variance_frequency_f32

Frequency-weight corrected variance.

This is the single-precision form of L</weighted_variance_frequency>. It rounds inputs and outputs to single precision.

Call form:

    weighted_variance_frequency_f32($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_variance_frequency_f32);
    my $result = weighted_variance_frequency_f32($data, $weights);

=head2 weighted_variance_reliability

Reliability-weight corrected variance.

The L</weighted_variance_reliability_f32> form is the single-precision variant.

Call form:

    weighted_variance_reliability($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_variance_reliability);
    my $result = weighted_variance_reliability($data, $weights);

=head2 weighted_variance_reliability_f32

Reliability-weight corrected variance.

This is the single-precision form of L</weighted_variance_reliability>. It rounds inputs and outputs to single precision.

Call form:

    weighted_variance_reliability_f32($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_variance_reliability_f32);
    my $result = weighted_variance_reliability_f32($data, $weights);

=head2 sort_values

Sorted copy of the values, ascending; the input is unchanged.

The L</sort_values_f32> form is the single-precision variant.

Call form:

    sort_values($data)

Inputs: C<$data> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns the sorted copy of the values.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(sort_values);
    my $result = sort_values($data);

=head2 sort_values_f32

Sorted copy of the values, ascending; the input is unchanged.

This is the single-precision form of L</sort_values>. It rounds inputs and outputs to single precision.

Call form:

    sort_values_f32($data)

Inputs: C<$data> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns the sorted copy of the values.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(sort_values_f32);
    my $result = sort_values_f32($data);

=head2 median

Median.

The L</median_f32> form is the single-precision variant.

Call form:

    median($data)

Inputs: C<$data> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(median);
    my $result = median($data);

=head2 median_f32

Median.

This is the single-precision form of L</median>. It rounds inputs and outputs to single precision.

Call form:

    median_f32($data)

Inputs: C<$data> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(median_f32);
    my $result = median_f32($data);

=head2 rank

Ranks; order and out are filled in place, each with length(data); returns out.

The L</rank_f32> form is the single-precision variant.

Call form:

    rank($data, $method, $order, $out)

Inputs: C<$data> is an array reference of finite numbers. C<$method> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$order> is an array reference that the call fills in place. C<$out> is an array reference that the call fills in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns the C<out> array reference.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(rank);
    my $result = rank($data, $method, $order, $out);

=head2 rank_f32

Ranks; order and out are filled in place, each with length(data); returns out.

This is the single-precision form of L</rank>. It rounds inputs and outputs to single precision.

Call form:

    rank_f32($data, $method, $order, $out)

Inputs: C<$data> is an array reference of finite numbers. C<$method> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$order> is an array reference that the call fills in place. C<$out> is an array reference that the call fills in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns the C<out> array reference.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(rank_f32);
    my $result = rank_f32($data, $method, $order, $out);

=head2 trimmed_mean

Trimmed mean.

The L</trimmed_mean_f32> form is the single-precision variant.

Call form:

    trimmed_mean($data, $proportion)

Inputs: C<$data> is an array reference of finite numbers. C<$proportion> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(trimmed_mean);
    my $result = trimmed_mean($data, $proportion);

=head2 trimmed_mean_f32

Trimmed mean.

This is the single-precision form of L</trimmed_mean>. It rounds inputs and outputs to single precision.

Call form:

    trimmed_mean_f32($data, $proportion)

Inputs: C<$data> is an array reference of finite numbers. C<$proportion> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(trimmed_mean_f32);
    my $result = trimmed_mean_f32($data, $proportion);

=head2 winsorized_mean

Winsorized mean.

The L</winsorized_mean_f32> form is the single-precision variant.

Call form:

    winsorized_mean($data, $proportion)

Inputs: C<$data> is an array reference of finite numbers. C<$proportion> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(winsorized_mean);
    my $result = winsorized_mean($data, $proportion);

=head2 winsorized_mean_f32

Winsorized mean.

This is the single-precision form of L</winsorized_mean>. It rounds inputs and outputs to single precision.

Call form:

    winsorized_mean_f32($data, $proportion)

Inputs: C<$data> is an array reference of finite numbers. C<$proportion> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(winsorized_mean_f32);
    my $result = winsorized_mean_f32($data, $proportion);

=head2 hodges_lehmann

Hodges-Lehmann location; scratch: n*(n+1)/2.

The L</hodges_lehmann_f32> form is the single-precision variant.

Call form:

    hodges_lehmann($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(hodges_lehmann);
    my $result = hodges_lehmann($data, $scratch);

=head2 hodges_lehmann_f32

Hodges-Lehmann location; scratch: n*(n+1)/2.

This is the single-precision form of L</hodges_lehmann>. It rounds inputs and outputs to single precision.

Call form:

    hodges_lehmann_f32($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(hodges_lehmann_f32);
    my $result = hodges_lehmann_f32($data, $scratch);

=head2 hodges_lehmann_shift

Hodges-Lehmann shift; scratch: m*n.

The L</hodges_lehmann_shift_f32> form is the single-precision variant.

Call form:

    hodges_lehmann_shift($x, $y, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(hodges_lehmann_shift);
    my $result = hodges_lehmann_shift($x, $y, $scratch);

=head2 hodges_lehmann_shift_f32

Hodges-Lehmann shift; scratch: m*n.

This is the single-precision form of L</hodges_lehmann_shift>. It rounds inputs and outputs to single precision.

Call form:

    hodges_lehmann_shift_f32($x, $y, $scratch)

Inputs: C<$x> is an array reference of finite numbers. C<$y> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(hodges_lehmann_shift_f32);
    my $result = hodges_lehmann_shift_f32($x, $y, $scratch);

=head2 quantile

Quantile of type kind.

The L</quantile_f32> form is the single-precision variant.

Call form:

    quantile($data, $p, $kind)

Inputs: C<$data> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$kind> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(quantile);
    my $result = quantile($data, $p, $kind);

=head2 quantile_f32

Quantile of type kind.

This is the single-precision form of L</quantile>. It rounds inputs and outputs to single precision.

Call form:

    quantile_f32($data, $p, $kind)

Inputs: C<$data> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$kind> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(quantile_f32);
    my $result = quantile_f32($data, $p, $kind);

=head2 quantile_sorted

Quantile of sorted data.

The L</quantile_sorted_f32> form is the single-precision variant.

Call form:

    quantile_sorted($sorted, $p, $kind)

Inputs: C<$sorted> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$kind> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(quantile_sorted);
    my $result = quantile_sorted($sorted, $p, $kind);

=head2 quantile_sorted_f32

Quantile of sorted data.

This is the single-precision form of L</quantile_sorted>. It rounds inputs and outputs to single precision.

Call form:

    quantile_sorted_f32($sorted, $p, $kind)

Inputs: C<$sorted> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$kind> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(quantile_sorted_f32);
    my $result = quantile_sorted_f32($sorted, $p, $kind);

=head2 iqr

Interquartile range.

The L</iqr_f32> form is the single-precision variant.

Call form:

    iqr($data, $kind)

Inputs: C<$data> is an array reference of finite numbers. C<$kind> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(iqr);
    my $result = iqr($data, $kind);

=head2 iqr_f32

Interquartile range.

This is the single-precision form of L</iqr>. It rounds inputs and outputs to single precision.

Call form:

    iqr_f32($data, $kind)

Inputs: C<$data> is an array reference of finite numbers. C<$kind> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(iqr_f32);
    my $result = iqr_f32($data, $kind);

=head2 weighted_quantile

Weighted quantile.

The L</weighted_quantile_f32> form is the single-precision variant.

Call form:

    weighted_quantile($data, $weights, $p)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_quantile);
    my $result = weighted_quantile($data, $weights, $p);

=head2 weighted_quantile_f32

Weighted quantile.

This is the single-precision form of L</weighted_quantile>. It rounds inputs and outputs to single precision.

Call form:

    weighted_quantile_f32($data, $weights, $p)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_quantile_f32);
    my $result = weighted_quantile_f32($data, $weights, $p);

=head2 weighted_quantile_sorted

Weighted quantile of sorted data.

The L</weighted_quantile_sorted_f32> form is the single-precision variant.

Call form:

    weighted_quantile_sorted($sorted, $weights, $p)

Inputs: C<$sorted> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_quantile_sorted);
    my $result = weighted_quantile_sorted($sorted, $weights, $p);

=head2 weighted_quantile_sorted_f32

Weighted quantile of sorted data.

This is the single-precision form of L</weighted_quantile_sorted>. It rounds inputs and outputs to single precision.

Call form:

    weighted_quantile_sorted_f32($sorted, $weights, $p)

Inputs: C<$sorted> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. C<$p> is a plain option or number; see L</DESCRIPTION> for the option codes. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_quantile_sorted_f32);
    my $result = weighted_quantile_sorted_f32($sorted, $weights, $p);

=head2 weighted_median

Weighted median.

The L</weighted_median_f32> form is the single-precision variant.

Call form:

    weighted_median($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_median);
    my $result = weighted_median($data, $weights);

=head2 weighted_median_f32

Weighted median.

This is the single-precision form of L</weighted_median>. It rounds inputs and outputs to single precision.

Call form:

    weighted_median_f32($data, $weights)

Inputs: C<$data> is an array reference of finite numbers. C<$weights> is an array reference of finite numbers. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(weighted_median_f32);
    my $result = weighted_median_f32($data, $weights);

=head2 mad

Median absolute deviation; scratch: n.

The L</mad_f32> form is the single-precision variant.

Call form:

    mad($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mad);
    my $result = mad($data, $scratch);

=head2 mad_f32

Median absolute deviation; scratch: n.

This is the single-precision form of L</mad>. It rounds inputs and outputs to single precision.

Call form:

    mad_f32($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mad_f32);
    my $result = mad_f32($data, $scratch);

=head2 mad_normal

Normal-consistent MAD; scratch: n.

The L</mad_normal_f32> form is the single-precision variant.

Call form:

    mad_normal($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mad_normal);
    my $result = mad_normal($data, $scratch);

=head2 mad_normal_f32

Normal-consistent MAD; scratch: n.

This is the single-precision form of L</mad_normal>. It rounds inputs and outputs to single precision.

Call form:

    mad_normal_f32($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mad_normal_f32);
    my $result = mad_normal_f32($data, $scratch);

=head2 sn

Sn scale; scratch: n.

The L</sn_f32> form is the single-precision variant.

Call form:

    sn($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(sn);
    my $result = sn($data, $scratch);

=head2 sn_f32

Sn scale; scratch: n.

This is the single-precision form of L</sn>. It rounds inputs and outputs to single precision.

Call form:

    sn_f32($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(sn_f32);
    my $result = sn_f32($data, $scratch);

=head2 qn

Qn scale; scratch: n*(n-1)/2.

The L</qn_f32> form is the single-precision variant.

Call form:

    qn($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(qn);
    my $result = qn($data, $scratch);

=head2 qn_f32

Qn scale; scratch: n*(n-1)/2.

This is the single-precision form of L</qn>. It rounds inputs and outputs to single precision.

Call form:

    qn_f32($data, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(qn_f32);
    my $result = qn_f32($data, $scratch);

=head2 wilcoxon

Signed-rank statistic and p-value; scratch: n for asymptotic, more for exact.

The L</wilcoxon_f32> form is the single-precision variant.

Call form:

    wilcoxon($data, $zero, $alternative, $method, $continuity, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$zero> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$method> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$continuity> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(wilcoxon);
    my $result = wilcoxon($data, $zero, $alternative, $method, $continuity, $scratch);

=head2 wilcoxon_f32

Signed-rank statistic and p-value; scratch: n for asymptotic, more for exact.

This is the single-precision form of L</wilcoxon>. It rounds inputs and outputs to single precision.

Call form:

    wilcoxon_f32($data, $zero, $alternative, $method, $continuity, $scratch)

Inputs: C<$data> is an array reference of finite numbers. C<$zero> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$alternative> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$method> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$continuity> is a plain option or number; see L</DESCRIPTION> for the option codes. C<$scratch> is an array reference that the call updates in place. Inputs must be finite. See L</NUMBER TYPES AND ACCURACY>.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(wilcoxon_f32);
    my $result = wilcoxon_f32($data, $zero, $alternative, $method, $continuity, $scratch);

=head2 autocovariance_biased

Measure how a series moves together with its own past. Use this to see lagged dependence in the unit of the data squared.

Call form:

    autocovariance_biased($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocovariance_biased_f32

Measure how a series moves together with its own past. Use this to see lagged dependence in the unit of the data squared. This is the single-precision form of L</autocovariance_biased>.

Call form:

    autocovariance_biased_f32($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocovariance_unbiased

Measure how a series moves together with its own past, with the divisor n minus the lag.

Call form:

    autocovariance_unbiased($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocovariance_unbiased_f32

Measure how a series moves together with its own past, with the divisor n minus the lag. This is the single-precision form of L</autocovariance_unbiased>.

Call form:

    autocovariance_unbiased_f32($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocorrelation_biased

Scale the biased autocovariance so lag 0 is 1. Use this to compare series of different units.

Call form:

    autocorrelation_biased($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocorrelation_biased_f32

Scale the biased autocovariance so lag 0 is 1. Use this to compare series of different units. This is the single-precision form of L</autocorrelation_biased>.

Call form:

    autocorrelation_biased_f32($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocorrelation_unbiased

Scale the unbiased autocovariance so lag 0 is 1. Use this to compare series of different units.

Call form:

    autocorrelation_unbiased($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 autocorrelation_unbiased_f32

Scale the unbiased autocovariance so lag 0 is 1. Use this to compare series of different units. This is the single-precision form of L</autocorrelation_unbiased>.

Call form:

    autocorrelation_unbiased_f32($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ljung_box

Test whether a series has serial correlation up to a lag. A large value points to dependence.

Call form:

    ljung_box($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ljung_box_f32

Test whether a series has serial correlation up to a lag. A large value points to dependence. This is the single-precision form of L</ljung_box>.

Call form:

    ljung_box_f32($data, $max_lag)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bin_width_sturges

Choose a histogram bin width from the count of values.

Call form:

    bin_width_sturges($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bin_width_sturges_f32

Choose a histogram bin width from the count of values. This is the single-precision form of L</bin_width_sturges>.

Call form:

    bin_width_sturges_f32($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bin_width_scott

Choose a histogram bin width from the spread of the data.

Call form:

    bin_width_scott($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bin_width_scott_f32

Choose a histogram bin width from the spread of the data. This is the single-precision form of L</bin_width_scott>.

Call form:

    bin_width_scott_f32($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bin_width_freedman_diaconis

Choose a histogram bin width that resists outliers. The C function sorts a copy, so your list stays unchanged.

Call form:

    bin_width_freedman_diaconis($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bin_width_freedman_diaconis_f32

Choose a histogram bin width that resists outliers. The C function sorts a copy, so your list stays unchanged. This is the single-precision form of L</bin_width_freedman_diaconis>.

Call form:

    bin_width_freedman_diaconis_f32($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bandwidth_scott

Choose a kernel bandwidth for a density estimate from the spread of the data.

Call form:

    bandwidth_scott($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bandwidth_scott_f32

Choose a kernel bandwidth for a density estimate from the spread of the data. This is the single-precision form of L</bandwidth_scott>.

Call form:

    bandwidth_scott_f32($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bandwidth_silverman

Choose a kernel bandwidth for a density estimate that resists outliers.

Call form:

    bandwidth_silverman($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 bandwidth_silverman_f32

Choose a kernel bandwidth for a density estimate that resists outliers. This is the single-precision form of L</bandwidth_silverman>.

Call form:

    bandwidth_silverman_f32($data)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kde_gaussian

Estimate the density of the data at one point with a Gaussian kernel.

Call form:

    kde_gaussian($data, $bandwidth, $at)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kde_gaussian_f32

Estimate the density of the data at one point with a Gaussian kernel. This is the single-precision form of L</kde_gaussian>.

Call form:

    kde_gaussian_f32($data, $bandwidth, $at)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kde_gaussian_cdf

Estimate the cumulative distribution of the data at one point with a Gaussian kernel.

Call form:

    kde_gaussian_cdf($data, $bandwidth, $at)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kde_gaussian_cdf_f32

Estimate the cumulative distribution of the data at one point with a Gaussian kernel. This is the single-precision form of L</kde_gaussian_cdf>.

Call form:

    kde_gaussian_cdf_f32($data, $bandwidth, $at)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_counts

Count how many values fall in each bin. Use this for a plain histogram with your own bin edges.

Call form:

    histogram_counts($data, $edges)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_counts_f32

Count how many values fall in each bin. Use this for a plain histogram with your own bin edges. This is the single-precision form of L</histogram_counts>.

Call form:

    histogram_counts_f32($data, $edges)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_density

Scale bin counts so the histogram has area 1. Use this to compare data sets of different sizes.

Call form:

    histogram_density($data, $edges)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_density_f32

Scale bin counts so the histogram has area 1. Use this to compare data sets of different sizes. This is the single-precision form of L</histogram_density>.

Call form:

    histogram_density_f32($data, $edges)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_equal_counts

Count values in equal-width bins from lo to hi.

Call form:

    histogram_equal_counts($data, $lo, $hi, $bins)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_equal_counts_f32

Count values in equal-width bins from lo to hi. This is the single-precision form of L</histogram_equal_counts>.

Call form:

    histogram_equal_counts_f32($data, $lo, $hi, $bins)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_equal_density

Scale counts in equal-width bins so the histogram has area 1.

Call form:

    histogram_equal_density($data, $lo, $hi, $bins)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_equal_density_f32

Scale counts in equal-width bins so the histogram has area 1. This is the single-precision form of L</histogram_equal_density>.

Call form:

    histogram_equal_density_f32($data, $lo, $hi, $bins)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_weighted

Add up the weights of the values in each bin.

Call form:

    histogram_weighted($data, $weights, $edges)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_weighted_f32

Add up the weights of the values in each bin. This is the single-precision form of L</histogram_weighted>.

Call form:

    histogram_weighted_f32($data, $weights, $edges)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_weighted_density

Scale weighted bin sums so the histogram has area 1.

Call form:

    histogram_weighted_density($data, $weights, $edges)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 histogram_weighted_density_f32

Scale weighted bin sums so the histogram has area 1. This is the single-precision form of L</histogram_weighted_density>.

Call form:

    histogram_weighted_density_f32($data, $weights, $edges)

Returns an array reference or a number; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_fit

Fit a straight line to y against x. Use this for a plain trend with error estimates and a slope test.

Call form:

    linear_fit($x, $y)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_fit_f32

Fit a straight line to y against x. Use this for a plain trend with error estimates and a slope test. This is the single-precision form of L</linear_fit>.

Call form:

    linear_fit_f32($x, $y)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_fit_origin

Fit a straight line through the origin. Use this only when y must be 0 at x = 0.

Call form:

    linear_fit_origin($x, $y)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_fit_origin_f32

Fit a straight line through the origin. Use this only when y must be 0 at x = 0. This is the single-precision form of L</linear_fit_origin>.

Call form:

    linear_fit_origin_f32($x, $y)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_fit_weighted

Fit a straight line where some points count more than others. Weights are not negative.

Call form:

    linear_fit_weighted($x, $y, $weights)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_fit_weighted_f32

Fit a straight line where some points count more than others. Weights are not negative. This is the single-precision form of L</linear_fit_weighted>.

Call form:

    linear_fit_weighted_f32($x, $y, $weights)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_band

Give the fitted value at one x with confidence and prediction limits.

Call form:

    linear_band($x, $y, $at, $level)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 linear_band_f32

Give the fitted value at one x with confidence and prediction limits. This is the single-precision form of L</linear_band>.

Call form:

    linear_band_f32($x, $y, $at, $level)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 poly_fit

Fit a polynomial in powers of x minus a center. Use a center near the middle of x for better numeric stability.

Call form:

    poly_fit($x, $y, $degree, $center)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 poly_fit_f32

Fit a polynomial in powers of x minus a center. Use a center near the middle of x for better numeric stability. This is the single-precision form of L</poly_fit>.

Call form:

    poly_fit_f32($x, $y, $degree, $center)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 multi_fit

Fit y on several columns of a design matrix. Include a column of ones for an intercept.

Call form:

    multi_fit($design, $y)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 multi_fit_f32

Fit y on several columns of a design matrix. Include a column of ones for an intercept. This is the single-precision form of L</multi_fit>.

Call form:

    multi_fit_f32($design, $y)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 theil_sen

Fit a line that resists outliers by taking the median of pairwise slopes, with a slope range.

Call form:

    theil_sen($x, $y, $level)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 theil_sen_f32

Fit a line that resists outliers by taking the median of pairwise slopes, with a slope range. This is the single-precision form of L</theil_sen>.

Call form:

    theil_sen_f32($x, $y, $level)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 chi_square_gof

Chi-square goodness of fit of counts to expected counts.

The L</chi_square_gof_f32> form is the single-precision variant.

Call form:

    chi_square_gof($observed, $expected, $estimated_parameters)

Inputs: C<$observed> is an array reference of counts, C<$expected> an array reference of expected counts of the same length, and C<$estimated_parameters> (default 0) the number of parameters estimated from the data. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>, all unitless.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(chi_square_gof);
    my $r = chi_square_gof([ 10, 20, 30 ], [ 20, 20, 20 ], 0);

=head2 chi_square_gof_f32

Chi-square goodness of fit of counts to expected counts.

This is the single-precision form of L</chi_square_gof>. It rounds inputs and outputs to single precision.

Call form:

    chi_square_gof_f32($observed, $expected, $estimated_parameters)

Inputs: C<$observed> is an array reference of counts, C<$expected> an array reference of expected counts of the same length, and C<$estimated_parameters> (default 0) the number of parameters estimated from the data. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>, all unitless.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(chi_square_gof_f32);
    my $r = chi_square_gof_f32([ 10, 20, 30 ], [ 20, 20, 20 ], 0);

=head2 chi_square_gof_uniform

Chi-square goodness of fit of counts to equal expected counts.

The L</chi_square_gof_uniform_f32> form is the single-precision variant.

Call form:

    chi_square_gof_uniform($observed)

Inputs: C<$observed> is an array reference of counts. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(chi_square_gof_uniform);
    my $r = chi_square_gof_uniform([ 10, 20, 30 ]);

=head2 chi_square_gof_uniform_f32

Chi-square goodness of fit of counts to equal expected counts.

This is the single-precision form of L</chi_square_gof_uniform>. It rounds inputs and outputs to single precision.

Call form:

    chi_square_gof_uniform_f32($observed)

Inputs: C<$observed> is an array reference of counts. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(chi_square_gof_uniform_f32);
    my $r = chi_square_gof_uniform_f32([ 10, 20, 30 ]);

=head2 chi_square_independence

Chi-square test of independence of a table, with an optional Yates correction.

The L</chi_square_independence_f32> form is the single-precision variant.

Call form:

    chi_square_independence($table, $yates)

Inputs: C<$table> is an array reference of rows, each an array reference of counts; every row has the same length. C<$yates> is true to apply the correction. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(chi_square_independence);
    my $r = chi_square_independence([ [ 3, 8 ], [ 20, 1 ] ], 1);

=head2 chi_square_independence_f32

Chi-square test of independence of a table, with an optional Yates correction.

This is the single-precision form of L</chi_square_independence>. It rounds inputs and outputs to single precision.

Call form:

    chi_square_independence_f32($table, $yates)

Inputs: C<$table> is an array reference of rows, each an array reference of counts; every row has the same length. C<$yates> is true to apply the correction. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(chi_square_independence_f32);
    my $r = chi_square_independence_f32([ [ 3, 8 ], [ 20, 1 ] ], 1);

=head2 g_test_gof

G test of goodness of fit of counts to expected counts.

The L</g_test_gof_f32> form is the single-precision variant.

Call form:

    g_test_gof($observed, $expected, $estimated_parameters)

Inputs: The inputs are those of L</chi_square_gof>. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(g_test_gof);
    my $r = g_test_gof([ 10, 20, 30 ], [ 20, 20, 20 ], 0);

=head2 g_test_gof_f32

G test of goodness of fit of counts to expected counts.

This is the single-precision form of L</g_test_gof>. It rounds inputs and outputs to single precision.

Call form:

    g_test_gof_f32($observed, $expected, $estimated_parameters)

Inputs: The inputs are those of L</chi_square_gof>. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(g_test_gof_f32);
    my $r = g_test_gof_f32([ 10, 20, 30 ], [ 20, 20, 20 ], 0);

=head2 g_test_independence

G test of independence of a table.

The L</g_test_independence_f32> form is the single-precision variant.

Call form:

    g_test_independence($table)

Inputs: C<$table> is an array reference of rows of counts. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(g_test_independence);
    my $r = g_test_independence([ [ 3, 8 ], [ 20, 1 ] ]);

=head2 g_test_independence_f32

G test of independence of a table.

This is the single-precision form of L</g_test_independence>. It rounds inputs and outputs to single precision.

Call form:

    g_test_independence_f32($table)

Inputs: C<$table> is an array reference of rows of counts. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic>, C<df>, C<p_value> and C<min_expected>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(g_test_independence_f32);
    my $r = g_test_independence_f32([ [ 3, 8 ], [ 20, 1 ] ]);

=head2 expected_counts

Expected counts of a table.

The L</expected_counts_f32> form is the single-precision variant.

Call form:

    expected_counts($table)

Inputs: C<$table> is an array reference of rows of counts. Counts are non-negative integers.

Returns an array reference of rows with the expected counts.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(expected_counts);
    my $e = expected_counts([ [ 10, 20 ], [ 30, 40 ] ]);

=head2 expected_counts_f32

Expected counts of a table.

This is the single-precision form of L</expected_counts>. It rounds inputs and outputs to single precision.

Call form:

    expected_counts_f32($table)

Inputs: C<$table> is an array reference of rows of counts. Counts are non-negative integers.

Returns an array reference of rows with the expected counts.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(expected_counts_f32);
    my $e = expected_counts_f32([ [ 10, 20 ], [ 30, 40 ] ]);

=head2 cramers_v

Cramer's V of a table, unitless.

The L</cramers_v_f32> form is the single-precision variant.

Call form:

    cramers_v($table)

Inputs: C<$table> is an array reference of rows of counts. Counts are non-negative integers.

Returns the coefficient as a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(cramers_v);
    my $v = cramers_v([ [ 3, 8 ], [ 20, 1 ] ]);

=head2 cramers_v_f32

Cramer's V of a table, unitless.

This is the single-precision form of L</cramers_v>. It rounds inputs and outputs to single precision.

Call form:

    cramers_v_f32($table)

Inputs: C<$table> is an array reference of rows of counts. Counts are non-negative integers.

Returns the coefficient as a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(cramers_v_f32);
    my $v = cramers_v_f32([ [ 3, 8 ], [ 20, 1 ] ]);

=head2 phi_coefficient

Phi coefficient of a 2 by 2 table given as four counts, unitless.

The L</phi_coefficient_f32> form is the single-precision variant.

Call form:

    phi_coefficient($a, $b, $c, $d)

Inputs: The four counts in row order. Counts are non-negative integers.

Returns the coefficient as a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(phi_coefficient);
    my $phi = phi_coefficient(3, 8, 20, 1);

=head2 phi_coefficient_f32

Phi coefficient of a 2 by 2 table given as four counts, unitless.

This is the single-precision form of L</phi_coefficient>. It rounds inputs and outputs to single precision.

Call form:

    phi_coefficient_f32($a, $b, $c, $d)

Inputs: The four counts in row order. Counts are non-negative integers.

Returns the coefficient as a number.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(phi_coefficient_f32);
    my $phi = phi_coefficient_f32(3, 8, 20, 1);

=head2 mcnemar

McNemar test of the discordant counts of paired data.

The L</mcnemar_f32> form is the single-precision variant.

Call form:

    mcnemar($b, $c, $exact)

Inputs: C<$b> and C<$c> are the discordant counts; C<$exact> is true for the exact binomial form. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mcnemar);
    my $r = mcnemar(3, 9, 1);

=head2 mcnemar_f32

McNemar test of the discordant counts of paired data.

This is the single-precision form of L</mcnemar>. It rounds inputs and outputs to single precision.

Call form:

    mcnemar_f32($b, $c, $exact)

Inputs: C<$b> and C<$c> are the discordant counts; C<$exact> is true for the exact binomial form. Counts are non-negative integers.

Returns a hash reference with the keys C<statistic> and C<p_value>.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(mcnemar_f32);
    my $r = mcnemar_f32(3, 9, 1);

=head2 p_adjust

Adjusted p-values for many tests.

The L</p_adjust_f32> form is the single-precision variant.

Call form:

    p_adjust($p, $method)

Inputs: C<$p> is an array reference of p-values in the range 0 to 1. C<$method> is a name: C<bonferroni>, C<sidak>, C<holm> (the default), C<holm-sidak>, C<hochberg>, C<bh> or C<by>. Capitals are accepted, so C<BH> and C<BY> work. Counts are non-negative integers.

Returns an array reference of adjusted p-values in the input order.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(p_adjust);
    my $adjusted = p_adjust([ 0.01, 0.04, 0.03, 0.005 ], 'holm');

=head2 p_adjust_f32

Adjusted p-values for many tests.

This is the single-precision form of L</p_adjust>. It rounds inputs and outputs to single precision.

Call form:

    p_adjust_f32($p, $method)

Inputs: C<$p> is an array reference of p-values in the range 0 to 1. C<$method> is a name: C<bonferroni>, C<sidak>, C<holm> (the default), C<holm-sidak>, C<hochberg>, C<bh> or C<by>. Capitals are accepted, so C<BH> and C<BY> work. Counts are non-negative integers.

Returns an array reference of adjusted p-values in the input order.

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(p_adjust_f32);
    my $adjusted = p_adjust_f32([ 0.01, 0.04, 0.03, 0.005 ], 'holm');

=head2 reject

Which tests are rejected at level alpha after the adjustment.

The L</reject_f32> form is the single-precision variant.

Call form:

    reject($p, $alpha, $method)

Inputs: C<$p> and C<$method> are those of L</p_adjust>; C<$alpha> is the level, above 0 and below 1. Counts are non-negative integers.

Returns a hash reference with C<count> (the number of rejected tests) and C<flags> (an array reference of 1 or 0 in the input order).

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(reject);
    my $r = reject([ 0.01, 0.04, 0.03, 0.005 ], 0.05, 'bh');

=head2 reject_f32

Which tests are rejected at level alpha after the adjustment.

This is the single-precision form of L</reject>. It rounds inputs and outputs to single precision.

Call form:

    reject_f32($p, $alpha, $method)

Inputs: C<$p> and C<$method> are those of L</p_adjust>; C<$alpha> is the level, above 0 and below 1. Counts are non-negative integers.

Returns a hash reference with C<count> (the number of rejected tests) and C<flags> (an array reference of 1 or 0 in the input order).

Errors: a broken input rule throws L<Math::RiceMath::Stats::Error::InvalidInput>; an unknown method name croaks. See L</ERRORS>.

Example:

    use Math::RiceMath::Stats qw(reject_f32);
    my $r = reject_f32([ 0.01, 0.04, 0.03, 0.005 ], 0.05, 'bh');

=head2 kolmogorov_sf

Tail probability of the Kolmogorov limit law.

Call form:

    kolmogorov_sf($x)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kolmogorov_sf_f32

Tail probability of the Kolmogorov limit law. This is the single-precision form of L</kolmogorov_sf>.

Call form:

    kolmogorov_sf_f32($x)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kuiper_sf

Tail probability of the Kuiper limit law.

Call form:

    kuiper_sf($x)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kuiper_sf_f32

Tail probability of the Kuiper limit law. This is the single-precision form of L</kuiper_sf>.

Call form:

    kuiper_sf_f32($x)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kolmogorov_exact_sf

Exact tail probability of the Kolmogorov statistic `d` for `n` values.

Call form:

    kolmogorov_exact_sf($n, $d)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kolmogorov_exact_sf_f32

Exact tail probability of the Kolmogorov statistic `d` for `n` values. This is the single-precision form of L</kolmogorov_exact_sf>.

Call form:

    kolmogorov_exact_sf_f32($n, $d)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_sf

Tail probability of the Anderson-Darling limit law.

Call form:

    anderson_darling_sf($x, $copies)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_sf_f32

Tail probability of the Anderson-Darling limit law. This is the single-precision form of L</anderson_darling_sf>.

Call form:

    anderson_darling_sf_f32($x, $copies)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_sf_at

The same, with the contour position `c`.

Call form:

    anderson_darling_sf_at($x, $copies, $c)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_sf_at_f32

The same, with the contour position `c`. This is the single-precision form of L</anderson_darling_sf_at>.

Call form:

    anderson_darling_sf_at_f32($x, $copies, $c)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ks_one_sample

Kolmogorov-Smirnov test of CDF values; result `statistic`, `p_value`.

Call form:

    ks_one_sample($cdf, $method)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ks_one_sample_f32

Kolmogorov-Smirnov test of CDF values; result `statistic`, `p_value`. This is the single-precision form of L</ks_one_sample>.

Call form:

    ks_one_sample_f32($cdf, $method)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kuiper_one_sample

Kuiper test of CDF values; result `statistic`, `p_value`.

Call form:

    kuiper_one_sample($cdf)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kuiper_one_sample_f32

Kuiper test of CDF values; result `statistic`, `p_value`. This is the single-precision form of L</kuiper_one_sample>.

Call form:

    kuiper_one_sample_f32($cdf)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_one_sample

Anderson-Darling test of CDF values; result `statistic`, `p_value`.

Call form:

    anderson_darling_one_sample($cdf)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_one_sample_f32

Anderson-Darling test of CDF values; result `statistic`, `p_value`. This is the single-precision form of L</anderson_darling_one_sample>.

Call form:

    anderson_darling_one_sample_f32($cdf)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ks_two_sample

Kolmogorov-Smirnov test of two samples; result `statistic`, `p_value`.

Call form:

    ks_two_sample($x, $y, $method)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ks_two_sample_f32

Kolmogorov-Smirnov test of two samples; result `statistic`, `p_value`. This is the single-precision form of L</ks_two_sample>.

Call form:

    ks_two_sample_f32($x, $y, $method)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kuiper_two_sample

Kuiper test of two samples; result `statistic`, `p_value`.

Call form:

    kuiper_two_sample($x, $y)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kuiper_two_sample_f32

Kuiper test of two samples; result `statistic`, `p_value`. This is the single-precision form of L</kuiper_two_sample>.

Call form:

    kuiper_two_sample_f32($x, $y)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_k_sample

Anderson-Darling test of pooled data cut into samples by `sizes`; result `statistic`, `mean`, `variance`, `p_value`.

Call form:

    anderson_darling_k_sample($data, $sizes)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 anderson_darling_k_sample_f32

Anderson-Darling test of pooled data cut into samples by `sizes`; result `statistic`, `mean`, `variance`, `p_value`. This is the single-precision form of L</anderson_darling_k_sample>.

Call form:

    anderson_darling_k_sample_f32($data, $sizes)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier

Product-limit estimate for data with upper limits; result `values`, `cdf`, `variance`, `below_first`, `below_first_variance`.

Call form:

    kaplan_meier($values, $detected, $censoring)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_f32

Product-limit estimate for data with upper limits; result `values`, `cdf`, `variance`, `below_first`, `below_first_variance`. This is the single-precision form of L</kaplan_meier>.

Call form:

    kaplan_meier_f32($values, $detected, $censoring)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_at

Product-limit estimate of P(X < t).

Call form:

    kaplan_meier_at($t, $values, $cdf, $below_first)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_at_f32

Product-limit estimate of P(X < t). This is the single-precision form of L</kaplan_meier_at>.

Call form:

    kaplan_meier_at_f32($t, $values, $cdf, $below_first)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_quantile

Quantile of the product-limit estimate.

Call form:

    kaplan_meier_quantile($p, $values, $cdf, $below_first)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_quantile_f32

Quantile of the product-limit estimate. This is the single-precision form of L</kaplan_meier_quantile>.

Call form:

    kaplan_meier_quantile_f32($p, $values, $cdf, $below_first)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_mean

Mean of the estimate; result `mean`, `variance`, `restricted`.

Call form:

    kaplan_meier_mean($values, $detected, $censoring)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_mean_f32

Mean of the estimate; result `mean`, `variance`, `restricted`. This is the single-precision form of L</kaplan_meier_mean>.

Call form:

    kaplan_meier_mean_f32($values, $detected, $censoring)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_interval

Confidence interval; result `lower`, `upper`.

Call form:

    kaplan_meier_interval($cdf, $variance, $censoring, $level)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 kaplan_meier_interval_f32

Confidence interval; result `lower`, `upper`. This is the single-precision form of L</kaplan_meier_interval>.

Call form:

    kaplan_meier_interval_f32($cdf, $variance, $censoring, $level)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 logrank_test

Two-sample test with limits; result `score`, `variance`, `statistic`, `p_value`.

Call form:

    logrank_test($x, $x_detected, $y, $y_detected, $censoring, $weight, $alternative)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 logrank_test_f32

Two-sample test with limits; result `score`, `variance`, `statistic`, `p_value`. This is the single-precision form of L</logrank_test>.

Call form:

    logrank_test_f32($x, $x_detected, $y, $y_detected, $censoring, $weight, $alternative)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 generalized_kendall

Kendall test with limits; result `tau`, `score`, `variance`, `statistic`, `p_value`.

Call form:

    generalized_kendall($x, $x_detected, $x_censoring, $y, $y_detected, $y_censoring, $alternative)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 generalized_kendall_f32

Kendall test with limits; result `tau`, `score`, `variance`, `statistic`, `p_value`. This is the single-precision form of L</generalized_kendall>.

Call form:

    generalized_kendall_f32($x, $x_detected, $x_censoring, $y, $y_detected, $y_censoring, $alternative)

Returns the value or a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head1 NATIVE LIBRARY

Set C<RICEMATH_STATS_LIB> to a shared library file to select it directly.
A missing override raises C<LibraryNotFound> without a fallback search.
Otherwise, the loader checks C<Alien::RiceMath>, installed distribution share
folders, C<FFI::CheckLib>, system library paths, and the repository release folder.
The Alien and CheckLib modules are optional.
Linux uses F<.so> files. macOS uses F<.dylib> files. Windows uses F<.dll> files.

=head2 anova_one_way

    anova_one_way($values, $sizes)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 anova_one_way_from_summary

    anova_one_way_from_summary($counts, $means, $standard_deviations)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 bartlett

    bartlett($values, $sizes)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 bartlett_from_summary

    bartlett_from_summary($counts, $variances)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 brown_forsythe

    brown_forsythe($values, $sizes)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 cohen_d

    cohen_d($x, $y)

Returns a scalar effect size.

=head2 compare_paired

    compare_paired($before, $after, $confidence)

Returns a hash reference with counts, differences, test results, intervals and effect size.

=head2 compare_two_groups

    compare_two_groups($x, $y, $confidence)

Returns a hash reference with counts, means, test results, intervals and effect sizes.

=head2 describe_sample

    describe_sample($data, $confidence)

Returns a hash reference with the C summary fields; absent skewness and kurtosis are undef.

=head2 f_test_variances

    f_test_variances($x, $y)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 fit_work_len

    fit_work_len($n, $p)

Returns the number of workspace values for a fit; overflow returns the C size limit.

=head2 hedges_g

    hedges_g($x, $y)

Returns a scalar effect size.

=head2 kruskal_wallis

    kruskal_wallis($values, $sizes)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 levene

    levene($values, $sizes, $centre, $trim)

Returns a hash reference with the named C result fields. Workspace is allocated internally. Group inputs are a flat values array and an array of group sizes.

=head2 running_histogram_init

    running_histogram_init($edges)

Returns an opaque state hash that owns the C state and its edge and count buffers. Keep it unchanged until the last call. The input edges are copied.

=head2 running_histogram_merge

    running_histogram_merge($state, $other)

Adds the other histogram to state and returns state. Both histograms must have identical edges.

=head2 running_histogram_push_array

    running_histogram_push_array($state, $data)

Adds finite values and returns state. A rejected array leaves the histogram unchanged.

=head2 running_histogram_push_array_skipping

    running_histogram_push_array_skipping($state, $data)

Adds finite values and returns the number of nonfinite values skipped.

=head2 running_histogram_quantile_bins

    running_histogram_quantile_bins($state, $q)

Returns a hash reference with lower and upper, the edges of the bin that holds the quantile $q in [0, 1].

=head2 running_sketch_init

    running_sketch_init($relative_error, $min_abs, $length)

Returns an opaque state hash that owns the C state and two count buffers of $length values each. Keep it unchanged until the last call.

=head2 running_sketch_merge

    running_sketch_merge($state, $other)

Adds the other sketch to state and returns state. Error, range and length must be equal.

=head2 running_sketch_push_array

    running_sketch_push_array($state, $data)

Adds finite values and returns state. A rejected array leaves the sketch unchanged.

=head2 running_sketch_push_array_skipping

    running_sketch_push_array_skipping($state, $data)

Adds finite values and returns the number of nonfinite values skipped.

=head2 running_sketch_quantile

    running_sketch_quantile($state, $q)

Returns a hash reference with value and bound_holds (1 when the relative error bound holds, else 0) for the quantile $q in [0, 1].

=head2 t_test_one_sample

    t_test_one_sample($x, $mu0, $confidence)

Returns a hash reference with statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low and ci_high.

=head2 t_test_one_sample_from_summary

    t_test_one_sample_from_summary($mean, $sd, $n, $mu0, $confidence)

Returns the t test hash reference (see t_test_one_sample) from a mean, standard deviation and count.

=head2 t_test_paired

    t_test_paired($x, $y, $confidence)

Returns the t test hash reference (see t_test_one_sample) for x minus y.

=head2 t_test_two_sample

    t_test_two_sample($x, $y, $variances, $confidence)

Returns the t test hash reference (see t_test_one_sample). $variances is 0 for pooled and 1 for Welch.

=head2 t_test_two_sample_from_summary

    t_test_two_sample_from_summary($mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence)

Returns the t test hash reference (see t_test_one_sample) from two summaries. $variances is 0 for pooled and 1 for Welch.

=head2 theil_sen_work_len

    theil_sen_work_len($n)

Returns the number of workspace values of a Theil-Sen fit of n points.

=head1 ERRORS

Nonzero C codes throw an object of a subclass of
L<Math::RiceMath::Stats::Error>. Each object stringifies to its message.
Inspect C<kind> or the class to branch, not the reason text.

=over 4

=item C<Math::RiceMath::Stats::Error::InvalidInput>

An input breaks a rule, for example an empty or non-finite input.

=item C<Math::RiceMath::Stats::Error::NoValue>

The call has no value to return.

=item C<Math::RiceMath::Stats::Error::NullPointer>

The C call received a null pointer.

=item C<Math::RiceMath::Stats::Error::Panic>

The Rust core reports an internal panic.

=item C<Math::RiceMath::Stats::Error::UnknownError>

The C call returns a code that has no named class.

=item C<Math::RiceMath::Stats::Error::LibraryNotFound>

The loader cannot find the shared library. The message names the override
and the repository location.

=back

Accessors on every error object: C<status>, C<kind>, C<kind_name>, C<field>,
C<reason>, C<position>, C<expected>, C<found>, C<index>, C<expected_value>
and C<found_value>. Unset numeric fields return C<undef>. The C<throw>
method dies with the object.

=head2 ratio_of_means

Limits of the ratio of two sample means (Fieller set) from raw samples; result `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from`, `kind`. A limit that does not exist is undef, never a number; `kind` names which limits exist.

Call form:

    ratio_of_means($x, $y, $variances, $confidence)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ratio_of_means_f32

Limits of the ratio of two sample means (Fieller set) from raw samples; result as in L</ratio_of_means>. This is the single-precision form of L</ratio_of_means>.

Call form:

    ratio_of_means_f32($x, $y, $variances, $confidence)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ratio_of_means_from_summary

Limits of the ratio of two sample means from means, standard deviations and counts; result `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from`, `kind`. A limit that does not exist is undef, never a number; `kind` names which limits exist.

Call form:

    ratio_of_means_from_summary($mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ratio_of_means_from_summary_f32

Limits of the ratio of two sample means from means, standard deviations and counts; result as in L</ratio_of_means_from_summary>. This is the single-precision form of L</ratio_of_means_from_summary>.

Call form:

    ratio_of_means_from_summary_f32($mean1, $sd1, $n1, $mean2, $sd2, $n2, $variances, $confidence)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ratio_of_means_paired

Limits of the ratio of the means of paired samples; result `ratio`, `df`, `t_quantile`, `lower`, `upper`, `up_to`, `from`, `kind`. A limit that does not exist is undef, never a number; `kind` names which limits exist.

Call form:

    ratio_of_means_paired($x, $y, $confidence)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head2 ratio_of_means_paired_f32

Limits of the ratio of the means of paired samples; result as in L</ratio_of_means_paired>. This is the single-precision form of L</ratio_of_means_paired>.

Call form:

    ratio_of_means_paired_f32($x, $y, $confidence)

Returns a hash reference; see F<docs/perl.md> for the keys, units and an example. Errors throw L<Math::RiceMath::Stats::Error::InvalidInput> or L<Math::RiceMath::Stats::Error::NoValue>. See L</ERRORS>.

=head1 NUMBER TYPES AND ACCURACY

Inputs are Perl numbers and must be finite. Counts in a table are unsigned
integers. The C<_f32> variants round inputs and outputs to single precision.
All other variants use double precision. The Rust core does the
calculation, so results do not depend on the Perl build.

=head1 SEE ALSO

L<Math::RiceMath::Stats::Error>, L<Math::RiceMath::Stats::FFI>,
L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>

=head1 SUPPORT

Report problems at
L<https://github.com/ricemath/ricemath-descriptive-stats/issues>.
Read this documentation at L<https://metacpan.org/pod/Math::RiceMath::Stats>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright Kevin J. Rice. See L<https://justanyone.com>.

This library is free software. You may use it under the terms of
MIT OR Apache-2.0.

=cut
