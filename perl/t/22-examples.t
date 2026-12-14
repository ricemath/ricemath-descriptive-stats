package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin qw($RealBin);
use Test2::V0;

# Run each perl block of docs/perl.md and compare its output with the text block after it.
sub read_text {
    my ($path) = @_;
    open my $file, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$file> };
    close $file or croak "Cannot close $path: $!";
    return $text;
}

my $root     = File::Spec->catdir( $RealBin, '..', '..' );
my $document = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my @pairs    = $document =~ / ^ ```perl \n (.*?) ^ ``` \n\n (?: <!-- [^\n]* --> \n\n )? ```text \n (.*?) ^ ``` $ /xmsg;
ok( @pairs >= 76, 'Given the page, it has two programs and one example for each function' );

SKIP: {
    skip 'FFI::Platypus is not installed', 1 if !eval { require FFI::Platypus; 1 };
    my $dir   = tempdir( CLEANUP => 1 );
    my $index = 0;
    while ( my ( $code, $want ) = splice @pairs, 0, 2 ) {
        $index++;
        my $script = File::Spec->catfile( $dir, "example$index.pl" );
        open my $out, '>', $script or croak "Cannot write $script: $!";
        print {$out} $code or croak "Cannot print: $!";
        close $out or croak "Cannot close $script: $!";
        my $got = qx{$^X -I$root/perl/lib $script 2>&1};
        is( $got, $want, "Example $index prints the shown result" );
    }
}
done_testing;

1;
