package Math::RiceMath::Stats;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = q{0.1.0};
our @EXPORT_OK;
use Math::RiceMath::Stats::FFI;
my @table = (
    'pearson_test x y alternative',
    'spearman_test x y alternative scratch',
    'pearson x y',
    'spearman x y scratch',
    'kendall_tau_b x y',
    'kendall_tau_b_merge x y scratch',
    'fisher_exact table alternative',
    'fisher_conditional_odds_ratio table',
    'fisher_odds_ratio_interval table confidence alternative',
    'mann_whitney x y alternative method continuity scratch',
    'mean data',
    'variance data bias',
    'skewness data bias',
    'kurtosis data bias',
    'weighted_mean data weights',
    'weighted_variance data weights',
    'weighted_variance_frequency data weights',
    'weighted_variance_reliability data weights',
);

for my $row (@table) {
    my ( $name, @args ) = split /\s+/xms, $row;
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : '' );
        push @EXPORT_OK, $public;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public functions.
        *{$public} = Math::RiceMath::Stats::FFI::binding( 'rm_stats_' . $public, \@args, $single );
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Stats - Statistics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Stats ();

=head1 DESCRIPTION

This distribution provides the foundation for Perl bindings to the RiceMath
statistics C library through FFI::Platypus 2.x. Functions accept positional
arguments. Slices and scratch are array references; table is four row-major
unsigned counts. Scratch must have the capacity required by the Rust API and
is updated in place. Inputs must be finite. Functions return a number or a hash
with statistic/p_value (tests), or lower/upper (intervals). The _f32 variants
round inputs and outputs to single precision. Nothing is exported by default.

Options use C codes: alternative 0 two-sided, 1 less, 2 greater; bias 0 biased,
1 corrected; method 0 exact, 1 asymptotic; continuity 0 false, 1 true.

=head1 FUNCTIONS

=head2 pearson_test / pearson_test_f32 (x, y, alternative)

Pearson coefficient and Student-t p-value.

=head2 spearman_test / spearman_test_f32 (x, y, alternative, scratch)

Spearman coefficient and Student-t p-value; scratch needs 3 * length(x).

=head2 pearson / pearson_f32 (x, y)

Pearson coefficient.

=head2 spearman / spearman_f32 (x, y, scratch)

Spearman coefficient; scratch needs 3 * length(x).

=head2 kendall_tau_b / kendall_tau_b_f32 (x, y)

Kendall tau-b coefficient.

=head2 kendall_tau_b_merge / kendall_tau_b_merge_f32 (x, y, scratch)

Merge-counting tau-b; scratch needs 3 * length(x).

=head2 fisher_exact / fisher_exact_f32 (table, alternative)

Sample odds ratio and Fisher exact p-value.

=head2 fisher_conditional_odds_ratio / fisher_conditional_odds_ratio_f32 (table)

Conditional odds ratio.

=head2 fisher_odds_ratio_interval / fisher_odds_ratio_interval_f32 (table, confidence, alternative)

Conditional odds ratio confidence interval.

=head2 mann_whitney / mann_whitney_f32 (x, y, alternative, method, continuity, scratch)

U of x and p-value. Scratch needs max(m+n, floor(m*n/2)+1) for exact tests,
or m+n for asymptotic tests, where m and n are the sample lengths.

=head2 mean / mean_f32 (data)

Arithmetic mean.

=head2 variance / variance_f32 (data, bias)

Variance.

=head2 skewness / skewness_f32 (data, bias)

Skewness.

=head2 kurtosis / kurtosis_f32 (data, bias)

Excess kurtosis.

=head2 weighted_mean / weighted_mean_f32 (data, weights)

Weighted mean.

=head2 weighted_variance / weighted_variance_f32 (data, weights)

Biased weighted variance.

=head2 weighted_variance_frequency / weighted_variance_frequency_f32 (data, weights)

Variance corrected for frequency weights.

=head2 weighted_variance_reliability / weighted_variance_reliability_f32 (data, weights)

Variance corrected for reliability weights.

=head1 ERRORS

Nonzero C codes throw a L<Math::RiceMath::Stats::Error> subclass with that
call's detail. Inspect kind or class to branch, rather than reason text.
LibraryNotFound names the override and repository locations when loading fails.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
