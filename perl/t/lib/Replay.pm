package Replay;
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Scalar::Util          qw(blessed);
use Math::RiceMath::Stats ();

# Protocol order: public name, option count, integer option positions, argument layout.
my @functions = (
    [ 'pearson_test',                  1, [0],            'x y options' ],
    [ 'spearman_test',                 1, [0],            'x y options scratch' ],
    [ 'pearson',                       0, [],             'x y' ],
    [ 'spearman',                      0, [],             'x y scratch' ],
    [ 'kendall_tau_b',                 0, [],             'x y' ],
    [ 'kendall_tau_b_merge',           0, [],             'x y scratch' ],
    [ 'fisher_exact',                  1, [0],            'table options' ],
    [ 'fisher_conditional_odds_ratio', 0, [],             'table' ],
    [ 'fisher_odds_ratio_interval',    2, [1],            'table options' ],
    [ 'mann_whitney',                  3, [ 0, 1, 2 ],    'x y options scratch' ],
    [ 'mean',                          0, [],             'x' ],
    [ 'variance',                      1, [0],            'x options' ],
    [ 'skewness',                      1, [0],            'x options' ],
    [ 'kurtosis',                      1, [0],            'x options' ],
    [ 'weighted_mean',                 0, [],             'x y' ],
    [ 'weighted_variance',             0, [],             'x y' ],
    [ 'weighted_variance_frequency',   0, [],             'x y' ],
    [ 'weighted_variance_reliability', 0, [],             'x y' ],
    [ 'sort_values',                   0, [],             'x' ],
    [ 'median',                        0, [],             'x' ],
    [ 'rank',                          1, [0],            'x options order out' ],
    [ 'trimmed_mean',                  1, [],             'x options' ],
    [ 'winsorized_mean',               1, [],             'x options' ],
    [ 'hodges_lehmann',                0, [],             'x scratch' ],
    [ 'hodges_lehmann_shift',          0, [],             'x y scratch' ],
    [ 'quantile',                      2, [1],            'x options' ],
    [ 'quantile_sorted',               2, [1],            'x options' ],
    [ 'iqr',                           1, [0],            'x options' ],
    [ 'weighted_quantile',             1, [],             'x y options' ],
    [ 'weighted_quantile_sorted',      1, [],             'x y options' ],
    [ 'weighted_median',               0, [],             'x y' ],
    [ 'mad',                           0, [],             'x scratch' ],
    [ 'mad_normal',                    0, [],             'x scratch' ],
    [ 'sn',                            0, [],             'x scratch' ],
    [ 'qn',                            0, [],             'x scratch' ],
    [ 'wilcoxon',                      4, [ 0, 1, 2, 3 ], 'x options scratch' ],
);

sub functions { return \@functions; }

sub bit_list {
    my ($text) = @_;
    return []                   if $text eq '-';
    croak 'Invalid replay bits' if $text !~ /\A[0-9a-f]{16}(?:,[0-9a-f]{16})*\z/xms;
    return [ split /,/xms, $text ];
}

sub read_rows {
    my $path = $ENV{RICEMATH_STATS_RESULTS};
    croak 'RICEMATH_STATS_RESULTS must name the Rust fixture_results.tsv file' if !$path;
    open my $input, '<', $path or croak "RICEMATH_STATS_RESULTS: $!";
    my @lines = <$input>;
    close $input or croak "Rust replay close: $!";
    my ( @rows, $count );
    for my $line (@lines) {
        chomp $line;
        croak 'Data after END in Rust replay' if defined $count;
        if ( $line =~ /\AEND[ ]([0-9]+)\z/xms ) {
            $count = 0 + $1;
            next;
        }
        my @fields = split /\t/xms, $line, -1;
        croak 'Invalid R line in Rust replay' if @fields != 8 || $fields[0] ne 'R';
        my ( undef, $precision, $number, $case, $args, $results, $status, $field ) = @fields;
        croak 'Invalid replay precision' if $precision !~ /\Af(?:32|64)\z/xms;
        croak 'Invalid replay function'  if $number    !~ /\A[0-9]+\z/xms || $number > $#functions;
        croak 'Invalid replay status'    if $status    !~ /\A[0-9]+\z/xms;
        push @rows,
            {
            precision => $precision,
            number    => $number,
            case      => $case,
            arguments => bit_list($args),
            results   => $results,
            status    => 0 + $status,
            field     => $field,
            };
        bit_list($results);
    }
    croak 'Missing END count in Rust replay' if !defined $count;
    return ( \@rows, $count );
}

