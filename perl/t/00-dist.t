package main;

use 5.020;
use strict;
use warnings;

use Carp               qw(croak);
use ExtUtils::Manifest qw(maniread);
use File::Find         qw(find);
use File::Spec;
use FindBin qw($RealBin);
use Test2::V0;
use version ();

my $dist          = File::Spec->catdir( $RealBin, q{..} );
my $manifest_path = File::Spec->catfile( $dist, q{MANIFEST} );
my @listed        = grep { !/\AMETA[.](?:yml|json)\z/xms } keys %{ maniread($manifest_path) };
my @files;
find(
    {   wanted => sub {
            my $relative = File::Spec->abs2rel( $File::Find::name, $dist );
            $relative = join '/', File::Spec->splitdir($relative);
            my $metadata = qr/(?:META[.](?:yml|json)|MYMETA[.][^\/]+)/xms;
            return if $relative =~ m{\A(?:$metadata|Makefile|pm_to_blib)\z}xms;
            my $build = qr/(?:blib|Math-RiceMath-Stats-v[^\/]+)/xms;
            return if $relative =~ m{\A$build (?:/|[.]tar[.]gz\z)}xms;
            return if !-f $File::Find::name;
            push @files, $relative;
        },
        no_chdir => 1,
    },
    $dist
);
is( [ sort @listed ], [ sort @files ], q{MANIFEST lists every distribution file exactly once} );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "Manifest entry exists: $file" );
}

my $has_platypus = eval { require FFI::Platypus; 1 };
SKIP: {
    skip 'FFI::Platypus is not installed', 2 if !$has_platypus;
    ok( lives { require Math::RiceMath::Stats; },            q{Module loads} );
    ok( version::is_strict($Math::RiceMath::Stats::VERSION), 'Strict CPAN version' );
}
my $cargo_path = File::Spec->catfile( $dist, q{..}, q{Cargo.toml} );
if ( -f $cargo_path ) {
    open my $cargo, q{<}, $cargo_path or croak "Cannot open $cargo_path: $!";
    my ($version) = map {/^version \s* = \s* " ([^"]+) " /xms} <$cargo>;
    close $cargo or croak "Cannot close $cargo_path: $!";
    ok( defined $version, q{Cargo package has a version} );

    # Read the version from the module text so this check needs no FFI::Platypus.
    my $pm_path = File::Spec->catfile( $dist, qw(lib Math RiceMath Stats.pm) );
    open my $pm, q{<}, $pm_path or croak "Cannot open $pm_path: $!";
    my ($perl_version) = map {/^our \s+ \$VERSION \s* = \s* '([^']+)'/xms} <$pm>;
    close $pm or croak "Cannot close $pm_path: $!";
    $perl_version //= q{};
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, q{Perl version matches Cargo package} );
}

my $workflow_path = File::Spec->catfile( $dist, q{..}, q{.github}, q{workflows}, q{cpan.yml} );
SKIP: {
    skip 'repository checkout required', 10
        if !-e File::Spec->catfile( $dist, q{..}, q{.git} );
    ok( -f $workflow_path, q{CPAN workflow exists} );
    open my $wf, q{<}, $workflow_path or croak "Cannot open $workflow_path: $!";
    my $yaml = do { local $/ = undef; <$wf> };
    close $wf or croak "Cannot close $workflow_path: $!";
    like(
        $yaml,
        qr/^\s*tags:\s*\[\s*'v\*'\s*,\s*'perl-v\*'\s*\]/xms,
        q{Workflow triggers on v* and perl-v* tags}
    );
    like( $yaml, qr/^\s*workflow_dispatch:/xms,          q{Workflow has a manual trigger} );
    like( $yaml, qr/ricemath-descriptive-stats-capi/xms, q{Workflow builds the C library} );
    like( $yaml, qr/make\s+dist\b/xms,                   q{Workflow builds the tarball} );
    like(
        $yaml,
        qr{fastapi\.metacpan\.org/v1/release/Math-RiceMath-Stats-}xms,
        q{Workflow checks MetaCPAN for duplicates}
    );
    like( $yaml, qr/environment:\s*cpan\b/xms, q{Workflow uses the cpan environment} );
    like(
        $yaml,
        qr{if:\s*github\.event_name\s*==\s*'push'}xms,
        q{Publish job runs on push events only}
    );
    like(
        $yaml,
        qr{startsWith\(github\.ref,\s*'refs/tags/perl-v'\)}xms,
        q{Publish job accepts perl-v tags}
    );
    like( $yaml, qr/cpan-upload\s+-u\s+"\$PAUSE_USER"/xms, q{Workflow uploads with cpan-upload} );
    like(
        $yaml,
        qr/if:\s*github[.]event_name\s*==\s*'push'.*?cpan-upload/xms,
        q{Workflow gates cpan-upload on tag pushes only}
    );
}
done_testing;

1;
