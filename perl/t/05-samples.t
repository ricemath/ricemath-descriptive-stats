package main;
use 5.020;
use strict;
use warnings;
use FindBin ();
use lib "$FindBin::RealBin/lib";
use RiceMathLibrary qw(library_skip_reason);
use Carp            qw(croak);
use Test2::V0;
plan skip_all => library_skip_reason() if library_skip_reason();
use File::Spec;
use FindBin qw($RealBin);

plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;
my $dir = File::Spec->catdir( $RealBin, '..', '..', 'tests', 'fixtures' );
plan skip_all => 'repository reference data required'
    if !-f File::Spec->catfile( $dir, 'censored.tsv' );

sub rows {
    my ( $name, $kind ) = @_;
    open my $file, '<', File::Spec->catfile( $dir, $name ) or croak "Cannot open $name: $!";
    my @lines = <$file>;
    chomp @lines;
    close $file or croak "Cannot close $name: $!";
    my @all = map { [ split /\t/xms, $_, -1 ] } grep { length && !/\A\#/xms } @lines;
    return grep { $_->[0] eq $kind } @all;
}

sub frac {
    my ($text) = @_;
    my ( $top, $bottom ) = split m{/}xms, $text;
    return defined $bottom ? $top / $bottom : $top + 0;
}

sub data {
    my ($text) = @_;
    my @pairs  = map { [ split /:/xms ] } split /,/xms, $text;
    return ( [ map { $_->[0] + 0 } @pairs ], [ map { $_->[1] + 0 } @pairs ] );
}

sub side { my ($name) = @_; return $name =~ /\Aleft/xms ? 1 : 0; }

sub close_to {
    my ( $got, $want, $tol, $what ) = @_;
    return ok( abs( $got - $want ) <= $tol * ( 1 + abs $want ), $what )
        || diag("got $got, want $want");
}

sub groups {
    my ($kind) = @_;
    my ( %by, @order );
    for my $r ( rows( 'censored.tsv', $kind ) ) {
        my $key = "$r->[1]|$r->[2]";
        push @order,         $key if !$by{$key};
        push @{ $by{$key} }, $r;
    }
    return map { $by{$_} } @order;
}

sub replay {
    for my $r ( rows( 'ecdf_tests.tsv', 'ks_volume' ) ) {
        close_to( 1 - Math::RiceMath::Stats::kolmogorov_exact_sf( $r->[1], frac( $r->[2] ) ),
            $r->[3], 1e-12, "ks_volume $r->[1]" );
    }
    for my $r ( rows( 'ecdf_tests.tsv', 'ad_sf' ) ) {
        close_to( Math::RiceMath::Stats::anderson_darling_sf( $r->[2], $r->[1] ),
            $r->[3], 1e-8, "ad_sf $r->[1]" );
        close_to( Math::RiceMath::Stats::anderson_darling_sf_at( $r->[2], $r->[1], 0.5 ),
            $r->[3], 1e-8, "ad_sf_at $r->[1]" );
    }
    for my $r ( rows( 'censored.tsv', 'iv' ) ) {
        my ( $option, $level ) = split /[|]/xms, $r->[2];
        my $got
            = Math::RiceMath::Stats::kaplan_meier_interval( $r->[3], $r->[4], side($option),
            $level );
        close_to( $got->{ $r->[5] eq 'low' ? 'lower' : 'upper' },
            $r->[6], 1e-12, "interval $r->[2]" );
    }
    for my $g ( groups('km') ) {
        my %want = map { $_->[5] => $_->[6] } @{$g};
        my ( $v, $d ) = data( $g->[0][3] );
        my $c   = side( $g->[0][2] );
        my $fit = Math::RiceMath::Stats::kaplan_meier( $v, $d, $c );
        for my $k ( 0 .. $#{ $fit->{values} } ) {
            close_to( $fit->{values}[$k],   $want{"value[$k]"}, 1e-13, "km value $k" );
            close_to( $fit->{cdf}[$k],      $want{"cdf[$k]"},   1e-13, "km cdf $k" );
            close_to( $fit->{variance}[$k], $want{"var[$k]"},   1e-13, "km var $k" );
        }
        close_to( $fit->{below_first}, $want{below}, 1e-13, 'km below' );
        my $m = Math::RiceMath::Stats::kaplan_meier_mean( $v, $d, $c );
        close_to( $m->{mean},     $want{mean},     1e-13, 'km mean' );
        close_to( $m->{variance}, $want{mean_var}, 1e-13, 'km mean var' );
        is( $m->{restricted}, $want{restricted} ? 1 : 0, 'km restricted' );
        my $f32 = Math::RiceMath::Stats::kaplan_meier_f32( $v, $d, $c );
        is( scalar @{ $f32->{values} }, scalar @{ $fit->{values} }, 'km f32 steps' );
    }
    for my $g ( groups('lr') ) {
        my %want = map { $_->[5] => $_->[6] } @{$g};
        my ( $x, $xd ) = data( $g->[0][3] );
        my ( $y, $yd ) = data( $g->[0][4] );
        my $o   = $g->[0][2];
        my $got = Math::RiceMath::Stats::logrank_test( $x, $xd, $y, $yd, side($o),
            $o =~ /gehan\z/xms ? 1 : 0, 0 );
        close_to( $got->{score},     $want{score},     1e-13, "lr score $o" );
        close_to( $got->{variance},  $want{variance},  1e-13, "lr variance $o" );
        close_to( $got->{statistic}, $want{statistic}, 1e-13, "lr statistic $o" );
        close_to( $got->{p_value},   $want{p_two},     1e-12, "lr p $o" );
        my $err = dies {
            Math::RiceMath::Stats::logrank_test( $x, [ 2, @{$xd}[ 1 .. $#{$xd} ] ],
                $y, $yd, 0, 0, 0 )
        };
        is( $err->field, 'x_detected', 'logrank bad flag names the argument' );
    }
    for my $g ( groups('gk') ) {
        my %want = map { $_->[5] => $_->[6] } @{$g};
        my ( $x, $xd ) = data( $g->[0][3] );
        my ( $y, $yd ) = data( $g->[0][4] );
        my ( $a, $b )  = split /[|]/xms, $g->[0][2];
        my $got
            = Math::RiceMath::Stats::generalized_kendall( $x, $xd, side($a), $y, $yd, side($b), 0 );
        for my $k (qw(tau score variance)) { close_to( $got->{$k}, $want{$k}, 1e-13, "gk $k" ); }
        close_to( $got->{p_value}, $want{p_two}, 1e-12, 'gk p' );
    }

    my ( $a, $b ) = ( [ 1, 2, 2.5 ], [ 3, 4, 0.5, 2.2 ] );
    for my $m ( 0, 1 ) {
        my $r = Math::RiceMath::Stats::ks_two_sample( $a, $b, $m );
        ok( $r->{p_value} > 0 && $r->{p_value} <= 1, "ks_two_sample method $m" );
    }
    ok( Math::RiceMath::Stats::kuiper_two_sample( $a, $b )->{statistic} > 0, 'kuiper_two_sample' );
    my $cdf = [ 0.1, 0.4, 0.8, 0.95 ];
    ok( Math::RiceMath::Stats::kuiper_one_sample($cdf)->{statistic} > 0, 'kuiper_one_sample' );
    ok( Math::RiceMath::Stats::anderson_darling_one_sample($cdf)->{p_value} > 0, 'ad_one_sample' );
    ok( Math::RiceMath::Stats::ks_one_sample( $cdf, 0 )->{statistic} > 0,        'ks_one_sample' );
    is( $cdf, [ 0.1, 0.4, 0.8, 0.95 ], 'caller input is not changed' );
    ok( Math::RiceMath::Stats::anderson_darling_k_sample( [ 1, 2, 3.5, 4, 5, 0.2, 6 ], [ 3, 4 ] )
            ->{variance} > 0,
        'ad_k_sample'
    );
    ok( Math::RiceMath::Stats::kolmogorov_sf(1) > 0, 'kolmogorov_sf' );
    ok( Math::RiceMath::Stats::kuiper_sf_f32(1) > 0, 'kuiper_sf_f32' );
    is( Math::RiceMath::Stats::kaplan_meier_at( 1.5, [ 1, 2 ], [ 0.2, 0.5 ], 0 ),
        0.2, 'kaplan_meier_at' );
    ok( Math::RiceMath::Stats::kaplan_meier_quantile( 0.3, [ 1, 2 ], [ 0.2, 0.5 ], 0 ) > 0,
        'kaplan_meier_quantile' );

    for my $case (
        [ kolmogorov_sf => sub { Math::RiceMath::Stats::kolmogorov_sf(-1) } ],
        [ ks_two_sample => sub { Math::RiceMath::Stats::ks_two_sample( [1], [2], 9 ) } ],
        [ interval => sub { Math::RiceMath::Stats::kaplan_meier_interval( 0.4, 0.02, 7, 0.5 ) } ],
        )
    {
        my $err = dies { $case->[1]->() };
        isa_ok( $err, ['Math::RiceMath::Stats::Error::InvalidInput'], "$case->[0] invalid input" );
    }

    return;
}

# The documented example runs and prints the documented output.
sub page_block {
    my ( $text, $start, $fence ) = @_;
    my $at = index $text, $start;
    return if $at < 0;
    my $from = index $text, "\n",    index $text, $fence, $at;
    my $to   = index $text, "\n```", $from;
    return substr $text, $from + 1, $to - $from;
}

sub documented {
    my $page = File::Spec->catfile( $RealBin, '..', '..', 'docs', 'perl.md' );
    open my $doc, '<', $page or croak "Cannot open $page: $!";
    my $text = do { local $/ = undef; <$doc> };
    close $doc or croak "Cannot close $page: $!";
    my $code
        = page_block( $text, "```perl\nuse Math::RiceMath::Stats qw(ks_two_sample", '```perl' );
    my $marker = '<!-- expected output of the sample tests example -->';
    my $want   = page_block( $text, $marker, '```text' );
    ok( defined $code && defined $want, 'documented example and output found' );
    open my $run, '-|', $^X, "-I$RealBin/../lib", '-e', $code // q{}
        or croak "Cannot run example: $!";
    my $got = do { local $/ = undef; <$run> };
    ok( close($run), 'documented example runs' );
    is( $got, $want, 'documented output equals the real output' );
    return;
}
replay();
documented();
done_testing;

1;
