package main;
use 5.020;
use strict;
use warnings;
use FindBin ();
use lib "$FindBin::RealBin/lib";
use RiceMathLibrary qw(library_skip_reason);
use Test2::V0;
BEGIN { plan skip_all => library_skip_reason() if library_skip_reason(); }
use Carp qw(croak);
use File::Spec;
use FindBin qw($RealBin);
use Math::RiceMath::Stats;

my $path = File::Spec->catfile( $RealBin, File::Spec->updir, File::Spec->updir, 'tests', 'data',
    'streaming.tsv' );
plan skip_all => 'repository reference data required' if !-f $path;
open my $handle, '<', $path or croak "cannot open $path: $!";
chomp( my @all = <$handle> );
my @lines = grep { !/\A\#/xms } @all;
close $handle or croak 'cannot close';

sub rows {
    my ($kind) = @_;
    return map { [ split /\t/xms ] } grep {/\A\Q$kind\E\t/xms} @lines;
}

sub list {
    my ($text) = @_;
    return [ map { $_ + 0 } split /,/xms, $text ];
}

sub near {
    my ( $got, $want, $tol, $floor, $what ) = @_;
    my $scale = abs $want;
    $scale = $floor if $scale < $floor;
    return ok( abs( $got - $want ) <= $tol * $scale, $what ) || diag "$got vs $want";
}

# Given the exact moments rows, when pushed and merged, then the results agree.
for my $row ( rows('moments') ) {
    my $xs = list( $row->[2] );
    my ( $n, $mean, $m2 ) = @{$row}[ 3, 4, 5 ];
    my $one = Math::RiceMath::Stats::RunningMoments->new;
    $one->push($_) for @{$xs};
    my $half = int( @{$xs} / 2 );
    my $front
        = Math::RiceMath::Stats::RunningMoments->new->push_array( [ @{$xs}[ 0 .. $half - 1 ] ] );
    my $back
        = Math::RiceMath::Stats::RunningMoments->new->push_array( [ @{$xs}[ $half .. $#{$xs} ] ] );
    $front->merge($back);

    for my $pair ( [ $one, 1e-12 ], [ $front, 1e-13 ] ) {
        my ( $m, $tol ) = @{$pair};
        is( $m->count, $n, 'count' );
        near( $m->mean,                $mean,    $tol, 0, 'mean' );
        near( $m->variance_population, $m2 / $n, $tol, 0, 'variance_population' );
        is( $m->min, $row->[8] + 0, 'min' );
        is( $m->max, $row->[9] + 0, 'max' );
        near( $m->variance, $m2 / ( $n - 1 ), $tol, 0, 'variance' ) if $n >= 2;
    }
}
for my $row ( rows('weighted') ) {
    my $w = Math::RiceMath::Stats::RunningWeighted->new->push_array( list( $row->[2] ),
        list( $row->[3] ) );
    near( $w->sum_of_weights, $row->[4],             1e-13, 0, 'sum_of_weights' );
    near( $w->mean,           $row->[5],             1e-13, 0, 'weighted mean' );
    near( $w->variance,       $row->[6] / $row->[4], 1e-12, 0, 'weighted variance' );
}
for my $row ( rows('cov') ) {
    my $c = Math::RiceMath::Stats::RunningCovariance->new->push_array( list( $row->[2] ),
        list( $row->[3] ) );
    near( $c->slope,      $row->[8] / $row->[6],         1e-12, 1, 'slope' );
    near( $c->covariance, $row->[8] / ( $c->count - 1 ), 1e-12, 1, 'covariance' );
    my ( $xs, $ys ) = ( list( $row->[2] ), list( $row->[3] ) );
    my $one = Math::RiceMath::Stats::RunningCovariance->new;
    $one->push( $xs->[$_], $ys->[$_] ) for 0 .. $#{$xs};
    my $half = int( @{$xs} / 2 );
    my $front_cov
        = Math::RiceMath::Stats::RunningCovariance->new->push_array( [ @{$xs}[ 0 .. $half - 1 ] ],
        [ @{$ys}[ 0 .. $half - 1 ] ] );
    my $back_cov
        = Math::RiceMath::Stats::RunningCovariance->new->push_array( [ @{$xs}[ $half .. $#{$xs} ] ],
        [ @{$ys}[ $half .. $#{$ys} ] ] );
    $front_cov->merge($back_cov);

    for my $state ( $one, $front_cov ) {
        is( $state->count, scalar @{$xs}, 'covariance count' );
        near( $state->correlation, $row->[8] / sqrt( $row->[6] * $row->[7] ),
            1e-12, 1, 'covariance correlation' );
        near( $state->intercept, $row->[5] - $row->[8] / $row->[6] * $row->[4],
            1e-12, 1, 'covariance intercept' );
    }

}
for my $row ( rows('ewm') ) {
    my $e = Math::RiceMath::Stats::ExponentialMoments->new( $row->[2] + 0 )
        ->push_array( list( $row->[3] ) );
    near( $e->mean, $row->[4], 1e-13, 1, 'ewm mean' );
    my $one = Math::RiceMath::Stats::ExponentialMoments->new( $row->[2] + 0 );
    $one->push($_) for @{ list( $row->[3] ) };
    for my $state ( $e, $one ) {
        is( $state->count, scalar @{ list( $row->[3] ) }, 'ewm count' );
        near( $state->mean,               $row->[4],         1e-13, 1, 'ewm individual push mean' );
        near( $state->variance,           $row->[5],         1e-12, 1, 'ewm variance' );
        near( $state->standard_deviation, sqrt( $row->[5] ), 1e-12, 1, 'ewm standard deviation' );
    }

}
my $single = Math::RiceMath::Stats::RunningMomentsF32->new->push_array( [ 1, 2, 3, 4 ] );
near( $single->mean, 2.5, 1e-6, 0, 'f32 mean' );

# Given invalid input, when called, then an error object is thrown.
my $bad = Math::RiceMath::Stats::RunningMoments->new;
ok( dies { $bad->push( 'nan' + 0 ) }, 'NaN push dies' );
ok( dies { $bad->mean },              'empty mean dies' );
isa_ok(
    dies { Math::RiceMath::Stats::ExponentialMoments->new(0) },
    ['Math::RiceMath::Stats::Error'],
    'alpha 0'
);

done_testing;

1;
