package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Stats;

# Given the requested batch API, when loaded, then every binding is callable.
for my $name (qw(anova_one_way anova_one_way_from_summary bartlett bartlett_from_summary
    brown_forsythe cohen_d compare_paired compare_two_groups describe_sample f_test_variances
    fit_work_len hedges_g kruskal_wallis levene running_histogram_init running_histogram_merge
    running_histogram_push_array running_histogram_push_array_skipping)) {
    ok( Math::RiceMath::Stats->can($name), "$name is callable" );
}
done_testing;
1;
