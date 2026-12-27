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
my $path = File::Spec->catfile( $RealBin, '..', '..', 'tests', 'data', 'ratio.tsv' );
plan skip_all => 'repository reference data required' if !-f $path;

# Given the oracle rows of tests/data/ratio.tsv, when replayed, then the limits agree and absent limits are undef.
open my $file, '<', $path or croak "Cannot open $path: $!";
my @rows = map { [ split /\t/xms, $_, -1 ] } grep { length && !/\A\#/xms } split /\r?\n/xms,
    do { local $/ = undef; <$file> };
close $file or croak "Cannot close $path: $!";

sub nums {
    my ($t) = @_;
    return [ map { $_ + 0 } split /,/xms, $t ];
}

sub check_rows {
    my %seen;
    for my $f (@rows) {
        my ( $name, $xs, $ys, $var, $conf, $kind, $ratio, $df, $t, $a, $b ) = @{$f};
        my $v = $var eq 'welch' ? 1 : 0;
        my $got;
        if ( $name eq 'ratio_of_means_from_summary' ) {
            my @p = ( split( /,/xms, $xs ), split( /,/xms, $ys ) );
            $got = Math::RiceMath::Stats::ratio_of_means_from_summary( @p, $v, $conf + 0 );
        }
        elsif ( $name eq 'ratio_of_means_paired' ) {
            $got = Math::RiceMath::Stats::ratio_of_means_paired( nums($xs), nums($ys), $conf + 0 );
        }
        else {
            $got = Math::RiceMath::Stats::ratio_of_means( nums($xs), nums($ys), $v, $conf + 0 );
        }
        $seen{$kind}++;
        is( $got->{kind}, $kind, "$name $kind kind" );
        my @present
            = $kind eq 'bounded' ? qw(lower upper) : $kind eq 'outside' ? qw(up_to from) : ();
        my %is = map { $_ => 1 } @present;
        for my $limit (qw(lower upper up_to from)) {
            next if $is{$limit};
            ok( !defined $got->{$limit}, "$name $kind $limit is undef" );
        }
        if (@present) {
            my $scale = abs $ratio;
            for my $w ( $a, $b ) { $scale = abs $w if abs $w > $scale; }
            ok( abs( $got->{ $present[0] } - $a ) <= 1e-9 * $scale, "$name $kind first limit" );
            ok( abs( $got->{ $present[1] } - $b ) <= 1e-9 * $scale, "$name $kind second limit" );
        }
    }
    return \%seen;
}

my $seen = check_rows();
ok( $seen->{unlimited} && $seen->{bounded} && $seen->{outside}, 'every kind has rows' );

# Given the single-precision form, when called, then the kind is the same.
my $one = Math::RiceMath::Stats::ratio_of_means_f32(
    [ 12,  13.5, 11.8, 12.9, 13.1 ],
    [ 6.1, 5.8,  6.4,  6,    5.7 ],
    0, 0.95
);
my $two = Math::RiceMath::Stats::ratio_of_means(
    [ 12,  13.5, 11.8, 12.9, 13.1 ],
    [ 6.1, 5.8,  6.4,  6,    5.7 ],
    0, 0.95
);
is( $one->{kind}, $two->{kind}, 'f32 kind equals f64 kind' );

# Given a short sample, when called, then an error is thrown.
ok( dies { Math::RiceMath::Stats::ratio_of_means( [1], [1], 0, 0.9 ) }, 'short sample dies' );
done_testing;

1;
