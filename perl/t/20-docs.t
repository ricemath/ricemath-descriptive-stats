package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use File::Spec;
use FindBin qw($RealBin);
use Test2::V0;

plan skip_all => 'repository checkout required'
    if !-e File::Spec->catfile( $RealBin, '..', '..', '.git' );
plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path or croak "Cannot open $path: $!";
    my $text = do { local $/ = undef; <$file> };
    close $file or croak "Cannot close $path: $!";
    return $text;
}

my $root     = File::Spec->catdir( $RealBin, '..', '..' );
my $document = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script   = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my ($source) = $document =~ / ^ ```perl \n (.*?) ^ ``` $ /xmsg;
is( $source, read_text($script), 'Given the example, its documented Perl block equals the script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my $offset = index $document, $marker;
ok( $offset >= 0, 'Document has the expected output marker' );
my $after_marker = $offset >= 0 ? substr( $document, $offset + length $marker ) : '';
my ($expected) = $after_marker =~ / \A \s* ```text \n (.*?) ^ ``` $ /xms;
ok( defined $expected, 'Document has the marked expected output block' );
open my $process, '-|', $^X, "-I$root/perl/lib", $script or croak "Cannot run example: $!";
my @actual = <$process>;
ok( close($process), 'Given the example, running it succeeds' );
my @expected = split /(?<=\n)/xms, $expected // '';
is( scalar @actual, scalar @expected, 'Example output line count matches the document' );

for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'Example output line ' . ( $index + 1 ) );
}
for my $name (@Math::RiceMath::Stats::EXPORT_OK) {
    like( $document, qr/`\Q$name\E`/xms, "$name is documented" );
}
done_testing;

1;
