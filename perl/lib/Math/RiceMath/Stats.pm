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
require Math::RiceMath::Stats::Analysis;
for my $public ( Math::RiceMath::Stats::Analysis::names() ) {
    push @EXPORT_OK, $public;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Re-export the analysis functions.
    *{$public} = \&{ 'Math::RiceMath::Stats::Analysis::' . $public };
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

=head1 NATIVE LIBRARY

Set C<RICEMATH_STATS_LIB> to a shared library file to select it directly.
A missing override raises C<LibraryNotFound> without a fallback search.
Otherwise, the loader checks C<Alien::RiceMath>, installed distribution share
folders, C<FFI::CheckLib>, system library paths, and the repository release folder.
The Alien and CheckLib modules are optional.
Linux uses F<.so> files. macOS uses F<.dylib> files. Windows uses F<.dll> files.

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
