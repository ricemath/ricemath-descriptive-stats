package Math::RiceMath::Stats::Analysis;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Stats::FFI;
use Math::RiceMath::Stats::Error;
use Math::RiceMath::Stats::Groups;

# A C result record of one float type is a run of that type, so it is read as an array.
my %FIELDS = (
    line_fit => [
        qw(slope intercept slope_se intercept_se covariance r_squared residual_sd t_slope p_slope df)
    ],
    origin_fit => [qw(slope slope_se r_squared residual_sd t_slope p_slope df)],
    band       => [qw(estimate conf_lower conf_upper pred_lower pred_upper)],
    summary    => [qw(r_squared residual_sd df)],
    theil_sen  => [qw(slope intercept slope_lower slope_upper)],
);

# Each row: C name, kind of the handler.
my @table = (
    [ anova_one_way                         => 'groups', 1 ],
    [ anova_one_way_from_summary            => 'groups', 1 ],
    [ bartlett                              => 'groups', 1 ],
    [ bartlett_from_summary                 => 'groups', 1 ],
    [ brown_forsythe                        => 'groups', 1 ],
    [ cohen_d                               => 'groups', 1 ],
    [ compare_paired                        => 'groups', 1 ],
    [ compare_two_groups                    => 'groups', 1 ],
    [ describe_sample                       => 'groups', 1 ],
    [ f_test_variances                      => 'groups', 1 ],
    [ fit_work_len                          => 'groups', 1 ],
    [ hedges_g                              => 'groups', 1 ],
    [ kruskal_wallis                        => 'groups', 1 ],
    [ levene                                => 'groups', 1 ],
    [ running_histogram_init                => 'groups', 1 ],
    [ running_histogram_merge               => 'groups', 1 ],
    [ running_histogram_push_array          => 'groups', 1 ],
    [ running_histogram_push_array_skipping => 'groups', 1 ],
    [ running_histogram_quantile_bins       => 'groups', 1 ],
    [ running_sketch_init                   => 'groups', 1 ],
    [ running_sketch_merge                  => 'groups', 1 ],
    [ running_sketch_push_array             => 'groups', 1 ],
    [ running_sketch_push_array_skipping    => 'groups', 1 ],
    [ running_sketch_quantile               => 'groups', 1 ],
    [ t_test_one_sample                     => 'groups', 1 ],
    [ t_test_one_sample_from_summary        => 'groups', 1 ],
    [ t_test_paired                         => 'groups', 1 ],
    [ t_test_two_sample                     => 'groups', 1 ],
    [ t_test_two_sample_from_summary        => 'groups', 1 ],
    [ theil_sen_work_len                    => 'groups', 1 ],

    [ autocorrelation_biased      => 'lagged' ],
    [ autocorrelation_unbiased    => 'lagged' ],
    [ autocovariance_biased       => 'lagged' ],
    [ autocovariance_unbiased     => 'lagged' ],
    [ ljung_box                   => 'ljung' ],
    [ bandwidth_scott             => 'one' ],
    [ bandwidth_silverman         => 'one' ],
    [ bin_width_freedman_diaconis => 'one' ],
    [ bin_width_scott             => 'one' ],
    [ bin_width_sturges           => 'one' ],
    [ kde_gaussian                => 'kde' ],
    [ kde_gaussian_cdf            => 'kde' ],
    [ histogram_counts            => 'counts' ],
    [ histogram_density           => 'density' ],
    [ histogram_equal_counts      => 'equal_counts' ],
    [ histogram_equal_density     => 'equal_density' ],
    [ histogram_weighted          => 'weighted' ],
    [ histogram_weighted_density  => 'weighted_density' ],
    [ linear_fit                  => 'line_fit' ],
    [ linear_fit_origin           => 'origin_fit' ],
    [ linear_fit_weighted         => 'line_fit_weighted' ],
    [ linear_band                 => 'band' ],
    [ poly_fit                    => 'poly_fit' ],
    [ multi_fit                   => 'multi_fit' ],
    [ theil_sen                   => 'theil_sen' ],
);

sub names {
    return map { $_->[2] ? $_->[0] : ( $_->[0], $_->[0] . '_f32' ) } @table;
}

# A copy of an input array and its length; an empty array still gives a valid pointer.
sub slice {
    my ($values) = @_;
    croak 'slice requires an array reference' if ref $values ne 'ARRAY';
    return ( @{$values} ? [ @{$values} ] : [0], scalar @{$values} );
}

