package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use Config;
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($RealBin);
use Test2::V0;
use Math::RiceMath::Stats ();

plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $RealBin, '..', '..', '.git' );

my $make   = $Config{make} || 'make';
my @search = File::Spec->path;
plan skip_all => 'make is not installed'
    if !-x $make && !grep { -x File::Spec->catfile( $_, $make ) } @search;
my $dist = File::Spec->catdir( $RealBin, '..' );
open my $manifest, '<', File::Spec->catfile( $dist, 'MANIFEST' ) or croak "MANIFEST: $!";
my @files = <$manifest>;
close $manifest or croak "MANIFEST close: $!";
chomp @files;

for my $required (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( scalar( grep { $_ eq $required } @files ), "$required is shipped" );
}
my $temporary = tempdir( CLEANUP => 1 );
for my $file (@files) {
    my ( $volume, $directory ) = File::Spec->splitpath($file);
    make_path( File::Spec->catdir( $temporary, $directory ) );
    copy( File::Spec->catfile( $dist, $file ), File::Spec->catfile( $temporary, $file ) )
        or croak "Cannot copy $file: $!";
}
my $original = getcwd();
chdir $temporary or croak "Cannot enter temporary distribution: $!";
for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
    open my $process, '-|', @{$command} or croak "Cannot run @{$command}: $!";
    my $output = do { local $/ = undef; <$process> };
    ok( close($process), "Given a temporary distribution, @{$command} succeeds" )
        or diag $output;
    for my $missing (
        qr/No \s+ such \s+ file/xms,
        qr/not \s+ found/xms,
        qr/Not \s+ in \s+ MANIFEST/xms,
        qr/MANIFEST .* missing/xms
        )
    {
        unlike( $output, $missing, "@{$command} reports no missing files" );
    }
}
my $archive = 'Math-RiceMath-Stats-v0.1.1.tar.gz';
ok( -s $archive, 'make dist produces a nonempty distribution tarball outside the tree' );
chdir $original or croak "Cannot restore working directory: $!";
done_testing;

1;
