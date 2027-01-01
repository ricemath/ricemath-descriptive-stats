package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Stats;
use Carp qw(croak);
use File::Spec;
use FindBin qw($RealBin);
use lib "$RealBin/lib";
use RiceMathLibrary qw(library_skip_reason);

# Given the requested batch API, when loaded, then every binding is callable.
for my $name (
    qw(anova_one_way anova_one_way_from_summary bartlett bartlett_from_summary
    brown_forsythe cohen_d compare_paired compare_two_groups describe_sample f_test_variances
    fit_work_len hedges_g kruskal_wallis levene running_histogram_init running_histogram_merge
    running_histogram_push_array running_histogram_push_array_skipping
    running_histogram_quantile_bins running_sketch_init running_sketch_merge
    running_sketch_push_array running_sketch_push_array_skipping running_sketch_quantile
    t_test_one_sample t_test_one_sample_from_summary t_test_paired t_test_two_sample
    t_test_two_sample_from_summary theil_sen_work_len)
    )
{
    ok( Math::RiceMath::Stats->can($name), "$name is callable" );
}

sub rows {
    my ( $folder, $name ) = @_;
    my $path = File::Spec->catfile( $RealBin, '..', '..', 'tests', $folder, $name );
    open my $file, '<', $path or croak "Cannot open $path: $!";
    my @lines = <$file>;
    close $file or croak "Cannot close $path: $!";
    chomp @lines;
    return map { [ split /\t/xms ] } grep { !/\A(?:\#|function\t|kind\t)/xms } @lines;
}

sub list {
    my ($text) = @_;
    return [ map { $_ + 0 } split /,/xms, $text ];
}

sub groups {
    my ($text) = @_;
    my @groups = map { list($_) } split /;/xms, $text;
    return ( [ map { @{$_} } @groups ], [ map { scalar @{$_} } @groups ], \@groups );
}

sub near {
    my ( $got, $want, $tol, $what ) = @_;
    ok( defined $got && abs( $got - $want ) <= $tol * ( abs($want) || 1 ), $what )
        or diag "got " . ( $got // 'undef' ) . ", want $want";
    return;
}

sub replay_groups {
    for my $row ( rows( 'fixtures', 'anova.tsv' ) ) {
        my ( $name, $data, @want ) = @{$row};
        my ( $values, $sizes ) = groups($data);
        my @args
            = $name =~ /summary\z/xms
            ? map { list($_) } split /;/xms, $data
            : ( $values, $sizes );
        my $got = Math::RiceMath::Stats->can($name)->(@args);
        my @fields
            = $name eq 'kruskal_wallis'
            ? qw(h tie_correction p_value)
            : qw(ss_between ss_within f p_value);
        near( $got->{ $fields[$_] }, $want[$_], 1e-8, "$name $fields[$_]" ) for 0 .. $#fields;
    }
    for my $row ( rows( 'fixtures', 'variance_tests.tsv' ) ) {
        my ( $kind, $centre, $data, $stat, $df1, $df2, $p, $p2 ) = @{$row};
        my ( $values, $sizes, $groups ) = groups($data);
        my @calls;
        if ( $kind eq 'levene' ) {
            my ( $n, $d ) = ( $centre =~ /trim:(\d+)\/(\d+)/xms );
            my $code = $centre eq 'mean' ? 0 : $centre eq 'median' ? 1 : 2;
            push @calls, [ levene => [ $values, $sizes, $code, $d ? $n / $d : 0 ] ];
            push @calls, [ brown_forsythe => [ $values, $sizes ] ] if $code == 1;
        }
        elsif ( $kind eq 'bartlett' ) {
            push @calls, [ bartlett => [ $values, $sizes ] ];
            my @vars = map { Math::RiceMath::Stats::variance( $_, 1 ) } @{$groups};
            push @calls, [ bartlett_from_summary => [ $sizes, \@vars ] ];
        }
        else { push @calls, [ f_test_variances => $groups ]; }
        for my $case (@calls) {
            my ( $name, $args ) = @{$case};
            my $got = Math::RiceMath::Stats->can($name)->( @{$args} );
            near( $got->{statistic},                            $stat, 1e-11, "$name statistic" );
            near( $got->{ $kind eq 'bartlett' ? 'df' : 'df1' }, $df1,  0,     "$name df" );
            near( $got->{ $kind eq 'ftest' ? 'p_less' : 'p' },  $p,    1e-9,  "$name p" );
            near( $got->{p_greater}, $p2, 1e-9, "$name greater tail" ) if $kind eq 'ftest';
        }
    }
    return;
}

sub replay_plain {
    my %wanted = map { $_ => 1 }
        qw(cohen_d hedges_g describe_sample compare_two_groups compare_paired fit_work_len);
    for my $row ( rows( 'data', 'plain_api.tsv' ) ) {
        my ( $source, $expected ) = @{$row};
        my ($name) = $source =~ /\A(\w+)\(/xms;
        next if !$wanted{ $name // '' };
        my @arrays = map { list($_) } $source =~ /&\[([^]]+)\]/xmsg;
        my @args   = @arrays;
        if    ( $name eq 'fit_work_len' ) { @args = $source =~ /(\d+)/xmsg; }
        elsif ( $name =~ /\A(?:describe|compare)/xms ) {
            my ($confidence) = $source =~ /\],\s+([\d.]+)/xms;
            push @args, $confidence;
        }
        my $got = Math::RiceMath::Stats->can($name)->(@args);
        if ( ref $got ) {
            while ( $expected =~ /(\w+):\s+(?:Some\()?([-+\deE.]+)/xmsg ) {
                near( $got->{$1}, $2, 1e-12, "$name $1" );
            }
        }
        else {
            my ($want) = $expected =~ /([-+\deE.]+)/xms;
            near( $got, $want, 1e-12, $name );
        }
        delete $wanted{$name};
    }
    is( \%wanted, {}, 'Given plain_api.tsv, all six requested examples were replayed' );
    return;
}

sub replay_histogram {
    for my $row ( rows( 'data', 'histogram.tsv' ) ) {
        next if $row->[0] ne 'histogram_counts' || $row->[3] =~ /\A(?:Invalid|NoValue)/xms;
        my ($edge_text) = $row->[2] =~ /edges=([^;|]+)/xms;
        my $edges       = list($edge_text);
        my $values      = list( $row->[1] );
        my $state       = Math::RiceMath::Stats::running_histogram_init($edges);
        my $other       = Math::RiceMath::Stats::running_histogram_init($edges);
        my @front       = @{$values};
        my @back        = splice @front, int( @front / 2 );
        Math::RiceMath::Stats::running_histogram_push_array( $state, \@front );
        Math::RiceMath::Stats::running_histogram_push_array( $other, \@back );
        Math::RiceMath::Stats::running_histogram_merge( $state, $other );
        my @want = @{ list( $row->[3] ) };
        pop @want;
        is( [ unpack 'Q*', $state->{counts} ],
            \@want, 'Given histogram rows, split pushes and merge replay counts' );
        my $before = [ unpack 'Q*', $state->{counts} ];
        ok( dies {
                Math::RiceMath::Stats::running_histogram_push_array( $state,
                    [ $values->[0], 'nan' + 0 ] )
            },
            'invalid push fails'
        );
        is( [ unpack 'Q*', $state->{counts} ], $before, 'failed push is atomic' );
        is( Math::RiceMath::Stats::running_histogram_push_array_skipping( $state, [ 'nan' + 0 ] ),
            1, 'nonfinite input is counted as skipped' );
        is( [ unpack 'Q*', $state->{counts} ], $before, 'skipped input preserves counts' );
        is( Math::RiceMath::Stats::running_histogram_push_array_skipping(
                $state, [ @{$values}, 'nan' + 0 ]
            ),
            1,
            'mixed input skips only the nonfinite value'
        );
        is( [ unpack 'Q*', $state->{counts} ],
            [ map { 2 * $_ } @want ],
            'mixed input adds every finite value'
        );

    }
    return;
}

sub replay_t_tests {
    my @fields
        = qw(statistic df p_two_sided p_less p_greater estimate standard_error ci_low ci_high);
    my %seen;
    for my $row ( rows( 'data', 't_tests.tsv' ) ) {
        my ( $name, $xs, $ys, $mu0, $kind, $confidence, @want ) = @{$row};
        next if $name !~ /\At_test_/xms || @want != 9 || grep { !/\A[-+\deE.]+\z/xms } @want;
        my $variances = $kind eq 'welch' ? 1 : 0;
        my @summary   = map { [ split /,/xms, $_ ] } ( $xs, $ys );
        my %args      = (
            t_test_one_sample => sub { return ( list($xs), $mu0,      $confidence ); },
            t_test_two_sample => sub { return ( list($xs), list($ys), $variances, $confidence ); },
            t_test_paired     => sub { return ( list($xs), list($ys), $confidence ); },
            t_test_one_sample_from_summary =>
                sub { return ( @{ $summary[0] }, $mu0, $confidence ); },
            t_test_two_sample_from_summary =>
                sub { return ( @{ $summary[0] }, @{ $summary[1] }, $variances, $confidence ); },
        );
        next if !exists $args{$name};
        my $got = Math::RiceMath::Stats->can($name)->( $args{$name}->() );
        near( $got->{ $fields[$_] }, $want[$_], 1e-9, "$name $fields[$_]" ) for 0 .. $#fields;
        $seen{$name} = 1;
    }
    is( [ sort keys %seen ],
        [   qw(t_test_one_sample t_test_one_sample_from_summary t_test_paired t_test_two_sample t_test_two_sample_from_summary)
        ],
        'Given t_tests.tsv, all five t tests were replayed'
    );
    return;
}

sub replay_sketch {

    # Given the sketch row of plain_api.tsv (relative error 0.01, smallest value 1e-6).
    my $state = Math::RiceMath::Stats::running_sketch_init( 0.01, 1.0e-6, 4096 );
    my $other = Math::RiceMath::Stats::running_sketch_init( 0.01, 1.0e-6, 4096 );
    Math::RiceMath::Stats::running_sketch_push_array( $state, [  0.3, 1.7 ] );
    Math::RiceMath::Stats::running_sketch_push_array( $other, [ -2.9, 2.2 ] );
    Math::RiceMath::Stats::running_sketch_merge( $state, $other );
    my $got = Math::RiceMath::Stats::running_sketch_quantile( $state, 0.5 );
    near( $got->{value}, 0.2996499850680159, 1e-12, 'sketch median' );
    is( $got->{bound_holds}, 1, 'sketch bound holds' );
    is( Math::RiceMath::Stats::running_sketch_push_array_skipping( $state, [ 'nan' + 0, 1 ] ),
        1, 'sketch skips one nonfinite value' );
    ok( dies { Math::RiceMath::Stats::running_sketch_push_array( $state, [ 'nan' + 0 ] ) },
        'sketch push of a nonfinite value fails' );
    return;
}

sub replay_quantile_bins {

    # Given the running histogram row of plain_api.tsv: values 0.3, 1.7, 2.9, 2.2 on edges 0..3.
    my $state = Math::RiceMath::Stats::running_histogram_init( [ 0, 1, 2, 3 ] );
    Math::RiceMath::Stats::running_histogram_push_array( $state, [ 0.3, 1.7, 2.9, 2.2 ] );
    my $bin = Math::RiceMath::Stats::running_histogram_quantile_bins( $state, 0.5 );
    is( [ @{$bin}{qw(lower upper)} ], [ 1, 2 ], 'quantile bin of the median' );
    return;
}

SKIP: {
    my $data = File::Spec->catfile( $RealBin, '..', '..', 'tests', 'data', 'plain_api.tsv' );
    skip 'repository reference data required' if !-f $data;
    skip library_skip_reason()                if library_skip_reason();
    replay_groups();
    replay_plain();
    replay_histogram();
    replay_t_tests();
    replay_sketch();
    replay_quantile_bins();
    is( Math::RiceMath::Stats::theil_sen_work_len(10), 45, 'theil_sen_work_len(10) is 45' );
    ok( dies { Math::RiceMath::Stats::anova_one_way_from_summary( [ 2, 2 ], [1], [ 1, 1 ] ) },
        'unequal summary lengths fail safely' );
    ok( dies { Math::RiceMath::Stats::describe_sample( [ 1, 2 ], 2 ) },
        'invalid confidence fails' );
    ok( dies { Math::RiceMath::Stats::compare_paired( [ 1, 2 ], [1], 0.95 ) },
        'unequal pairs fail' );
}
done_testing;
1;
