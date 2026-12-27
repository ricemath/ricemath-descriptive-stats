package main;
use 5.020;
use strict;
use warnings;
use FindBin ();
use lib "$FindBin::RealBin/lib";
use RiceMathLibrary qw(library_skip_reason);
use Carp            qw(croak);
use File::Path      qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use Test2::V0;
plan skip_all => library_skip_reason() if library_skip_reason();
use Test2::V0 ();

# Without FFI::Platypus the module cannot load, so the whole file skips with the reason.
plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;

# Given a platform, when names are selected, then its native suffix is used.
for my $case (
    [ 'linux',   ['libricemath_descriptive_stats_capi.so'] ],
    [ 'darwin',  ['libricemath_descriptive_stats_capi.dylib'] ],
    [ 'MSWin32', [qw(ricemath_descriptive_stats_capi.dll libricemath_descriptive_stats_capi.dll)] ]
    )
{
    is( [ Math::RiceMath::Stats::library_names( $case->[0] ) ], $case->[1], "$case->[0] names" );
}

# Given a missing override, when discovery runs, then it fails before fallback.
{
    local $ENV{RICEMATH_STATS_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), 'absent' );
    my $error = dies { Math::RiceMath::Stats::library_path() };
    isa_ok( $error, ['Math::RiceMath::Stats::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_STATS_LIB/xms, 'override is named' );
    my $releases = 'https://github.com/ricemath/ricemath-descriptive-stats/releases';
    ok( index( "$error", $releases ) >= 0, 'prebuilt archive location is named' );
}

# Given a real override, when discovery runs, then that file wins.
my $dir    = tempdir( CLEANUP => 1 );
my ($name) = Math::RiceMath::Stats::library_names($^O);
my $file   = File::Spec->catfile( $dir, $name );
open my $out, '>', $file or croak "Cannot create $file: $!";
close $out or croak "Cannot close $file: $!";
{
    local $ENV{RICEMATH_STATS_LIB} = $file;
    is( Math::RiceMath::Stats::library_path(), $file, 'explicit file wins' );
}

# Given optional providers and search paths, when resolved, then priority is deterministic.
{
    local $ENV{RICEMATH_STATS_LIB}  = '';
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local $INC{'FFI/CheckLib.pm'}   = __FILE__;
    my ( $alien, $checked );
    local *Alien::RiceMath::dynamic_libs = sub { return $alien; };
    local *FFI::CheckLib::find_lib       = sub { return $checked; };
    {
        local @INC = ( $dir, @INC );
        my $share = File::Spec->catdir( $dir, qw(auto share dist Math-RiceMath-Stats) );
        make_path($share);
        my $path = File::Spec->catfile( $share, $name );
        open my $shared, '>', $path or croak "Cannot create $path: $!";
        close $shared or croak "Cannot close $path: $!";
        $checked = $file;
        is( Math::RiceMath::Stats::library_path(), $path, 'share precedes CheckLib' );
        $alien = $file;
        is( Math::RiceMath::Stats::library_path(), $file, 'Alien precedes share and CheckLib' );
    }
    $alien = undef;
    is( Math::RiceMath::Stats::library_path(), $file, 'optional CheckLib result' );
    $checked = undef;
    my $variable
        = $^O eq 'MSWin32' ? 'PATH' : $^O eq 'darwin' ? 'DYLD_LIBRARY_PATH' : 'LD_LIBRARY_PATH';
    local $ENV{$variable} = $dir;
    is( Math::RiceMath::Stats::library_path(), $file, 'system search path' );
    {
        local *Alien::RiceMath::dynamic_libs = sub { croak 'Alien unavailable'; };
        local *FFI::CheckLib::find_lib       = sub { croak 'CheckLib unavailable'; };
        is( Math::RiceMath::Stats::library_path(), $file, 'optional failures use system path' );
    }
    is( Math::RiceMath::Stats::in_directories( [$name], undef, '', {}, $dir ),
        $file, 'directory scan ignores invalid entries' );
}

# Given a native library, when public functions run, then their results are correct.
SKIP: {
    my $path = eval { Math::RiceMath::Stats::library_path() };
    if ( !$path ) {
        diag "$@";
        skip 'native library is not installed', 3;
    }
    is( Math::RiceMath::Stats::mean( [ 1, 2, 3 ] ),        2, 'mean' );
    is( Math::RiceMath::Stats::median( [ 3, 1, 2 ] ),      2, 'median' );
    is( Math::RiceMath::Stats::variance( [ 1, 2, 3 ], 1 ), 1, 'sample variance' );
}
done_testing;
1;
