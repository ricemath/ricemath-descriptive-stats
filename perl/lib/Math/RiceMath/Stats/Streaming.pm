package Math::RiceMath::Stats::Streaming;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Stats::FFI;
use Math::RiceMath::Stats::Error;

our $VERSION = 'v0.1.2';

# Argument codes: x one value, xx two values, a array, aa two arrays, b bias code, o other state.
# Result codes: u unsigned count, r real number, empty for none.
my %classes = (
    RunningMoments => [
        'running_moments',
        undef,
        [   [ push                => 'x', q{} ],
            [ push_array          => 'a', q{} ],
            [ merge               => 'o', q{} ],
            [ count               => q{}, 'u' ],
            [ mean                => q{}, 'r' ],
            [ variance            => q{}, 'r' ],
            [ variance_population => q{}, 'r' ],
            [ standard_deviation  => q{}, 'r' ],
            [ standard_error      => q{}, 'r' ],
            [ min                 => q{}, 'r' ],
            [ max                 => q{}, 'r' ],
            [ skewness            => 'b', 'r' ],
            [ kurtosis            => 'b', 'r' ],
        ]
    ],
    RunningWeighted => [
        'running_weighted',
        undef,
        [   [ push           => 'xx', q{} ],
            [ push_array     => 'aa', q{} ],
            [ merge          => 'o',  q{} ],
            [ count          => q{},  'u' ],
            [ sum_of_weights => q{},  'r' ],
            [ mean           => q{},  'r' ],
            [ variance       => q{},  'r' ],
        ]
    ],
    RunningCovariance => [
        'running_covariance',
        undef,
        [   [ push        => 'xx', q{} ],
            [ push_array  => 'aa', q{} ],
            [ merge       => 'o',  q{} ],
            [ count       => q{},  'u' ],
            [ covariance  => q{},  'r' ],
            [ correlation => q{},  'r' ],
            [ slope       => q{},  'r' ],
            [ intercept   => q{},  'r' ],
        ]
    ],
    ExponentialMoments => [
        'exponential_moments',
        'x',
        [   [ push               => 'x', q{} ],
            [ push_array         => 'a', q{} ],
            [ count              => q{}, 'u' ],
            [ mean               => q{}, 'r' ],
            [ variance           => q{}, 'r' ],
            [ standard_deviation => q{}, 'r' ],
        ]
    ],
);

sub _types {
    my ( $code, $type ) = @_;
    my %map = (
        x  => [$type],
        xx => [ $type,       $type ],
        a  => [ "$type\[\]", 'size_t' ],
        aa => [ "$type\[\]", 'size_t', "$type\[\]", 'size_t' ],
        b  => ['sint32'],
        o  => ['uint64[8]'],
    );
    return @{ $map{$code} // [] };
}

sub _arguments {
    my ( $code, $values ) = @_;
    my %count = ( x => 1, xx => 2, a => 1, aa => 2, b => 1, o => 1 );
    croak 'Wrong argument count'   if @{$values} != ( $count{$code} // 0 );
    return @{$values}              if $code =~ /\A(?:x|xx|b)\z/xms;
    return ( $values->[0]{state} ) if $code eq 'o';
    my @args;
    for my $value ( @{$values} ) {
        croak 'array reference required' if ref $value ne 'ARRAY';
        push @args, ( @{$value} ? [ @{$value} ] : [0] ), scalar @{$value};
    }
    return @args;
}

sub _define {
    my ( $name, $code ) = @_;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public methods.
    *{$name} = $code;
    return;
}

sub _install {
    my ( $class, $single ) = @_;
    my ( $prefix, $init_code, $methods ) = @{ $classes{$class} };
    my $type   = $single ? 'float' : 'double';
    my $suffix = $single ? '_f32'  : q{};
    my $full   = "Math::RiceMath::Stats::$class" . ( $single ? 'F32' : q{} );
    my $detail = 'record(Math::RiceMath::Stats::FFI::Detail)*';
    my %native;
    my $init;
    _define(
        "${full}::new",
        sub {
            my ( $invocant, @args ) = @_;
            $init
                //= Math::RiceMath::Stats::FFI::library()
                ->function( "rm_stats_${prefix}_init$suffix" =>
                    [ 'uint64[8]', _types( $init_code // q{}, $type ), $detail ] => 'sint32' );
            my $self  = bless { state => [ (0) x 8 ] }, ref $invocant || $invocant;
            my $error = Math::RiceMath::Stats::FFI::Detail->new;
            my $status
                = $init->call( $self->{state}, _arguments( $init_code // q{}, \@args ), $error );
            Math::RiceMath::Stats::Error->new( $status, $error )->throw if $status;
            return $self;
        }
    );
    for my $row ( @{$methods} ) {
        my ( $name, $code, $result ) = @{$row};
        my $result_type = $result eq 'u' ? 'uint64*' : $result eq 'r' ? "$type*" : ();
        _define(
            "${full}::$name",
            sub {
                my ( $self, @args ) = @_;
                $native{$name} //= Math::RiceMath::Stats::FFI::library()->function(
                    "rm_stats_${prefix}_$name$suffix" => [
                        'uint64[8]',                     _types( $code, $type ),
                        ( $result ? $result_type : () ), $detail
                    ] => 'sint32'
                );
                my $out    = 0;
                my $error  = Math::RiceMath::Stats::FFI::Detail->new;
                my $status = $native{$name}->call(
                    $self->{state},
                    _arguments( $code, \@args ),
                    ( $result ? \$out : () ), $error
                );
                Math::RiceMath::Stats::Error->new( $status, $error )->throw if $status;
                return $result ? $out : $self;
            }
        );
    }
    return;
}

sub import_all {
    for my $class ( sort keys %classes ) {
        _install( $class, $_ ) for 0, 1;
    }
    return;
}

sub class_names {
    return map { ( $_, $_ . 'F32' ) } sort keys %classes;
}

import_all();
1;
__END__

=head1 NAME

Math::RiceMath::Stats::Streaming - Running statistics for values that arrive one at a time

=head1 SYNOPSIS

    my $m = Math::RiceMath::Stats::RunningMoments->new;
    $m->push_array( [ 1, 2, 3, 4 ] );
    my $mean = $m->mean;    # 2.5

=head1 DESCRIPTION

Classes C<RunningMoments>, C<RunningWeighted>, C<RunningCovariance> and C<ExponentialMoments>
in the package C<Math::RiceMath::Stats>, each with an C<F32> twin for C<float>. C<new> starts the
state (C<ExponentialMoments> takes the smoothing factor). The methods C<push>, C<push_array> and
C<merge> return the object; the getters return the result. A bad value dies with a
C<Math::RiceMath::Stats::Error> object.

=cut
