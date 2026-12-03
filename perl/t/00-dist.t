use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use File::Find qw(find);
use File::Spec;
use FindBin qw($RealBin);
use Test2::V0;

my $dist = File::Spec->catdir( $RealBin, q{..} );
my $manifest_path = File::Spec->catfile( $dist, q{MANIFEST} );
open my $manifest, q{<}, $manifest_path or croak "Cannot open $manifest_path: $!";
my @listed = map { chomp; $_ } <$manifest>;
close $manifest or croak "Cannot close $manifest_path: $!";
my @files;
find(
    {
        wanted => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
        no_chdir => 1,
    },
    $dist
);
is( [ sort @listed ], [ sort @files ], q{MANIFEST lists every distribution file exactly once} );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "Manifest entry exists: $file" );
}

ok( lives { require Math::RiceMath::Stats; }, q{Module loads} );
my $cargo_path = File::Spec->catfile( $dist, q{..}, q{Cargo.toml} );
open my $cargo, q{<}, $cargo_path or croak "Cannot open $cargo_path: $!";
my ($version) = map { /^version \s* = \s* " ([^"]+) " /xms } <$cargo>;
close $cargo or croak "Cannot close $cargo_path: $!";
ok( defined $version, q{Cargo package has a version} );
is( $Math::RiceMath::Stats::VERSION, $version, q{Perl version matches Cargo package} );
is( \@Math::RiceMath::Stats::EXPORT_OK, [], q{Scaffold exports no functions} );
done_testing;
