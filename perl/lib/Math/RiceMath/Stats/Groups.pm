package Math::RiceMath::Stats::Groups;
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Stats::FFI;
use Math::RiceMath::Stats::SampleSummary;
use Math::RiceMath::Stats::GroupComparison;
use Math::RiceMath::Stats::PairedComparison;

my %fields = (
    anova_one_way => [
        qw(ss_between ss_within ss_total df_between df_within ms_between ms_within f p_value eta_squared omega_squared)
    ],
    kruskal_wallis   => [qw(h df p_value tie_correction)],
    bartlett         => [qw(statistic df p)],
    levene           => [qw(statistic df1 df2 p)],
    f_test_variances => [qw(statistic df1 df2 p_less p_greater p_two_sided)],
);

sub call {
    my ( $c, $t, @args ) = @_;
    my $name = $c =~ s/\Arm_stats_//xmsr;
    return histogram( $name, @args ) if $name =~ /\Arunning_histogram_/xms;
    return sketch( $name, @args )    if $name =~ /\Arunning_sketch_/xms;
    return t_test( $name, @args )    if $name =~ /\At_test_/xms;
    if ( $name eq 'theil_sen_work_len' ) {
        return Math::RiceMath::Stats::FFI::library()
            ->function( $c => ['size_t'] => 'size_t' )
            ->call( $args[0] );
    }
    if ( $name eq 'fit_work_len' ) {
        return Math::RiceMath::Stats::FFI::library()
            ->function( $c => [ 'size_t', 'size_t' ] => 'size_t' )
            ->call(@args);
    }
    return whole( $name, @args ) if $name =~ /\A(?:describe_sample|compare_)/xms;
    my $kind = $name =~ s/_from_summary\z//xmsr;
    $kind = 'levene' if $kind eq 'brown_forsythe';
    my $out = [ (0) x ( exists $fields{$kind} ? scalar @{ $fields{$kind} } : 1 ) ];
    my ( $types, $inputs ) = arguments( $name, @args );
    Math::RiceMath::Stats::Analysis::invoke( $c, [ @{$types}, 'double[]' ], @{$inputs}, $out );
    return $out->[0] if !exists $fields{$kind};
    return { map { $fields{$kind}[$_] => $out->[$_] } 0 .. $#{$out} };
}

sub arguments {
    my ( $name, @args ) = @_;
    my ( @types, @inputs );
    if ( $name =~ /_from_summary\z/xms ) {
        my $n = scalar @{ $args[0] };
        croak 'summary arrays must have equal lengths' if grep { @{ $args[$_] } != $n } 1 .. $#args;
        @types  = ( 'size_t[]', ('double[]') x $#args, 'size_t' );
        @inputs = ( map { @{ $args[$_] } ? [ @{ $args[$_] } ] : [0] } 0 .. $#args );
        push @inputs, $n;
    }
    elsif ( $name =~ /\A(?:cohen_d|hedges_g|f_test_variances)\z/xms ) {
        @types  = ( 'double[]', 'size_t' ) x 2;
        @inputs = map { Math::RiceMath::Stats::Analysis::slice($_) } @args;
    }
    else {
        my ( $values, $sizes, @options ) = @args;
        @types  = ( 'double[]', 'size_t', 'size_t[]', 'size_t' );
        @inputs = (
            Math::RiceMath::Stats::Analysis::slice($values),
            Math::RiceMath::Stats::Analysis::slice($sizes)
        );
        if ( $name eq 'levene' ) {
            push @types, 'sint32', 'double';
            push @inputs, @options;
        }
        if ( $name =~ /\A(?:levene|brown_forsythe|kruskal_wallis)\z/xms ) {
            my $n      = @{$values};
            my $length = $name eq 'kruskal_wallis' ? 2 * $n : $n;
            push @types, 'double[]', 'size_t';
            push @inputs, Math::RiceMath::Stats::Analysis::zeros($length);
            if ( $name eq 'kruskal_wallis' ) {
                push @types, 'size_t[]', 'size_t';
                push @inputs, Math::RiceMath::Stats::Analysis::zeros($n);
            }
        }
    }
    return ( \@types, \@inputs );
}

my %whole_fields = (
    describe_sample => [
        qw(count mean variance std_dev std_error mean_low mean_high smallest q1 median q3 largest iqr skewness has_skewness kurtosis has_kurtosis)
    ],
    compare_two_groups => [
        qw(count_x count_y mean_x mean_y difference t df p_two_sided difference_low difference_high cohen_d hedges_g g_low g_high)
    ],
    compare_paired => [
        qw(count mean_difference sd_difference t df p_two_sided difference_low difference_high effect_dz dz_low dz_high)
    ],
);

sub whole {
    my ( $name, $x, @rest ) = @_;
    my %classes = (
        describe_sample    => 'SampleSummary',
        compare_two_groups => 'GroupComparison',
        compare_paired     => 'PairedComparison'
    );
    my $class  = 'Math::RiceMath::Stats::' . $classes{$name};
    my $out    = $class->new;
    my @types  = ( 'double[]', 'size_t' );
    my @inputs = Math::RiceMath::Stats::Analysis::slice($x);
    if ( $name ne 'describe_sample' ) {
        push @types, 'double[]', 'size_t';
        push @inputs, Math::RiceMath::Stats::Analysis::slice( shift @rest );
    }
    push @types,  'double';
    push @inputs, shift @rest;
    if ( $name eq 'describe_sample' ) {
        push @types, 'double[]', 'size_t';
        push @inputs, Math::RiceMath::Stats::Analysis::zeros( scalar @{$x} );
    }
    Math::RiceMath::Stats::Analysis::invoke(
        'rm_stats_' . $name,
        [ @types, "record($class)*" ],
        @inputs, $out
    );
    my %result = map { $_ => $out->$_ } @{ $whole_fields{$name} };
    if ( $name eq 'describe_sample' ) {
        for my $field (qw(skewness kurtosis)) {
            $result{$field} = undef if !delete $result{ 'has_' . $field };
        }
    }
    return \%result;
}

my @t_test_fields = qw(statistic df p_two_sided p_less p_greater estimate standard_error ci_low ci_high);

# The argument list of each t test form: the C types, then the caller's values.
sub t_test {
    my ( $name, @args ) = @_;
    my $form = $name =~ s/\At_test_//xmsr;
    my ( @types, @inputs );
    if ( $form eq 'one_sample' ) {
        my ( $x, $mu0, $confidence ) = @args;
        @types  = ( 'double[]', 'size_t', 'double', 'double' );
        @inputs = ( Math::RiceMath::Stats::Analysis::slice($x), $mu0, $confidence );
    }
    elsif ( $form eq 'two_sample' ) {
        my ( $x, $y, $variances, $confidence ) = @args;
        @types = ( 'double[]', 'size_t', 'double[]', 'size_t', 'sint32', 'double' );
        @inputs = (
            Math::RiceMath::Stats::Analysis::slice($x),
            Math::RiceMath::Stats::Analysis::slice($y),
            $variances, $confidence
        );
    }
    elsif ( $form eq 'paired' ) {
        my ( $x, $y, $confidence ) = @args;
        @types  = ( 'double[]', 'size_t', 'double[]', 'size_t', 'double' );
        @inputs = (
            Math::RiceMath::Stats::Analysis::slice($x),
            Math::RiceMath::Stats::Analysis::slice($y), $confidence
        );
    }
    elsif ( $form eq 'one_sample_from_summary' ) {
        @types  = ( 'double', 'double', 'size_t', 'double', 'double' );
        @inputs = @args;
    }
    else {
        @types  = ( 'double', 'double', 'size_t', 'double', 'double', 'size_t', 'sint32', 'double' );
        @inputs = @args;
    }
    my $out = [ (0) x scalar @t_test_fields ];
    Math::RiceMath::Stats::Analysis::invoke( 'rm_stats_' . $name, [ @types, 'double[]' ], @inputs, $out );
    return { map { $t_test_fields[$_] => $out->[$_] } 0 .. $#t_test_fields };
}

# The sketch state keeps pointers to two count buffers that stay owned by the returned hash.
sub sketch {
    my ( $name, $state, @args ) = @_;
    my $c = 'rm_stats_' . $name;
    if ( $name eq 'running_sketch_init' ) {
        my ( $relative_error, $min_abs, $length ) = ( $state, @args );
        my $self = {
            state => [ (0) x 16 ],
            pos   => pack( 'Q*', (0) x ( $length || 1 ) ),
            neg   => pack( 'Q*', (0) x ( $length || 1 ) ),
        };
        my ($pos_ptr) = scalar_to_buffer( $self->{pos} );
        my ($neg_ptr) = scalar_to_buffer( $self->{neg} );
        Math::RiceMath::Stats::Analysis::invoke(
            $c,
            [ 'uint64[16]', 'double', 'double', 'opaque', 'size_t', 'opaque', 'size_t' ],
            $self->{state}, $relative_error, $min_abs, $pos_ptr, $length, $neg_ptr, $length
        );
        return $self;
    }
    if ( $name eq 'running_sketch_merge' ) {
        Math::RiceMath::Stats::Analysis::invoke( $c, [ 'uint64[16]', 'uint64[16]' ],
            $state->{state}, $args[0]{state} );
        return $state;
    }
    if ( $name eq 'running_sketch_quantile' ) {
        my $out = "\0" x 16;
        my ($out_ptr) = scalar_to_buffer($out);
        Math::RiceMath::Stats::Analysis::invoke( $c, [ 'uint64[16]', 'double', 'opaque' ],
            $state->{state}, $args[0], $out_ptr );
        my ( $value, $holds ) = unpack 'd l', $out;
        return { value => $value, bound_holds => $holds ? 1 : 0 };
    }
    my $skipped = 0;
    my $skip    = $name eq 'running_sketch_push_array_skipping';
    Math::RiceMath::Stats::Analysis::invoke(
        $c, [ 'uint64[16]', 'double[]', 'size_t', ( $skip ? 'size_t*' : () ) ],
        $state->{state},
        Math::RiceMath::Stats::Analysis::slice( $args[0] ),
        ( $skip ? \$skipped : () )
    );
    return $skip ? $skipped : $state;
}

# The C state retains pointers. Packed native buffers stay owned by the returned hash.
sub histogram {
    my ( $name, $state, @args ) = @_;
    my $c = 'rm_stats_' . $name;
    if ( $name eq 'running_histogram_init' ) {
        my $edges = $state;
        croak 'edges requires an array reference' if ref $edges ne 'ARRAY';
        my $bins = @{$edges} > 1 ? @{$edges} - 1 : 0;
        my $self = {
            state  => [ (0) x 8 ],
            edges  => pack( 'd*', @{$edges}, 0 ),
            counts => pack( 'Q*', (0) x ( $bins || 1 ) )
        };
        my ($edge_ptr)  = scalar_to_buffer( $self->{edges} );
        my ($count_ptr) = scalar_to_buffer( $self->{counts} );
        Math::RiceMath::Stats::Analysis::invoke(
            $c,             [ 'uint64[8]', 'opaque', 'size_t', 'opaque', 'size_t' ],
            $self->{state}, $edge_ptr, scalar @{$edges},
            $count_ptr,     $bins
        );
        return $self;
    }
    if ( $name eq 'running_histogram_merge' ) {
        Math::RiceMath::Stats::Analysis::invoke( $c, [ 'uint64[8]', 'uint64[8]' ],
            $state->{state}, $args[0]{state} );
        return $state;
    }
    if ( $name eq 'running_histogram_quantile_bins' ) {
        my $out = [ 0, 0 ];
        Math::RiceMath::Stats::Analysis::invoke( $c, [ 'uint64[8]', 'double', 'double[]' ],
            $state->{state}, $args[0], $out );
        return { lower => $out->[0], upper => $out->[1] };
    }
    my $skipped = 0;
    my $skip    = $name eq 'running_histogram_push_array_skipping';
    Math::RiceMath::Stats::Analysis::invoke(
        $c, [ 'uint64[8]', 'double[]', 'size_t', ( $skip ? 'size_t*' : () ) ],
        $state->{state},
        Math::RiceMath::Stats::Analysis::slice( $args[0] ),
        ( $skip ? \$skipped : () )
    );
    return $skip ? $skipped : $state;
}
1;
__END__
=head1 NAME

Math::RiceMath::Stats::Groups - Internal group tests and sample summaries

=cut
