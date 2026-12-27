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

# Without FFI::Platypus the module cannot load, so the file skips before it is required.
plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;
plan skip_all => 'repository replay results required'
    if !$ENV{RICEMATH_STATS_RESULTS} || !-f $ENV{RICEMATH_STATS_RESULTS};

my @names
    = qw(pearson_test spearman_test pearson spearman kendall_tau_b kendall_tau_b_merge fisher_exact fisher_conditional_odds_ratio fisher_odds_ratio_interval mann_whitney mean variance skewness kurtosis weighted_mean weighted_variance weighted_variance_frequency weighted_variance_reliability);

sub decode {
    my ( $number, $text ) = @_;
    my @raw    = split /,/xms, $text;
    my @v      = map { unpack 'd>', pack 'H*', $_ } @raw;
    my @counts = ( 1, 1, 0, 0, 0, 0, 1, 0, 2, 3, 0, 1, 1, 1, 0, 0, 0, 0 );
    my @opts   = splice @v, @v - $counts[$number];
    my @args;
    if ( $number >= 6 && $number <= 8 ) {
        @args = ( [ map { unpack 'Q>', pack 'H*', $_ } @raw[ 0 .. 3 ] ] );
    }
    elsif ( $number <= 5 || $number == 9 || $number >= 14 ) {
        my $n = shift @v;
        @args = ( [ splice @v, 0, $n ], [@v] );
    }
    else { @args = ( [@v] ); }
    push @args, @opts;
    push @args, [ (0) x ( 3 * @raw + @raw * @raw ) ]
        if $number == 1 || $number == 3 || $number == 5 || $number == 9;
    return @args;
}
open my $replay, '<', $ENV{RICEMATH_STATS_RESULTS} or croak "Rust replay: $!";
my @rows = <$replay>;
close $replay or croak "Rust replay close: $!";

sub replay {
    my %seen;
    my %errors;
    for my $line (@rows) {
        chomp $line;
        my ( $tag, $ty, $number, $case, $arguments, $expected, $status, $field ) = split /\t/xms,
            $line;
        next if $tag ne 'R' || $number >= @names;
        my $name     = $names[$number] . ( $ty eq 'f32' ? '_f32' : '' );
        my $function = Math::RiceMath::Stats->can($name);
        ok( $function, "$name exists" ) or next;
        my @args = decode( $number, $arguments );
        if ($status) {
            my $error = dies { $function->(@args) };
            isa_ok(
                $error,
                [   'Math::RiceMath::Stats::Error::'
                        . ( $status % 256 == 1 ? 'InvalidInput' : 'NoValue' )
                ]
            );
            is( $error->kind, $status & 255, 'error kind' );
            like( "$error", qr/\Q@{[$error->reason]}\E/xms, 'error string contains reason' );
            is( $error->status,   $status,                     "$name status" );
            is( $error->field,    $field eq '-' ? '' : $field, "$name field" );
            is( $error->position, ( $status >> 8 ) - 1,        "$name C position" );
            ok( length $error->reason, "$name reason" );
            is( $error->expected, undef, 'unset numeric field absent' );
            $errors{$number}++;
            next;
        }
        my $result = $function->(@args);
        my @fields = $number == 8 ? qw(lower upper)     : qw(statistic p_value);
        my @got    = ref $result  ? @{$result}{@fields} : ($result);
        my @wanted = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $expected;

        # Expected hex is emitted by one Rust core run in the gate; f32 compares via pack 'f'.
        my $format = $ty eq 'f32' ? 'f' : 'd';
        is( [ map { $_ != $_ ? 'nan' : unpack 'H*', pack $format, $_ } @got ],
            [ map { $_ != $_ ? 'nan' : unpack 'H*', pack $format, $_ } @wanted ],
            "$name $case bits"
        );
        $seen{$name}{$arguments} = 1;
    }
    for my $name (@names) {
        for my $suffix ( '', '_f32' ) {
            ok( keys %{ $seen{ $name . $suffix } } >= 2, "$name$suffix two inputs" );
        }
    }
    for my $number ( 2, 6, 9, 10 ) { ok( $errors{$number}, "$names[$number] error case" ); }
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
is( scalar @Math::RiceMath::Stats::EXPORT_OK, 186, 'all functions exportable' );
{
    local $ENV{RICEMATH_STATS_LIB} = '/absent/ricemath-descriptive-stats-library.so';
    is( system(
            $^X,
            '-I' . File::Spec->catdir( $RealBin, '..', 'lib' ),
            '-e',
            q{eval { require Math::RiceMath::Stats; Math::RiceMath::Stats::mean([1]) }; my $e = $@; exit(ref($e) eq 'Math::RiceMath::Stats::Error::LibraryNotFound' && "$e" =~ /absent/ && "$e" =~ /target.*release/ ? 0 : 1)}
        ),
        0,
        'missing library names both locations'
    );
}
my $input = [ 1 / 3 ];
Math::RiceMath::Stats::mean_f32($input);
is( $input, [ 1 / 3 ], 'f32 input is unchanged' );
my @numeric = qw(expected found index expected_value found_value);
for my $bit ( 0 .. 4 ) {
    my $detail = Math::RiceMath::Stats::FFI::Detail->new( set => 1 << $bit );
    $detail->$_(7) for @numeric;
    my $error = Math::RiceMath::Stats::Error->new( 1, $detail );
    for my $i ( 0 .. 4 ) {
        is( $error->${ \$numeric[$i] }(), $i == $bit ? 7 : undef, 'presence mask' );
    }
}
done_testing;
1;
