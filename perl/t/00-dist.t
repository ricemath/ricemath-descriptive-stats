package main;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use File::Find qw(find);
use File::Spec;
use FindBin qw($RealBin);
use Test2::V0;
use version ();

my $dist          = File::Spec->catdir( $RealBin, q{..} );
my $manifest_path = File::Spec->catfile( $dist, q{MANIFEST} );
open my $manifest, q{<}, $manifest_path or croak "Cannot open $manifest_path: $!";
my @listed = <$manifest>;
chomp @listed;
close $manifest or croak "Cannot close $manifest_path: $!";
my @files;
find(
    {   wanted => sub {
            my $metadata = qr/(?:META[.](?:yml|json)|MYMETA[.][^\/]+)/xms;
            return if $File::Find::name =~ m{/(?:$metadata|Makefile|pm_to_blib)\z}xms;
            my $build = qr{/(?:blib|Math-RiceMath-Stats-v[^/]+)}xms;
            return if $File::Find::name =~ m{$build (?:/|[.]tar[.]gz\z)}xms;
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
ok( version::is_strict($Math::RiceMath::Stats::VERSION), 'Strict CPAN version' );
if ( -f $cargo_path ) {
    open my $cargo, q{<}, $cargo_path or croak "Cannot open $cargo_path: $!";
    my ($version) = map {/^version \s* = \s* " ([^"]+) " /xms} <$cargo>;
    close $cargo or croak "Cannot close $cargo_path: $!";
    ok( defined $version, q{Cargo package has a version} );
    my $perl_version = $Math::RiceMath::Stats::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, q{Perl version matches Cargo package} );
}
done_testing;

1;
