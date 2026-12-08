/* Build and run instructions: docs/c-api.md. */
#include "ricemath_descriptive_stats.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    double data[] = {4.0, 1.0, 3.0, 2.0};
    const float small[] = {4.0F, 1.0F, 3.0F, 2.0F};
    const uint64_t table[] = {1, 9, 11, 3};
    double scratch[4] = {0.0};
    double value = 0.0;
    float value32 = 0.0F;
    RmStatsTestResult result = {0.0, 0.0};
    RmStatsErrorDetail detail = {0};
    int32_t code = 0;

    if (rm_stats_mean_f32(small, 4, &value32, &detail) != RM_STATS_OK) {
        return EXIT_FAILURE;
    }
    printf("mean_f32: %.6g\n", (double)value32);
    /* kind 6 selects Hyndman-Fan type 7. */
    if (rm_stats_quantile(data, 4, 0.75, 6, &value, &detail) != RM_STATS_OK) {
        return EXIT_FAILURE;
    }
    printf("quantile: %.15g\n", value);
    if (rm_stats_trimmed_mean(data, 4, 0.25, &value, &detail) != RM_STATS_OK) {
        return EXIT_FAILURE;
    }
    printf("trimmed_mean: %.15g\n", value);
    if (rm_stats_mad(data, 4, scratch, 4, &value, &detail) != RM_STATS_OK) {
        return EXIT_FAILURE;
    }
    printf("mad: %.15g\n", value);
    if (rm_stats_fisher_exact(table, 0, &result, &detail) != RM_STATS_OK) {
        return EXIT_FAILURE;
    }
    printf("fisher_exact: %.15g %.15g\n", result.statistic, result.p_value);
    code = rm_stats_quantile(data, 4, 0.75, 9, &value, &detail);
    if (rm_stats_error_kind(code) != RM_STATS_INVALID_INPUT) {
        return EXIT_FAILURE;
    }
    printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
           " field=%s reason=%s\n", code, rm_stats_error_kind(code),
           rm_stats_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return EXIT_SUCCESS;
}
