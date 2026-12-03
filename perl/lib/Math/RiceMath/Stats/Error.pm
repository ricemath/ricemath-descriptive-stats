package Math::RiceMath::Stats::Error;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;
my @kinds = qw(Ok InvalidInput NoValue NullPointer Panic UnknownError);
my @names = qw(ok invalid_input no_value null_pointer panic unknown_error);

sub new {
    my ( $class, $status, $detail ) = @_;
    my $kind   = $status & 255;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $names[$kind],
        position  => ( $status >> 8 ) - 1,
        field     => $detail->field,
        reason    => $detail->reason
    );
    for my $name (qw(field reason)) { $fields{$name} =~ s/\0.*\z//xms; }
    my $mask = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $fields{$name} = $detail->$name() if $detail->set & $mask;
        $mask <<= 1;
    }
    $fields{message} = "$fields{kind_name}: $fields{field}: $fields{reason}";
    return bless \%fields, __PACKAGE__ . '::' . ( $kinds[$kind] // 'UnknownError' );
}
sub throw { my ($self) = @_; croak $self; }
for my $name (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install named accessors.
    *{$name} = sub { return $_[0]->{$name}; };
}
for my $kind ( @kinds, 'LibraryNotFound' ) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Declare error inheritance.
    @{ __PACKAGE__ . '::' . $kind . '::ISA' } = (__PACKAGE__);
}
1;
__END__
=head1 NAME

Math::RiceMath::Stats::Error - Per-call C error details

=head1 DESCRIPTION

Errors stringify to their message. Accessors are status (full C code), kind,
kind_name, field, reason, position (zero-based C argument, or -1), expected,
found, index, expected_value and found_value. Unset numeric fields return undef.
C kinds select subclasses InvalidInput, NoValue, NullPointer, Panic and
UnknownError. LibraryNotFound reports library lookup failures. throw dies with
this object. No error state is shared between calls.

=cut
