package Math::RiceMath::Stats::Counts;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::Stats::FFI;
use Math::RiceMath::Stats::Error;

package Math::RiceMath::Stats::Counts::Categorical {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(double statistic double df double p_value double min_expected));
}

package Math::RiceMath::Stats::Counts::CategoricalF32 {    ## no critic (Modules::ProhibitMultiplePackages) -- ABI records belong to the internal loader.
    use FFI::Platypus::Record;
    record_layout_1(qw(float statistic float df float p_value float min_expected));
}

our $VERSION = 'v0.1.2';

my %METHOD = (
    bonferroni   => 0,
    sidak        => 1,
    holm         => 2,
    'holm-sidak' => 3,
    holm_sidak   => 3,
    hochberg     => 4,
    bh           => 5,
    by           => 6,
);

# Public names; each has a plain form and an _f32 form.
my @NAMES = qw(
    chi_square_gof chi_square_gof_uniform chi_square_independence g_test_gof g_test_independence
    expected_counts cramers_v phi_coefficient mcnemar p_adjust reject
);

sub names {
    return map { ( $_, $_ . '_f32' ) } @NAMES;
}

sub method_code {
    my ($method) = @_;
    croak 'method is required' if !defined $method || ref $method;
    my $code = $METHOD{ lc $method };
    croak "unknown method '$method'" if !defined $code;
    return $code;
}

sub table_of {
    my ($table) = @_;
    croak 'table requires an array reference of rows' if ref $table ne 'ARRAY' || !@{$table};
    my $cols = ref $table->[0] eq 'ARRAY' ? scalar @{ $table->[0] } : 0;
    croak 'table requires rows of one length' if !$cols;
    for my $row ( @{$table} ) {
        croak 'table requires rows of one length' if ref $row ne 'ARRAY' || @{$row} != $cols;
    }
    return ( [ map { @{$_} } @{$table} ], scalar @{$table}, $cols );
}

sub list_of {
    my ($list) = @_;
    croak 'a list requires an array reference' if ref $list ne 'ARRAY';
    return ( @{$list} ? [ @{$list} ] : [0], scalar @{$list} );
}

my %bound;

sub native {
    my ( $cname, @types ) = @_;
    return $bound{$cname}
        //= Math::RiceMath::Stats::FFI::library()
        ->function(
        $cname => [ @types, 'record(Math::RiceMath::Stats::FFI::Detail)*' ] => 'sint32' );
}

# Run one C call. $shape is 'cat', 'test', 'scalar' or 'none'.
sub run {
    my ( $cname, $single, $shape, $types, $args ) = @_;
    my $type = $single ? 'float' : 'double';
    my $sfx  = $single ? '_f32'  : q{};
    my $class
        = $shape eq 'cat' ? 'Math::RiceMath::Stats::Counts::Categorical' . ( $single ? 'F32' : q{} )
        : $shape eq 'test' ? 'Math::RiceMath::Stats::FFI::Test' . ( $single ? 'F32' : q{} )
        :                    q{};
    my @types = map { $_ eq 'T[]' ? "$type\[]" : $_ eq 'T' ? $type : $_ } @{$types};
    push @types, $class ? "record($class)*" : $shape eq 'scalar' ? "$type*" : ();
    my $fn     = native( $cname . $sfx, @types );
    my $detail = Math::RiceMath::Stats::FFI::Detail->new;
    my $result = $class ? $class->new : 0;
    my @out    = $class ? ($result)   : $shape eq 'scalar' ? ( \$result ) : ();
    my $status = $fn->call( @{$args}, @out, $detail );
    Math::RiceMath::Stats::Error->new( $status, $detail )->throw if $status;
    return $shape eq 'scalar'
        ? $result
        : $class ? { map { $_ => $result->$_() }
            $shape eq 'cat' ? qw(statistic df p_value min_expected) : qw(statistic p_value) }
        : undef;
}

