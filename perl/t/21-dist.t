package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use Config;
use CPAN::Meta;
use CPAN::Meta::Validator;
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($RealBin);
use Test2::V0;

plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $RealBin, '..', '..', '.git' );
plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;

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
my $metadata;
for my $command (
    [ $^X,   'Makefile.PL' ],
    [ $make, 'distcheck' ],
    [ $make, 'distmeta' ],
    [ $make, 'dist' ]
    )
{
    open my $process, '-|', @{$command} or croak "Cannot run @{$command}: $!";
    my $output = do { local $/ = undef; <$process> };
    ok( close($process), "Given a temporary distribution, @{$command} succeeds" )
        or diag $output;
    # make dist lists the files it copies and adds to MANIFEST. A file named *missing* (t/23-library-missing.t)
    # is not a missing file, and the pattern below spans lines, so those listing lines are left out first.
    ( my $report = $output ) =~ s/^ Added \s+ to \s+ MANIFEST: [^\n]* \n //xmg;
    $report =~ s/^ \S* Math-RiceMath-Stats-v0\.1\.2 \/ [^\n]* \n //xmg;
    $metadata = CPAN::Meta->load_file('Math-RiceMath-Stats-v0.1.2/META.json')
        if $command->[1] && $command->[1] eq 'distmeta';
    for my $missing (
        qr/No \s+ such \s+ file/xms,
        qr/not \s+ found/xms,
        qr/Not \s+ in \s+ MANIFEST/xms,
        qr/MANIFEST .* missing/xms
        )
    {
        unlike( $report, $missing, "@{$command} reports no missing files" );
    }
}

# Given distribution metadata, when validated, then meta-spec 2 and CPAN resources agree.
my $data      = $metadata->as_struct;
my $validator = CPAN::Meta::Validator->new($data);
ok( $validator->is_valid, 'metadata validates against meta-spec 2' )
    or diag join '; ', $validator->errors;
is( $data->{'meta-spec'}{version},             2, 'metadata schema version' );
is( $data->{author},                           ['Kevin J. Rice <info@ricemath.com>'], 'author' );
is( { map { $_ => 1 } @{ $data->{license} } }, { mit => 1, apache_2_0 => 1 }, 'dual license' );
my $web = 'https://github.com/ricemath/ricemath-descriptive-stats';
is( $data->{resources}{homepage}, "$web/blob/HEAD/docs/perl.md", 'homepage' );
is( $data->{resources}{repository},
    { type => 'git', url => "$web.git", web => $web }, 'repository' );
is( $data->{resources}{bugtracker}{web}, "$web/issues", 'bug tracker' );

my $archive = 'Math-RiceMath-Stats-v0.1.2.tar.gz';
ok( -s $archive, 'make dist produces a nonempty distribution tarball outside the tree' );
chdir $original or croak "Cannot restore working directory: $!";
done_testing;

1;
