package Math::RiceMath::Stats::Samples;    ## no critic (Modules::ProhibitMultiplePackages) -- Back to the module package.
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Stats::FFI;
use Math::RiceMath::Stats::Error;

# A C result record of one float type is a run of that type, so it is read as an array.
# The two records with a leading count or a trailing flag have their own layouts.
package Math::RiceMath::Stats::Samples::Km {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(size_t steps double below_first double below_first_variance));
}

package Math::RiceMath::Stats::Samples::KmF32 {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(size_t steps float below_first float below_first_variance));
}

package Math::RiceMath::Stats::Samples::KmMean {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(double mean double variance sint32 restricted));
}

package Math::RiceMath::Stats::Samples::KmMeanF32 {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(float mean float variance sint32 restricted));
}

package Math::RiceMath::Stats::Samples;                ## no critic (Modules::ProhibitMultiplePackages) -- Back to the module package.

my %FIELDS = (
    test     => [qw(statistic p_value)],
    ad_k     => [qw(statistic mean variance p_value)],
    interval => [qw(lower upper)],
    logrank  => [qw(score variance statistic p_value)],
    kendall  => [qw(tau score variance statistic p_value)],
);

# Each row: name, kind of the handler.
my @table = (
    [ kolmogorov_sf               => 'scalar' ],
    [ kuiper_sf                   => 'scalar' ],
    [ kolmogorov_exact_sf         => 'exact' ],
    [ anderson_darling_sf         => 'ad_sf' ],
    [ anderson_darling_sf_at      => 'ad_sf_at' ],
    [ ks_one_sample               => 'ks_one' ],
    [ kuiper_one_sample           => 'cdf' ],
    [ anderson_darling_one_sample => 'cdf' ],
    [ ks_two_sample               => 'ks_two' ],
    [ kuiper_two_sample           => 'kuiper_two' ],
    [ anderson_darling_k_sample   => 'ad_k' ],
    [ kaplan_meier                => 'km' ],
    [ kaplan_meier_at             => 'km_at' ],
    [ kaplan_meier_quantile       => 'km_at' ],
    [ kaplan_meier_mean           => 'km_mean' ],
    [ kaplan_meier_interval       => 'km_interval' ],
    [ logrank_test                => 'logrank' ],
    [ generalized_kendall         => 'kendall' ],
);

sub names {
    return map { ( $_->[0], $_->[0] . '_f32' ) } @table;
}

# A copy of an input array and its length; an empty array still gives a valid pointer.
sub slice {
    my ($values) = @_;
    croak 'slice requires an array reference' if ref $values ne 'ARRAY';
    return ( @{$values} ? [ @{$values} ] : [0], scalar @{$values} );
}

# A copy of a flag array (uint8) and no length: the sample length comes before it.
sub flags {
    my ($values) = @_;
    croak 'flags requires an array reference' if ref $values ne 'ARRAY';
    return @{$values} ? [ @{$values} ] : [0];
}

sub zeros {
    my ($count) = @_;
    return ( [ (0) x ( $count || 1 ) ], $count );
}

sub work_len {
    my ($n) = @_;
    my $native = Math::RiceMath::Stats::FFI::library()
        ->function( rm_stats_ks_one_sample_work_len => ['size_t'] => 'size_t' );
    return $native->call($n);
}

# Calls the C function; a nonzero status throws the package error.
sub invoke {
    my ( $cname, $types, @args ) = @_;
    my $native
        = Math::RiceMath::Stats::FFI::library()
        ->function(
        $cname => [ @{$types}, 'record(Math::RiceMath::Stats::FFI::Detail)*' ] => 'sint32' );
    my $detail = Math::RiceMath::Stats::FFI::Detail->new;
    my $status = $native->call( @args, $detail );
    Math::RiceMath::Stats::Error->new( $status, $detail )->throw if $status;
    return;
}