sub gof {
    my ( $cname, $single, $observed, $expected, $parameters ) = @_;
    return run(
        $cname, $single, 'cat',
        [ 'uint64[]', 'size_t', 'T[]', 'size_t', 'size_t' ],
        [ list_of($observed), list_of($expected), $parameters // 0 ]
    );
}

sub independence {
    my ( $cname, $single, $table, @flag ) = @_;
    my ( $flat, $rows, $cols ) = table_of($table);
    return run(
        $cname, $single, 'cat',
        [ 'uint64[]', 'size_t', 'size_t', @flag ? 'sint32' : () ],
        [ $flat,      $rows,    $cols,    map { $_ ? 1 : 0 } @flag ]
    );
}

sub bind_all {
    my ($single) = @_;
    my $sfx      = $single ? '_f32' : q{};
    my %code     = (
        chi_square_gof         => sub { return gof( 'rm_stats_chi_square_gof', $single, @_ ) },
        g_test_gof             => sub { return gof( 'rm_stats_g_test_gof',     $single, @_ ) },
        chi_square_gof_uniform => sub {
            croak 'observed requires an array reference' if ref $_[0] ne 'ARRAY';
            return run(
                'rm_stats_chi_square_gof_uniform',
                $single, 'cat',
                [ 'uint64[]', 'size_t' ],
                [ list_of( $_[0] ) ]
            );
        },
        chi_square_independence => sub {
            my ( $table, $yates ) = @_;
            return independence( 'rm_stats_chi_square_independence', $single, $table, $yates );
        },
        g_test_independence =>
            sub { return independence( 'rm_stats_g_test_independence', $single, $_[0] ) },
        cramers_v => sub {
            my ( $flat, $rows, $cols ) = table_of( $_[0] );
            return run(
                'rm_stats_cramers_v', $single, 'scalar',
                [ 'uint64[]', 'size_t', 'size_t' ],
                [ $flat,      $rows,    $cols ]
            );
        },
        phi_coefficient => sub {
            croak 'phi_coefficient takes four counts' if @_ != 4;
            return run( 'rm_stats_phi_coefficient', $single, 'scalar', [ ('uint64') x 4 ], [@_] );
        },
        mcnemar => sub {
            my ( $b, $c, $exact ) = @_;
            return run(
                'rm_stats_mcnemar', $single, 'test',
                [ 'uint64', 'uint64', 'sint32' ],
                [ $b,       $c,       $exact ? 1 : 0 ]
            );
        },
        expected_counts => sub {
            my ( $flat, $rows, $cols ) = table_of( $_[0] );
            my $out = [ (0) x ( $rows * $cols ) ];
            run('rm_stats_expected_counts', $single, 'none',
                [ 'uint64[]', 'size_t', 'size_t', 'T[]', 'size_t' ],
                [ $flat,      $rows,    $cols,    $out,  $rows * $cols ]
            );
            return [ map { [ @{$out}[ $_ * $cols .. ( $_ + 1 ) * $cols - 1 ] ] } 0 .. $rows - 1 ];
        },
        p_adjust => sub {
            my ( $p, $method ) = @_;
            my $code = method_code( $method // 'holm' );
            my ( $list, $n ) = list_of($p);
            my $out = [ (0) x ( $n || 1 ) ];
            run('rm_stats_p_adjust',
                $single,
                'none',
                [ 'T[]', 'size_t', 'sint32', 'T[]', 'size_t', 'size_t[]',            'size_t' ],
                [ $list, $n,       $code,    $out,  $n,       [ (0) x ( $n || 1 ) ], $n ]
            );
            return [ @{$out}[ 0 .. $n - 1 ] ];
        },
        reject => sub {
            my ( $p, $alpha, $method ) = @_;
            my $code = method_code( $method // 'holm' );
            my ( $list, $n ) = list_of($p);
            my $flags = [ (0) x ( $n || 1 ) ];
            my $count = 0;
            my $fn    = native(
                'rm_stats_reject' . $sfx, 'T[]' =~ s/T/$single ? 'float' : 'double'/er,
                'size_t',                 $single ? 'float' : 'double',
                'sint32',                 'uint8[]',
                'size_t',                 'size_t[]',
                'size_t',                 'size_t*'
            );
            my $detail = Math::RiceMath::Stats::FFI::Detail->new;
            my $status = $fn->call( $list, $n, $alpha, $code, $flags, $n, [ (0) x ( $n || 1 ) ],
                $n, \$count, $detail );
            Math::RiceMath::Stats::Error->new( $status, $detail )->throw if $status;
            return { count => $count, flags => [ @{$flags}[ 0 .. $n - 1 ] ] };
        },
    );
    return %code;
}

my %plain  = bind_all(0);
my %single = bind_all(1);
for my $name (@NAMES) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install the public functions.
    *{$name} = $plain{$name};
    *{ $name . '_f32' } = $single{$name};
}
1;
__END__
=head1 NAME

Math::RiceMath::Stats::Counts - Count tests and adjusted p-values

=cut
