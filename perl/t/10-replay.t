package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

# Given no results variable, when the reader runs, then its failure names the variable.
{
    local $ENV{RICEMATH_STATS_RESULTS} = undef;
    like( dies { Replay::read_rows() },
        qr/RICEMATH_STATS_RESULTS/xms, 'missing results environment names RICEMATH_STATS_RESULTS' );
}

# Given Rust output, when every public Perl call runs, then status, bits and field agree.
my ( $rows, $count ) = Replay::read_rows();
my ( %seen, @differences );
for my $row ( @{$rows} ) {
    $seen{ $row->{precision} }{ $row->{number} }++;
    my $difference = Replay::compare_call($row);
    push @differences, $difference if defined $difference;
}
note $_ for @differences[ 0 .. ( @differences < 10 ? $#differences : 9 ) ];
note scalar @{$rows} . ' replayed lines; ' . scalar @differences . ' differences';
is( scalar @differences, 0, 'every R line has equal status, result bits and detail field' );

# Given the file, when counted, then END agrees and each function has both precisions.
is( scalar @{$rows}, $count, 'R count equals END' );
ok( $count > 0, 'replay has rows' );
for my $precision (qw(f64 f32)) {
    for my $number ( 0 .. $#{ Replay::functions() } ) {
        my $name = Replay::functions()->[$number][0];
        ok( $seen{$precision}{$number}, "$precision $name has a line" );
    }
}
done_testing;
1;