sub record_of {
    my ( $kind, $values ) = @_;
    my @names = @{ $FIELDS{$kind} };
    return { map { $names[$_] => $values->[$_] } 0 .. $#names };
}

# Runs a function whose last C argument is a run of floats for `kind`.
sub with_record {
    my ( $c, $t, $kind, $types, @args ) = @_;
    my ($out) = zeros( scalar @{ $FIELDS{$kind} } );
    invoke( $c, [ @{$types}, "$t\[]" ], @args, $out );
    return record_of( $kind, $out );
}

sub with_scalar {
    my ( $c, $t, $types, @args ) = @_;
    my $out = 0;
    invoke( $c, [ @{$types}, "$t*" ], @args, \$out );
    return $out;
}

sub pair_types { my ($t) = @_; return ( ( "$t\[]", 'size_t' ) x 2 ); }

# Sample with limits: values, length and flags.
sub censored_types { my ($t) = @_; return ( "$t\[]", 'size_t', 'uint8[]' ); }

sub censored {
    my ( $values, $detected ) = @_;
    my ( $copy,   $n )        = slice($values);
    return ( $copy, $n, flags($detected) );
}

# Index buffer of `n` entries for the C `order` argument.
sub order_args { my ($n) = @_; return zeros($n); }

my %handler = (
    scalar => sub { my ( $c, $t, $x ) = @_; return with_scalar( $c, $t, [$t], $x ); },
    exact  => sub {
        my ( $c, $t, $n, $d ) = @_;
        my ( $s, $len ) = zeros( work_len($n) );
        return with_scalar( $c, $t, [ 'size_t', $t, "$t\[]", 'size_t' ], $n, $d, $s, $len );
    },
    ad_sf => sub {
        my ( $c, $t, $x, $copies ) = @_;
        return with_scalar( $c, $t, [ $t, 'size_t' ], $x, $copies );
    },
    ad_sf_at => sub {
        my ( $c, $t, $x, $copies, $at ) = @_;
        return with_scalar( $c, $t, [ $t, 'size_t', $t ], $x, $copies, $at );
    },
    cdf => sub {
        my ( $c, $t, $cdf ) = @_;
        return with_record( $c, $t, 'test', [ "$t\[]", 'size_t' ], slice($cdf) );
    },
    ks_one => sub {
        my ( $c, $t, $cdf, $method ) = @_;
        my ( $s, $len ) = zeros( work_len( scalar @{$cdf} ) );
        return with_record( $c, $t, 'test', [ "$t\[]", 'size_t', 'sint32', "$t\[]", 'size_t' ],
            slice($cdf), $method, $s, $len );
    },
    ks_two => sub {
        my ( $c, $t, $x, $y, $method ) = @_;
        my ( $s, $len ) = zeros( @{$x} + 2 * @{$y} + 1 );
        return with_record( $c, $t, 'test', [ pair_types($t), 'sint32', "$t\[]", 'size_t' ],
            slice($x), slice($y), $method, $s, $len );
    },
    kuiper_two => sub {
        my ( $c, $t, $x, $y ) = @_;
        my ( $s, $len ) = zeros( @{$x} + @{$y} );
        return with_record( $c, $t, 'test', [ pair_types($t), "$t\[]", 'size_t' ],
            slice($x), slice($y), $s, $len );
    },
    ad_k => sub {
        my ( $c, $t, $data, $sizes ) = @_;
        croak 'sizes requires an array reference' if ref $sizes ne 'ARRAY';
        my ( $s, $len ) = zeros( 2 * @{$data} );
        return with_record( $c, $t, 'ad_k',
            [ "$t\[]", 'size_t', 'size_t[]', 'size_t', "$t\[]", 'size_t' ],
            slice($data), slice($sizes), $s, $len );
    },
    km => sub {
        my ( $c, $t, $values, $detected, $censoring ) = @_;
        my $n = @{$values};
        my ( $order, $olen ) = order_args($n);
        my @outs   = map { [ (0) x ( $n || 1 ) ] } 1 .. 3;
        my $class  = 'Math::RiceMath::Stats::Samples::Km' . ( $t eq 'float' ? 'F32' : q{} );
        my $result = $class->new;
        invoke(
            $c,
            [   censored_types($t), 'sint32', 'size_t[]', 'size_t',
                ("$t\[]") x 3,      'size_t', "record($class)*"
            ],
            censored( $values, $detected ),
            $censoring,
            $order, $olen, @outs, $n, $result
        );
        my $steps = $result->steps;
        my ( $v, $f, $w ) = map { [ @{$_}[ 0 .. $steps - 1 ] ] } @outs;
        return {
            values               => $v,
            cdf                  => $f,
            variance             => $w,
            below_first          => $result->below_first,
            below_first_variance => $result->below_first_variance,
        };
    },
    km_at => sub {
        my ( $c, $t, $at, $values, $cdf, $below ) = @_;
        croak 'steps requires equal array references' if @{$values} != @{$cdf};
        my ( $v, $n ) = slice($values);
        return with_scalar(
            $c,  $t, [ $t, "$t\[]", "$t\[]", 'size_t', $t ],
            $at, $v, ( slice($cdf) )[0],
            $n,  $below
        );
    },
    km_mean => sub {
        my ( $c, $t, $values, $detected, $censoring ) = @_;
        my ( $order, $olen ) = order_args( scalar @{$values} );
        my $class  = 'Math::RiceMath::Stats::Samples::KmMean' . ( $t eq 'float' ? 'F32' : q{} );
        my $result = $class->new;
        invoke(
            $c,
            [ censored_types($t), 'sint32', 'size_t[]', 'size_t', "record($class)*" ],
            censored( $values, $detected ),
            $censoring, $order, $olen, $result
        );
        return {
            mean       => $result->mean,
            variance   => $result->variance,
            restricted => $result->restricted ? 1 : 0,
        };
    },
    km_interval => sub {
        my ( $c, $t, $cdf, $variance, $censoring, $level ) = @_;
        return with_record( $c, $t, 'interval', [ $t, $t, 'sint32', $t ],
            $cdf, $variance, $censoring, $level );
    },
    logrank => sub {
        my ( $c, $t, $x, $xd, $y, $yd, $censoring, $weight, $alternative ) = @_;
        my ( $order, $olen ) = order_args( @{$x} + @{$y} );
        return with_record(
            $c, $t,
            'logrank',
            [   censored_types($t), censored_types($t), 'sint32', 'sint32',
                'sint32',           'size_t[]',         'size_t'
            ],
            censored( $x, $xd ),
            censored( $y, $yd ),
            $censoring,
            $weight,
            $alternative,
            $order, $olen
        );
    },
    kendall => sub {
        my ( $c, $t, $x, $xd, $xc, $y, $yd, $yc, $alternative ) = @_;
        return with_record(
            $c, $t, 'kendall',
            [ censored_types($t), 'sint32', censored_types($t), 'sint32', 'sint32' ],
            censored( $x, $xd ),
            $xc, censored( $y, $yd ),
            $yc, $alternative
        );
    },
);

for my $row (@table) {
    my ( $name, $kind ) = @{$row};
    for my $single ( 0, 1 ) {
        my $public = $name . ( $single ? '_f32' : q{} );
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public functions.
        *{$public} = sub {
            return $handler{$kind}->( 'rm_stats_' . $public, $single ? 'float' : 'double', @_ );
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Stats::Samples - Internal sample-test and data-with-limits bindings

=cut
