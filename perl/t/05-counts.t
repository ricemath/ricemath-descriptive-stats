package main;    ## no critic (Modules::ProhibitExcessMainComplexity) -- A flat replay script.
use 5.020;
use strict;
use warnings;
use FindBin ();
use lib "$FindBin::RealBin/lib";
use RiceMathLibrary qw(library_skip_reason);
use Carp            qw(croak);
use Test2::V0;
BEGIN { plan skip_all => library_skip_reason() if library_skip_reason(); }
use File::Spec;
use FindBin               qw($RealBin);
use Math::RiceMath::Stats qw(
    chi_square_gof chi_square_gof_uniform chi_square_independence g_test_gof g_test_independence
    expected_counts cramers_v phi_coefficient mcnemar p_adjust reject
    chi_square_gof_uniform_f32 p_adjust_f32
);

my $fixtures
    = File::Spec->catdir( $RealBin, File::Spec->updir, File::Spec->updir, 'tests', 'fixtures' );

# An unpacked CPAN archive has no repository fixtures, so the file skips with the reason.
plan skip_all => 'repository fixtures required' if !-d $fixtures;

sub lines_of {
    my ($file) = @_;
    open my $in, '<', File::Spec->catfile( $fixtures, $file ) or croak "open $file: $!";
    my @lines = <$in>;
    close $in or croak "close $file: $!";
    chomp @lines;
    return @lines;
}

sub fields { return [ split /\t/xms, shift ] }

sub rows {
    my ( $file, $kind ) = @_;
    return grep { $_->[0] eq $kind } map { fields($_) } grep { !/\A\#/xms } lines_of($file);
}

sub counts { return [ split /,/xms, shift ] }

sub table {
    my ($v) = @_;
    my ( $r, $c, @cells ) = @{$v};
    return [ map { [ splice @cells, 0, $c ] } 1 .. $r ];
}

sub stat_ok { my ( $got, $want ) = @_; return abs( $got - $want ) <= 1e-12 * abs($want) + 1e-300 }
sub p_ok    { my ( $got, $want ) = @_; return abs( $got - $want ) <= 1e-10 * abs($want) + 1e-300 }

# Given the table rows of the reference file, when each test runs, then it matches the reference.
my $bad = 0;
for my $r ( rows( 'categorical.tsv', 'indep' ) ) {
    my $v   = counts( $r->[1] );
    my $yes = pop @{$v};
    my $got = chi_square_independence( table($v), $yes );
    $bad++ if !stat_ok( $got->{statistic}, $r->[2] ) || !p_ok( $got->{p_value}, $r->[4] );
}
for my $r ( rows( 'categorical.tsv', 'gindep' ) ) {
    my $got = g_test_independence( table( counts( $r->[1] ) ) );
    $bad++ if !stat_ok( $got->{statistic}, $r->[2] ) || !p_ok( $got->{p_value}, $r->[4] );
}
for my $r ( rows( 'categorical.tsv', 'cramer' ) ) {
    $bad++ if !stat_ok( cramers_v( table( counts( $r->[1] ) ) ), $r->[2] );
}
for my $r ( rows( 'categorical.tsv', 'phi' ) ) {
    $bad++ if !stat_ok( phi_coefficient( @{ counts( $r->[1] ) } ), $r->[2] );
}
for my $kind (qw(gof ggof)) {
    for my $r ( rows( 'categorical.tsv', $kind ) ) {
        my ( $par, $o, $e ) = split /;/xms, $r->[1];
        my $f   = $kind eq 'gof' ? \&chi_square_gof : \&g_test_gof;
        my $got = $f->( counts($o), [ split /,/xms, $e ], $par );
        $bad++ if !stat_ok( $got->{statistic}, $r->[2] ) || !p_ok( $got->{p_value}, $r->[4] );
    }
}
for my $r ( rows( 'categorical.tsv', 'mcnemar' ) ) {
    my ( $b, $c, $exact ) = @{ counts( $r->[1] ) };
    my $got = mcnemar( $b, $c, $exact );
    $bad++ if !stat_ok( $got->{statistic}, $r->[2] ) || !p_ok( $got->{p_value}, $r->[4] );
}
is( $bad, 0, 'every categorical reference row matches within the Rust tolerances' );

# Given the adjustment file, when each method runs by name, then the sets and hand values match.
my ( @lists, $checked, $wrong );
my %name = ( holm_sidak => 'holm-sidak' );
for my $f ( map { fields($_) } lines_of('p_adjust_cases.tsv') ) {
    if    ( $f->[0] eq 'P' ) { push @lists, [ split /\s+/xms, $f->[2] ] }
    elsif ( $f->[0] eq 'R' && $f->[1] < 40 ) {
        my $m     = $name{ $f->[2] } // $f->[2];
        my @want  = split //xms, $f->[4];
        my $found = reject( $lists[ $f->[1] ], $f->[3], uc $m );
        my $adj   = p_adjust( $lists[ $f->[1] ], $m );
        $wrong++ if "@{$found->{flags}}" ne "@want";
        $wrong++ if join( q{ }, map { $_ <= $f->[3] ? 1 : 0 } @{$adj} ) ne "@want";
        $checked++;
    }
    elsif ( $f->[0] eq 'H' ) {
        my $adj  = p_adjust( [ 0.01, 0.04, 0.03, 0.005 ], $name{ $f->[1] } // $f->[1] );
        my @want = split /\s+/xms, $f->[2];
        $wrong++ if grep { abs( $adj->[$_] - $want[$_] ) > 1e-12 } 0 .. 3;
    }
}
is( $wrong, undef, 'no adjustment row differs' );
ok( $checked > 100, "rows checked: $checked" );

# Given plain calls, when run, then the values are the documented ones, in both precisions.
is( chi_square_gof_uniform( [ 10, 20, 30 ] )->{statistic}, 10, 'uniform goodness of fit' );
is( [ map { sprintf '%.2f', $_ } @{ p_adjust( [ 0.01, 0.04, 0.03, 0.005 ], 'holm' ) } ],
    [ '0.03', '0.06', '0.06', '0.02' ],
    'documented p_adjust example'
);
is( p_adjust( [ 0.01, 0.04, 0.03, 0.005 ], 'HOLM' ),
    p_adjust( [ 0.01, 0.04, 0.03, 0.005 ], 'holm' ),
    'capitals accepted'
);
ok( abs( chi_square_gof_uniform_f32( [ 10, 20, 30 ] )->{statistic} - 10 ) < 1e-4, 'f32 form' );
is( p_adjust_f32( [ 0.5, 0.25 ], 'bonferroni' ), [ 1, 0.5 ], 'f32 adjustment' );
is( expected_counts( [ [ 10, 20 ], [ 30, 40 ] ] ), [ [ 12, 18 ], [ 28, 42 ] ], 'expected counts' );

# Given invalid input, when called, then the package error or a croak is raised.
isa_ok(
    dies { chi_square_independence( [ [5] ] ) },
    ['Math::RiceMath::Stats::Error::InvalidInput'],
    'one cell'
);
isa_ok(
    dies { p_adjust( [ 0.5, 1.5 ], 'holm' ) },
    ['Math::RiceMath::Stats::Error::InvalidInput'],
    'p above 1'
);
like( dies { p_adjust( [0.5], 'nope' ) }, qr/unknown\ method/xms, 'unknown method name' );

done_testing;

1;
