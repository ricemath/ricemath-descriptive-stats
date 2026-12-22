/* Compare the post-0.1 operations with direct calls through the repository header. */
#include "ricemath_descriptive_stats.h"
#include <stdio.h>
#include <stdlib.h>

static void check(int32_t status) {
    if (status != 0) { fprintf(stderr, "C reference failed: %d\n", status); exit(1); }
}

#define REPLAY(T, SUFFIX, RESULT, INTERVAL) do { \
    T x[] = {1, 2, 3, 4}; \
    T y[] = {6, 4, 3, 1}; \
    T weights[] = {1, 2, 3, 4}; \
    T scratch[128] = {0}; \
    uint64_t table[] = {1, 9, 11, 3}; \
    T out = 0; \
    RESULT test; \
    INTERVAL interval; \
    RmStatsErrorDetail detail; \
    check(rm_stats_pearson_test##SUFFIX(x, 4, y, 4, 0, &test, &detail)); \
    printf("pearson_test%s %a %a\n", #SUFFIX, (double)test.statistic, (double)test.p_value); \
    check(rm_stats_spearman_test##SUFFIX(x, 4, y, 4, 0, scratch, 128, &test, &detail)); \
    printf("spearman_test%s %a %a\n", #SUFFIX, (double)test.statistic, (double)test.p_value); \
    check(rm_stats_kendall_tau_b_merge##SUFFIX(x, 4, y, 4, scratch, 128, &out, &detail)); \
    printf("kendall_tau_b_merge%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_fisher_conditional_odds_ratio##SUFFIX(table, &out, &detail)); \
    printf("fisher_conditional_odds_ratio%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_fisher_odds_ratio_interval##SUFFIX(table, (T)0.95, 0, &interval, &detail)); \
    printf("fisher_odds_ratio_interval%s %a %a\n", #SUFFIX, (double)interval.lower, (double)interval.upper); \
    check(rm_stats_hodges_lehmann_shift##SUFFIX(x, 4, y, 4, scratch, 128, &out, &detail)); \
    printf("hodges_lehmann_shift%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_weighted_variance_frequency##SUFFIX(x, 4, weights, 4, &out, &detail)); \
    printf("weighted_variance_frequency%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_weighted_variance_reliability##SUFFIX(x, 4, weights, 4, &out, &detail)); \
    printf("weighted_variance_reliability%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_weighted_quantile##SUFFIX(x, 4, weights, 4, (T)0.5, &out, &detail)); \
    printf("weighted_quantile%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_weighted_quantile_sorted##SUFFIX(x, 4, weights, 4, (T)0.5, &out, &detail)); \
    printf("weighted_quantile_sorted%s %a\n", #SUFFIX, (double)out); \
    check(rm_stats_weighted_median##SUFFIX(x, 4, weights, 4, &out, &detail)); \
    printf("weighted_median%s %a\n", #SUFFIX, (double)out); \
} while (0)

int main(void) {
    REPLAY(double, , RmStatsTestResult, RmStatsInterval);
    REPLAY(float, _f32, RmStatsTestResultF32, RmStatsIntervalF32);
    return 0;
}
