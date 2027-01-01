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
    running_histogram_push_array running_histogram_push_array_skipping)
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

SKIP: {
    my $data = File::Spec->catfile( $RealBin, '..', '..', 'tests', 'data', 'plain_api.tsv' );
    skip 'repository reference data required' if !-f $data;
    skip library_skip_reason()                if library_skip_reason();
    replay_groups();
    replay_plain();
    replay_histogram();
    ok( dies { Math::RiceMath::Stats::anova_one_way_from_summary( [ 2, 2 ], [1], [ 1, 1 ] ) },
        'unequal summary lengths fail safely' );
    ok( dies { Math::RiceMath::Stats::describe_sample( [ 1, 2 ], 2 ) },
        'invalid confidence fails' );
    ok( dies { Math::RiceMath::Stats::compare_paired( [ 1, 2 ], [1], 0.95 ) },
        'unequal pairs fail' );
}
done_testing;
1;
