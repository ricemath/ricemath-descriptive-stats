package Math::RiceMath::Stats;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = q{0.1.0};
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

Scratch needs 3*n for rank correlations, with n = length(x). Mann-Whitney
needs max(m+n, floor(m*n/2)+1) for exact or m+n for asymptotic tests.

Options use C codes: alternative 0 two-sided, 1 less, 2 greater; bias 0 biased,
1 corrected; method 0 exact, 1 asymptotic; continuity 0 false, 1 true.

=head1 FUNCTIONS

C<pearson_test> / C<pearson_test_f32> (x, y, alternative): Pearson coefficient and p-value.

C<spearman_test> / C<spearman_test_f32> (x, y, alternative, scratch): Spearman coefficient and p-value; scratch: 3*n.

C<pearson> / C<pearson_f32> (x, y): Pearson coefficient.

C<spearman> / C<spearman_f32> (x, y, scratch): Spearman coefficient; scratch: 3*n.

C<kendall_tau_b> / C<kendall_tau_b_f32> (x, y): Kendall tau-b.

C<kendall_tau_b_merge> / C<kendall_tau_b_merge_f32> (x, y, scratch): Merge tau-b; scratch: 3*n.

C<fisher_exact> / C<fisher_exact_f32> (table, alternative): Sample odds ratio and exact p-value.

C<fisher_conditional_odds_ratio> / C<fisher_conditional_odds_ratio_f32> (table): Conditional odds ratio.

C<fisher_odds_ratio_interval> / C<fisher_odds_ratio_interval_f32> (table, confidence, alternative): Odds ratio interval.

C<mann_whitney> / C<mann_whitney_f32> (x, y, alternative, method, continuity, scratch): U of x and p-value.

C<mean> / C<mean_f32> (data): Arithmetic mean.

C<variance> / C<variance_f32> (data, bias): Variance.

C<skewness> / C<skewness_f32> (data, bias): Skewness.

C<kurtosis> / C<kurtosis_f32> (data, bias): Excess kurtosis.

C<weighted_mean> / C<weighted_mean_f32> (data, weights): Weighted mean.

C<weighted_variance> / C<weighted_variance_f32> (data, weights): Biased weighted variance.

C<weighted_variance_frequency> / C<weighted_variance_frequency_f32> (data, weights): Frequency-weight corrected variance.

C<weighted_variance_reliability> / C<weighted_variance_reliability_f32> (data, weights): Reliability-weight corrected variance.

=head1 ERRORS

Nonzero C codes throw a L<Math::RiceMath::Stats::Error> subclass with that
call's detail. Inspect kind or class to branch, rather than reason text.
LibraryNotFound names the override and repository locations when loading fails.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