# An output array of zeros and its length.
sub zeros {
    my ($count) = @_;
    return ( [ (0) x ( $count || 1 ) ], $count );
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

# Handlers: each gets the C name, the float type and the caller's arguments.
my %handler = (
    groups => sub { return Math::RiceMath::Stats::Groups::call(@_) },
    lagged => sub {
        my ( $c, $t, $data, $lag ) = @_;
        my ( $out, $count ) = zeros( $lag + 1 );
        invoke( $c, [ "$t\[]", 'size_t', 'size_t', "$t\[]", 'size_t' ],
            slice($data), $lag, $out, $count );
        return [ @{$out}[ 0 .. $count - 1 ] ];
    },
    ljung => sub {
        my ( $c, $t, $data, $lag ) = @_;
        my $out = 0;
        invoke( $c, [ "$t\[]", 'size_t', 'size_t', "$t*" ], slice($data), $lag, \$out );
        return $out;
    },
    one => sub {
        my ( $c, $t, $data ) = @_;
        my $out = 0;
        invoke( $c, [ "$t\[]", 'size_t', "$t*" ], slice($data), \$out );
        return $out;
    },
    kde => sub {
        my ( $c, $t, $data, $bandwidth, $at ) = @_;
        my $out = 0;
        invoke( $c, [ "$t\[]", 'size_t', $t, $t, "$t*" ], slice($data), $bandwidth, $at, \$out );
        return $out;
    },
    counts => sub {
        my ( $c, $t, $data, $edges ) = @_;
        my ( $counts, $length ) = zeros( _bins($edges) );
        my $inside = 0;
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 2, 'size_t[]', 'size_t', 'size_t*' ],
            slice($data), slice($edges), $counts, $length, \$inside );
        return { counts => [ @{$counts}[ 0 .. $length - 1 ] ], inside => $inside };
    },
    density => sub {
        my ( $c, $t, $data, $edges ) = @_;
        my ( $counts, $length ) = zeros( _bins($edges) );
        my ($density) = zeros($length);
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 2, 'size_t[]', 'size_t', "$t\[]", 'size_t' ],
            slice($data), slice($edges), $counts, $length, $density, $length );
        return {
            counts  => [ @{$counts}[ 0 .. $length - 1 ] ],
            density => [ @{$density}[ 0 .. $length - 1 ] ]
        };
    },
    equal_counts => sub {
        my ( $c, $t, $data, $lo, $hi, $bins ) = @_;
        my ($counts) = zeros($bins);
        my $inside = 0;
        invoke( $c, [ "$t\[]", 'size_t', $t, $t, 'size_t', 'size_t[]', 'size_t', 'size_t*' ],
            slice($data), $lo, $hi, $bins, $counts, $bins, \$inside );
        return { counts => [ @{$counts}[ 0 .. $bins - 1 ] ], inside => $inside };
    },
    equal_density => sub {
        my ( $c, $t, $data, $lo, $hi, $bins ) = @_;
        my ($counts)  = zeros($bins);
        my ($density) = zeros($bins);
        invoke( $c,
            [ "$t\[]", 'size_t', $t, $t, 'size_t', 'size_t[]', 'size_t', "$t\[]", 'size_t' ],
            slice($data), $lo, $hi, $bins, $counts, $bins, $density, $bins );
        return {
            counts  => [ @{$counts}[ 0 .. $bins - 1 ] ],
            density => [ @{$density}[ 0 .. $bins - 1 ] ]
        };
    },
    weighted => sub {
        my ( $c, $t, $data, $weights, $edges ) = @_;
        my ( $sums, $length ) = zeros( _bins($edges) );
        my $total = 0;
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 3, "$t\[]", 'size_t', "$t*" ],
            slice($data), slice($weights), slice($edges), $sums, $length, \$total );
        return { sums => [ @{$sums}[ 0 .. $length - 1 ] ], total => $total };
    },
    weighted_density => sub {
        my ( $c, $t, $data, $weights, $edges ) = @_;
        my ( $density, $length ) = zeros( _bins($edges) );
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 4 ],
            slice($data), slice($weights), slice($edges), $density, $length );
        return [ @{$density}[ 0 .. $length - 1 ] ];
    },
    line_fit          => sub { return _pair( @_, 'line_fit' ) },
    origin_fit        => sub { return _pair( @_, 'origin_fit' ) },
    line_fit_weighted => sub {
        my ( $c, $t, $x, $y, $weights ) = @_;
        my ($out) = zeros( scalar @{ $FIELDS{line_fit} } );
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 3, "$t\[]" ],
            slice($x), slice($y), slice($weights), $out );
        return record_of( 'line_fit', $out );
    },
    band => sub {
        my ( $c, $t, $x, $y, $at, $level ) = @_;
        my ($out) = zeros( scalar @{ $FIELDS{band} } );
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 2, $t, $t, "$t\[]" ],
            slice($x), slice($y), $at, $level, $out );
        return record_of( 'band', $out );
    },
    poly_fit => sub {
        my ( $c, $t, $x, $y, $degree, $center ) = @_;
        return _fitted(
            $c, $t,
            {   types  => [ ( "$t\[]", 'size_t' ) x 2, 'size_t', $t ],
                inputs => [ slice($x), slice($y), $degree, $center ],
                p      => $degree + 1,
                n      => scalar @{$x},
            }
        );
    },
    multi_fit => sub {
        my ( $c, $t, $design, $y ) = @_;
        croak 'design requires an array reference of rows' if ref $design ne 'ARRAY';
        my $columns = @{$design} ? scalar @{ $design->[0] } : 0;
        return _fitted(
            $c, $t,
            {   types  => [ "$t\[]", 'size_t', 'size_t', "$t\[]", 'size_t' ],
                inputs => [ slice( [ map { @{$_} } @{$design} ] ), $columns, slice($y) ],
                p      => $columns,
                n      => scalar @{$y},
            }
        );
    },
    theil_sen => sub {
        my ( $c, $t, $x, $y, $level ) = @_;
        my $n = @{$x};
        my ( $work, $length ) = zeros( $n * ( $n - 1 ) / 2 > $n ? $n * ( $n - 1 ) / 2 : $n );
        my ($out) = zeros( scalar @{ $FIELDS{theil_sen} } );
        invoke( $c, [ ( "$t\[]", 'size_t' ) x 2, $t, "$t\[]", 'size_t', "$t\[]" ],
            slice($x), slice($y), $level, $work, $length, $out );
        return record_of( 'theil_sen', $out );
    },
);

