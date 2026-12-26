package Math::RiceMath::Stats::Ratio;    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Stats::FFI;
use Math::RiceMath::Stats::Error;
require Math::RiceMath::Stats::Samples;

# The C result record: seven numbers and a kind code.
package Math::RiceMath::Stats::Ratio::Rec {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(
        qw(double ratio double df double t_quantile double lower double upper double up_to double from sint32 kind)
    );
}

package Math::RiceMath::Stats::Ratio::RecF32 {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(
        qw(float ratio float df float t_quantile float lower float upper float up_to float from sint32 kind)
    );
}

package Math::RiceMath::Stats::Ratio;             ## no critic (Modules::ProhibitMultiplePackages) -- Back to the module package.

my @KINDS  = qw(bounded outside at_most at_least unlimited);
my @LIMITS = qw(lower upper up_to from);

my @table = (
    [ ratio_of_means              => 'rm_stats_ratio_of_means',              'raw' ],
    [ ratio_of_means_from_summary => 'rm_stats_ratio_of_means_from_summary', 'summary' ],
    [ ratio_of_means_paired       => 'rm_stats_ratio_of_means_paired',       'paired' ],
);

sub names {
    return map { ( $_->[0], $_->[0] . '_f32' ) } @table;
}

# A limit that does not exist is NaN in C and undef here; it is never a number.
sub absent {
    my ($value) = @_;
    return ( $value != $value ) ? undef : $value;    ## no critic (ValuesAndExpressions::ProhibitMixedBooleanOperators) -- NaN is the only value not equal to itself.
}

sub result_of {
    my ($rec) = @_;
    my $kind = $rec->kind;
    croak "unknown ratio kind $kind" if $kind < 0 || $kind > $#KINDS;
    my %out = ( map { $_ => $rec->$_ } qw(ratio df t_quantile) );
    $out{$_} = absent( $rec->$_ ) for @LIMITS;
    $out{kind} = $KINDS[$kind];
    return \%out;
}

sub call_c {
    my ( $cname, $single, $types, @args ) = @_;
    my $class
        = $single ? 'Math::RiceMath::Stats::Ratio::RecF32' : 'Math::RiceMath::Stats::Ratio::Rec';
    my $rec = $class->new;
    Math::RiceMath::Stats::Samples::invoke(
        $cname . ( $single ? '_f32' : '' ),
        [ @{$types}, "record($class)*" ],
        @args, $rec
    );
    return result_of($rec);
}

sub install {
    for my $row (@table) {
        my ( $public, $cname, $form ) = @{$row};
        for my $single ( 0, 1 ) {
            my $t = $single ? 'float' : 'double';
            my $code;
            if ( $form eq 'raw' ) {
                $code = sub {
                    my ( $x, $y, $variances, $confidence ) = @_;
                    my ( $xs, $xn ) = Math::RiceMath::Stats::Samples::slice($x);
                    my ( $ys, $yn ) = Math::RiceMath::Stats::Samples::slice($y);
                    return call_c( $cname, $single,
                        [ "$t\[]", 'size_t', "$t\[]", 'size_t', 'sint32', $t ],
                        $xs, $xn, $ys, $yn, $variances, $confidence );
                };
            }
            elsif ( $form eq 'paired' ) {
                $code = sub {
                    my ( $x, $y, $confidence ) = @_;
                    my ( $xs, $xn ) = Math::RiceMath::Stats::Samples::slice($x);
                    my ( $ys, $yn ) = Math::RiceMath::Stats::Samples::slice($y);
                    return call_c( $cname, $single, [ "$t\[]", 'size_t', "$t\[]", 'size_t', $t ],
                        $xs, $xn, $ys, $yn, $confidence );
                };
            }
            else {
                $code = sub {
                    my ( $m1, $s1, $n1, $m2, $s2, $n2, $variances, $confidence ) = @_;
                    return call_c( $cname, $single,
                        [ $t, $t, 'size_t', $t, $t, 'size_t', 'sint32', $t ],
                        $m1, $s1, $n1, $m2, $s2, $n2, $variances, $confidence );
                };
            }
            no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public functions.
            *{ __PACKAGE__ . '::' . $public . ( $single ? '_f32' : '' ) } = $code;
        }
    }
    return;
}
install();

1;
__END__
=head1 NAME

Math::RiceMath::Stats::Ratio - Internal ratio-of-means bindings

=cut
