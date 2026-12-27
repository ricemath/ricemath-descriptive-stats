package main;
use 5.020;
use strict;
use warnings;
use File::Spec;
use File::Temp qw(tempdir);
use Test2::V0;

# Without FFI::Platypus the module cannot load, so the whole file skips with the reason.
plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;

# Given an absent library file, when a function is called, then one sentence names the file, the variable and the archive.
{
    local $ENV{RICEMATH_STATS_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), 'absent' );
    my $error = dies { Math::RiceMath::Stats::mean( [ 1, 2, 3 ] ) };
    my ($name) = Math::RiceMath::Stats::library_names($^O);
    isa_ok( $error, ['Math::RiceMath::Stats::Error::LibraryNotFound'] );
    like( "$error", qr/\ALibraryNotFound: /xms, 'Given it, the message starts with the kind' );
    unlike( "$error", qr/\n/xms, 'Given it, the message is one line' );
    ok( index( "$error", $name ) >= 0, 'Given it, the missing file name is named' );
    ok( index( "$error", 'RICEMATH_STATS_LIB' ) >= 0, 'Given it, the environment variable is named' );
    ok( index( "$error", 'cargo build --release -p ricemath-descriptive-stats-capi' ) >= 0,
        'Given it, the build command is named' );
    ok(
        index( "$error", 'https://github.com/ricemath/ricemath-descriptive-stats/releases' ) >= 0,
        'Given it, the archive location is named'
    );
}

done_testing;

1;
