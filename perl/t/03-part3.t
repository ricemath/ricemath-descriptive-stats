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

# Function numbers 18 to 35 follow the C export order, as in the replay of the Rust core.
use File::Spec;
use FindBin qw($RealBin);

# Without FFI::Platypus the module cannot load, so the file skips before it is required.
plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;
plan skip_all => 'repository replay results required'
    if !$ENV{RICEMATH_STATS_RESULTS} || !-f $ENV{RICEMATH_STATS_RESULTS};

my @names
    = qw(sort_values median rank trimmed_mean winsorized_mean hodges_lehmann hodges_lehmann_shift quantile quantile_sorted iqr weighted_quantile weighted_quantile_sorted weighted_median mad mad_normal sn qn wilcoxon);
my @counts = ( 0, 0, 1, 1, 1, 0, 0, 2, 2, 1, 1, 1, 0, 0, 0, 0, 0, 4 );
my %paired = map { $_ => 1 } 6, 10, 11, 12;
my %module = (
    order    => [ 0 .. 2 ],
    location => [ 3 .. 6 ],
    quantile => [ 7 .. 12 ],
    scale    => [ 13 .. 16 ],
    wilcoxon => [17],
);

sub decode {
    my ( $index, $text ) = @_;
    my @v    = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $text;
    my @opts = splice @v, @v - $counts[$index];
    my ( $x, $y ) = ( [@v], [] );
    if ( $paired{$index} ) {
        my $n = shift @v;
        ( $x, $y ) = ( [ splice @v, 0, $n ], [@v] );
    }
    my $n       = @{$x};
    my $scratch = [ (0) x ( ( $n + @{$y} + 2 )**2 ) ];
    my @shape   = (
        [$x],
        [$x],
        [ $x, @opts, [ (0) x $n ], [ (0) x $n ] ],
        [ $x, @opts ],
        [ $x, @opts ],
        [ $x, $scratch ],
        [ $x, $y, $scratch ],
        [ $x, @opts ],
        [ $x, @opts ],
        [ $x, @opts ],
        [ $x, $y, @opts ],
        [ $x, $y, @opts ],
        [ $x, $y ],
        [ $x, $scratch ],
        [ $x, $scratch ],
        [ $x, $scratch ],
        [ $x, $scratch ],
        [ $x, @opts, $scratch ],
    );
    return @{ $shape[$index] };
}

open my $replay, '<', $ENV{RICEMATH_STATS_RESULTS} or croak "Rust replay: $!";
my @rows = <$replay>;
close $replay or croak "Rust replay close: $!";

sub bits {
    my ( $format, @values ) = @_;
    return [ map { $_ != $_ ? 'nan' : unpack 'H*', pack $format, $_ } @values ];
}

sub replay {
    my ( %seen, %errors );
    for my $line (@rows) {
        chomp $line;
        my ( $tag, $ty, $number, $case, $arguments, $expected, $status, $field ) = split /\t/xms,
            $line;
        next if $tag ne 'R' || $number < 18 || $number > 35;
        my $index    = $number - 18;
        my $name     = $names[$index] . ( $ty eq 'f32' ? '_f32' : '' );
        my $function = Math::RiceMath::Stats->can($name);
        ok( $function, "$name exists" ) or next;
        my @args = decode( $index, $arguments );

        if ($status) {
            next if $errors{$index}{$ty}++;
            my $error = dies { $function->(@args) };
            isa_ok(
                $error,
                [   'Math::RiceMath::Stats::Error::'
                        . ( $status % 256 == 1 ? 'InvalidInput' : 'NoValue' )
                ]
            );
            is( $error->status,   $status,                     "$name status" );
            is( $error->field,    $field eq '-' ? '' : $field, "$name field" );
            is( $error->position, ( $status >> 8 ) - 1,        "$name C position" );
            ok( length $error->reason, "$name reason" );
            next;
        }
        my $result = $function->(@args);
        my @got
            = ref $result eq 'HASH' ? @{$result}{qw(statistic p_value)}
            : ref $result           ? @{$result}
            :                         ($result);
        my @wanted = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $expected;

        # Expected hex is emitted by one Rust core run in the gate; f32 compares via pack 'f'.
        my $format = $ty eq 'f32' ? 'f' : 'd';
        is( bits( $format, @got ), bits( $format, @wanted ), "$name $case bits" );
        $seen{$name}{$arguments} = 1;
    }
    for my $name (@names) {
        for my $suffix ( '', '_f32' ) {
            ok( keys %{ $seen{ $name . $suffix } } >= 2, "$name$suffix two inputs" );
        }
    }
    for my $module ( sort keys %module ) {
        ok( ( grep { $errors{$_}{f64} } @{ $module{$module} } ), "$module error case" );
    }
    return;
}
replay();
open my $pod, '<', File::Spec->catfile( $RealBin, '..', 'lib', qw(Math RiceMath Stats.pm) )
    or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "POD close: $!";
for my $name (@Math::RiceMath::Stats::EXPORT_OK) {
    like( $text, qr/^\s+[^\n]*\b\Q$name\E\b/xms, "$name POD" );
}
my @input = ( 3, 1, 2 );
is( Math::RiceMath::Stats::sort_values( \@input ), [ 1, 2, 3 ], 'sort_values returns sorted data' );
is( \@input,                                       [ 3, 1, 2 ], 'sort_values keeps the input' );
my ( $order, $out ) = ( [ (0) x 3 ], [ (0) x 3 ] );
is( Math::RiceMath::Stats::rank( \@input, 0, $order, $out ), [ 3, 1, 2 ], 'rank result' );
is( $out, [ 3, 1, 2 ], 'rank fills out in place' );
done_testing;
1;
