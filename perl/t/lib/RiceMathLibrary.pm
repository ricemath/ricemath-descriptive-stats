package RiceMathLibrary;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);

our @EXPORT_OK = qw(library_skip_reason);

# Returns the skip reason when the C library cannot be found, otherwise undef.
sub library_skip_reason {
    return "FFI::Platypus is not installed" if !eval { require FFI::Platypus; 1 };
    return if eval { require Math::RiceMath::Stats; Math::RiceMath::Stats::library_path(); 1 };
    return 'C library not present: set RICEMATH_STATS_LIB to the library file';
}

1;

__END__

=head1 NAME

RiceMathLibrary - Test helper that names the reason a test skips without the C library

=cut