sub count_from_word {
    my ($word) = @_;
    return unpack 'Q<', scalar reverse pack 'H*', $word;
}

sub value_from_word {
    my ($word) = @_;
    return unpack 'd<', pack 'Q<', count_from_word($word);
}

sub result_word {
    my ( $value, $precision ) = @_;
    if ( $precision eq 'f32' ) {
        my $bits = unpack 'L<', pack 'f<', $value;
        $value = unpack 'f<', pack 'L<', $bits;
    }
    return unpack 'H*', scalar reverse pack 'd<', $value;
}

sub equal_result_bits {
    my ( $actual, $expected ) = @_;
    my $actual_words   = bit_list($actual);
    my $expected_words = bit_list($expected);
    return 0 if @{$actual_words} != @{$expected_words};
    for my $i ( 0 .. $#{$actual_words} ) {
        next if $actual_words->[$i] eq $expected_words->[$i];
        my $a = value_from_word( $actual_words->[$i] );
        my $b = value_from_word( $expected_words->[$i] );

        # As in the Python replay, NaN sign/payload do not distinguish results.
        return 0 if $a == $a || $b == $b;
    }
    return 1;
}

sub decode_arguments {
    my ($row) = @_;
    my ( $name, $options, $integers, $layout ) = @{ $functions[ $row->{number} ] };
    my @values = map { value_from_word($_) } @{ $row->{arguments} };
    my @tail   = splice @values, @values - $options;
    $tail[$_] = int $tail[$_] for @{$integers};
    my %args = ( x => [@values], y => [] );
    if ( $layout =~ /table/xms ) {
        $args{table} = [ map { count_from_word($_) } @{ $row->{arguments} }[ 0 .. 3 ] ];
    }
    elsif ( $layout =~ /\by\b/xms ) {
        my $size = shift @values;
        $args{x} = [ splice @values, 0, $size ];
        $args{y} = [@values];
    }
    my $n = @{ $args{x} };
    $args{scratch} = [ (0) x ( ( $n + @{ $args{y} } + 2 )**2 ) ] if $layout =~ /scratch/xms;
    if ( $layout =~ /order/xms ) {
        $args{order} = [ (0) x $n ];
        $args{out}   = [ (0) x $n ];
    }
    my @arguments;
    for my $part ( split /\s+/xms, $layout ) {
        push @arguments, $part eq 'options' ? @tail : $args{$part};
    }
    $name .= '_f32' if $row->{precision} eq 'f32';
    my $function = Math::RiceMath::Stats->can($name) or croak "Missing public sub $name";
    return ( $name, $function, \@arguments );
}

sub compare_call {
    my ($row) = @_;
    my ( $name, $function, $args ) = decode_arguments($row);
    my ( $status, $field, $bits )  = ( 0, '-', '-' );
    my $ok = eval {
        my $result = $function->( @{$args} );
        my @values
            = ref $result eq 'ARRAY'
            ? @{$result}
            : ref $result eq 'HASH' ? (
            exists $result->{statistic}
            ? @{$result}{qw(statistic p_value)}
            : @{$result}{qw(lower upper)}
            )
            : ($result);
        $bits = @values ? join( q{,}, map { result_word( $_, $row->{precision} ) } @values ) : '-';
        1;
    };
    if ( !$ok ) {
        my $error = $@;
        croak $error if !blessed($error) || !$error->isa('Math::RiceMath::Stats::Error');
        $status = $error->status;
        $field  = $error->field || '-';
    }
    return
           if $status == $row->{status}
        && $field eq $row->{field}
        && equal_result_bits( $bits, $row->{results} );
    return "$row->{case} $name: Rust $row->{status} $row->{field} $row->{results}; "
        . "Perl $status $field $bits";
}
1;
__END__
=head1 NAME

Replay - Compare public Perl statistics calls with Rust fixture result bits

=head1 DESCRIPTION

Reads R records and the END count from RICEMATH_STATS_RESULTS. Function numbers,
packed slices, integer option positions and caller-owned workspaces follow the
Rust fixture emitter. Result comparisons preserve every bit, including signed zero,
except that NaN signs and payloads are equivalent, as in the Python replay.

=cut