sub _bins {
    my ($edges) = @_;
    croak 'edges requires an array reference' if ref $edges ne 'ARRAY';
    return @{$edges} > 1 ? @{$edges} - 1 : 0;
}

sub _pair {
    my ( $c, $t, $x, $y, $kind ) = @_;
    my ($out) = zeros( scalar @{ $FIELDS{$kind} } );
    invoke( $c, [ ( "$t\[]", 'size_t' ) x 2, "$t\[]" ], slice($x), slice($y), $out );
    return record_of( $kind, $out );
}

# Polynomial and multiple fits take caller-sized work, coefficient and error buffers.
sub _fitted {
    my ( $c, $t, $spec )           = @_;
    my ( $types, $inputs, $p, $n ) = @{$spec}{qw(types inputs p n)};
    my ( $work, $work_len )        = zeros( $n * $p + $n + 3 * $p );
    my ( $coef, $se )              = ( [ (0) x ( $p || 1 ) ], [ (0) x ( $p || 1 ) ] );
    my ($out) = zeros( scalar @{ $FIELDS{summary} } );
    invoke( $c, [ @{$types}, ( "$t\[]", 'size_t' ) x 3, "$t\[]" ],
        @{$inputs}, $work, $work_len, $coef, $p, $se, $p, $out );
    my $summary = record_of( 'summary', $out );
    return { coef => [ @{$coef}[ 0 .. $p - 1 ] ], se => [ @{$se}[ 0 .. $p - 1 ] ], %{$summary} };
}

for my $row (@table) {
    my ( $name, $kind ) = @{$row};
    for my $single ( $row->[2] ? (0) : ( 0, 1 ) ) {
        my $public = $name . ( $single ? '_f32' : '' );
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven public functions.
        *{$public} = sub {
            return $handler{$kind}->( 'rm_stats_' . $public, $single ? 'float' : 'double', @_ );
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Stats::Analysis - Internal autocorrelation, histogram and regression bindings

=cut
