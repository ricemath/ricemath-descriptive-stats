package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Spec;
use FindBin qw($RealBin);

plan skip_all => 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };
require Math::RiceMath::Stats;
my $data = File::Spec->catdir( $RealBin, '..', '..', 'tests', 'data' );
plan skip_all => 'repository reference data required'
    if !-f File::Spec->catfile( $data, 'histogram.tsv' );

sub rows {
    my ($name) = @_;
    open my $file, '<', File::Spec->catfile( $data, $name ) or croak "Cannot open $name: $!";
    my @rows = map { [ split /\t/xms, $_, -1 ] } grep { !/\A\#/xms } map { chomp; $_ } <$file>;
    close $file or croak "Cannot close $name: $!";
    return @rows;
}

sub list { my ($text) = @_; return $text eq q{-} ? [] : [ split /,/xms, $text ]; }

sub options {
    my ($text) = @_;
    return $text eq q{-} ? {} : { map { split /=/xms, $_, 2 } split /;/xms, $text };
}

sub close_to {
    my ( $got, $want, $rel, $what ) = @_;
    is( scalar @{$got}, scalar @{$want}, "$what: length" );
    for my $i ( 0 .. $#{$want} ) {
        ok( abs( $got->[$i] - $want->[$i] )
                <= $rel * ( abs( $want->[$i] ) > 1 ? abs $want->[$i] : 1 ),
            "$what: value $i"
        ) or diag("got $got->[$i], want $want->[$i]");
    }
    return;
}

my %call = (
    histogram_counts => sub {
        my ( $v, $o ) = @_;
        my $r = Math::RiceMath::Stats::histogram_counts( $v, list( $o->{edges} ) );
        return [ @{ $r->{counts} }, $r->{inside} ];
    },
    histogram_density => sub {
        my ( $v, $o ) = @_;
        return Math::RiceMath::Stats::histogram_density( $v, list( $o->{edges} ) )->{density};
    },
    histogram_equal_counts => sub {
        my ( $v, $o ) = @_;
        my $r = Math::RiceMath::Stats::histogram_equal_counts( $v, @{$o}{qw(lo hi bins)} );
        return [ @{ $r->{counts} }, $r->{inside} ];
    },
    histogram_equal_density => sub {
        my ( $v, $o ) = @_;
        return Math::RiceMath::Stats::histogram_equal_density( $v, @{$o}{qw(lo hi bins)} )
            ->{density};
    },
    histogram_weighted => sub {
        my ( $v, $o ) = @_;
        my $r = Math::RiceMath::Stats::histogram_weighted(
            $v,
            list( $o->{weights} ),
            list( $o->{edges} )
        );
        return [ @{ $r->{sums} }, $r->{total} ];
    },
    histogram_weighted_density => sub {
        my ( $v, $o ) = @_;
        return Math::RiceMath::Stats::histogram_weighted_density(
            $v,
            list( $o->{weights} ),
            list( $o->{edges} )
        );
    },
    kde_gaussian => sub {
        my ( $v, $o ) = @_;
        return [ Math::RiceMath::Stats::kde_gaussian( $v, @{$o}{qw(bandwidth at)} ) ];
    },
    kde_gaussian_cdf => sub {
        my ( $v, $o ) = @_;
        return [ Math::RiceMath::Stats::kde_gaussian_cdf( $v, @{$o}{qw(bandwidth at)} ) ];
    },
);
for my $name (
    qw(bandwidth_scott bandwidth_silverman bin_width_freedman_diaconis bin_width_scott bin_width_sturges)
    )
{
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Look up a public function by name.
    my $function = \&{"Math::RiceMath::Stats::$name"};
    $call{$name} = sub { my ($v) = @_; return [ $function->($v) ]; };
}

my %seen;
for my $row ( rows('histogram.tsv') ) {
    my ( $name, $values, $aux, $expected ) = @{$row};
    next if $expected =~ /\A(?:Invalid|NoValue)/xms;
    close_to( $call{$name}->( list($values), options($aux) ), list($expected), 1e-12, $name );
    $seen{$name}++;
}
is( scalar keys %seen,
    13, 'Given histogram.tsv, every histogram, width, bandwidth and kde function was replayed' );

for my $row ( rows('autocorr.tsv') ) {
    my ( $name, $values, $aux, $expected ) = @{$row};
    next if $expected =~ /\A(?:Invalid|NoValue)/xms;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Look up a public function by name.
    my $got = &{"Math::RiceMath::Stats::$name"}( list($values), options($aux)->{max_lag} );
    close_to( ref $got ? $got : [$got], list($expected), 1e-12, $name );
    $seen{$name}++;
}

my $eps = 2**-52;

sub fields {
    my ( $name, $x, $y, $aux ) = @_;
    my @p = split /[,|]/xms, $aux;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Look up a public function by name.
    my $function = \&{"Math::RiceMath::Stats::$name"};
    my $got
        = $name eq 'linear_fit_weighted' ? $function->( $x, $y, list($aux) )
        : $name eq 'linear_band'         ? $function->( $x, $y, @p[ 0, 1 ] )
        : $name eq 'poly_fit'            ? $function->( $x, $y, @p[ 0, 1 ] )
        : $name eq 'theil_sen'           ? $function->( $x, $y, $p[0] )
        : $name eq 'multi_fit'           ? $function->( _design($aux), $y )
        :                                  $function->( $x, $y );
    my %out = %{$got};
    for my $i ( 0 .. $#{ $out{coef} // [] } ) {
        @out{ "c$i", "se$i" } = ( $out{coef}[$i], $out{se}[$i] );
    }
    return \%out;
}

sub _design {
    my ($aux) = @_;
    my ( $columns, $flat ) = split /[|]/xms, $aux;
    return [] if !$columns;
    my @flat = @{ list($flat) };
    my @rows;
    push @rows, [ splice @flat, 0, $columns ] while @flat;
    return \@rows;
}

my $fits = 0;
for my $row ( rows('regression.tsv') ) {
    my ( $name, $x, $y, $aux, $error, $outputs ) = @{$row};
    next if $name =~ /_work_len\z/xms;
    if ( $error ne q{-} ) {
        my $class  = $error =~ /\AInvalid/xms ? 'InvalidInput' : 'NoValue';
        my $caught = dies { fields( $name, list($x), list($y), $aux ) };
        isa_ok( $caught, ["Math::RiceMath::Stats::Error::$class"], "$name raises $class" );
        $fits++;
        next;
    }
    my $got = fields( $name, list($x), list($y), $aux );
    for my $item ( split /;/xms, $outputs ) {
        my ( $key, $want, $scale, $k ) = split /:/xms, $item;
        ok( abs( $got->{$key} - $want ) <= $k * $eps * $scale, "$name $key" )
            or diag("got $got->{$key}, want $want");
    }
    $fits++;
}
ok( $fits > 40, 'Given regression.tsv, the fit rows were replayed' );

# Invalid input: a negative bandwidth is rejected and the f32 twin accepts the same data.
isa_ok(
    dies { Math::RiceMath::Stats::kde_gaussian( [ 1, 2 ], -1, 0 ) },
    ['Math::RiceMath::Stats::Error::InvalidInput'],
    'Given a negative bandwidth, kde_gaussian throws InvalidInput'
);
is( Math::RiceMath::Stats::bin_width_sturges_f32( [ 1, 2, 3, 4 ] ) > 0,
    1, 'Given four values, the f32 twin gives a width' );
done_testing;

1;
