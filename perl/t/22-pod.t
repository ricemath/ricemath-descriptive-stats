package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use File::Find;
use File::Spec;
use FindBin qw($RealBin);
use Pod::Checker;
use Test2::V0;

my $lib  = File::Spec->catdir( $RealBin, '..', 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Stats.pm) );

my @files;
find( { wanted => sub { push @files, $File::Find::name if /\.pm\z/xms }, no_chdir => 1 }, $lib );
ok( scalar @files, 'Given lib, it has module files' );
for my $file ( sort @files ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "Cannot open null device: $!";
    $checker->parse_from_file( $file, $null );
    close $null or croak "Cannot close null device: $!";
    is( [ $checker->num_errors, $checker->num_warnings ],
        [ 0,                    0 ],
        "Given $file, Pod::Checker finds no error or warning"
    );
}

open my $handle, '<', $main or croak "Cannot open $main: $!";
my $text = do { local $/ = undef; <$handle> };
close $handle or croak "Cannot close $main: $!";

my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @found = grep {
    my $h = $_;
    grep { $h eq $_ } @required
} $text =~ /^=head1[ ]+(.+?)[ ]*$/xmsg;
is( \@found, \@required, 'Given the module, all 13 required head1 sections exist in order' );
like( $text, qr{https://justanyone\.com}xms, 'Given the module, it names justanyone.com' );

my $loaded = eval { require Math::RiceMath::Stats; 1 };
my @exports
    = $loaded
    ? @Math::RiceMath::Stats::EXPORT_OK
    : map { ( $_, $_ . '_f32' ) } $text =~ /^[ ]{4}'(\w+)[ ]rm_stats_/xmsg;
ok( scalar @exports, 'Given the module, it lists exported functions' );
for my $name (@exports) {
    my ($body) = $text =~ /^=head2[ ]+\Q$name\E[ ]*\n(.*?)(?=^=head[12]|^=cut)/xmsg;
    ok( defined $body && $body =~ /\S/xms, "Given $name, it has a non-empty head2 section" );
}

my ($synopsis) = $text =~ /^=head1[ ]SYNOPSIS\n(.*?)^=head1/xms;
my $script = join "\n",
    map {s/\A[ ]{4}//xmsr} grep { /\A[ ]{4}/xms || /\A\s*\z/xms } split /\n/xms, $synopsis // q{};
unlike(
    $script,
    qr/print\w*\s+\$VERSION|\$VERSION\s*;/xms,
    'Given the synopsis, it does not just print the version'
);
like( $script, qr/use[ ]Math::RiceMath::Stats/xms, 'Given the synopsis, it loads the module' );
my $has_library = $loaded && eval { Math::RiceMath::Stats::library_path(); 1 };
SKIP: {
    skip 'native library not present', 2 if !$has_library;
    my $file = File::Spec->catfile( File::Spec->tmpdir, "synopsis-$$.pl" );
    open my $out, '>', $file or croak "Cannot write $file: $!";
    print {$out} $script or croak "Cannot print: $!";
    close $out           or croak "Cannot close $file: $!";
    open my $proc, '-|', $^X, "-I$lib", $file or croak "Cannot run synopsis: $!";
    my $output = do { local $/ = undef; <$proc> };
    ok( close($proc),             'Given the synopsis, running it exits 0' );
    ok( length( $output // q{} ), 'Given the synopsis, it prints output' );
    unlink $file;
}

my $changes = File::Spec->catfile( $RealBin, '..', 'Changes' );
ok( -f $changes, 'Given the distribution, Changes exists' );
my $version = ( $text =~ /our[ ]\$VERSION[ ]=[ ]'([^']+)'/xms )[0] =~ s/\Av//xmsr;
open my $changes_handle, '<', $changes or croak "Cannot open $changes: $!";
my $changes_text = do { local $/ = undef; <$changes_handle> };
close $changes_handle or croak "Cannot close $changes: $!";
like( $changes_text, qr/\bv?\Q$version\E\b/xms, 'Given Changes, it mentions the current version' );

done_testing;

1;
