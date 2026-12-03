/* C99 smoke test of the static library: layouts, values, error codes and the detail struct. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_stats.h"

static int failures = 0;
static int checks = 0;

/* One macro writes the check of every type: the values are compared as double. */
#define CHECK(name, cond)                                      \
    do {                                                       \
        checks++;                                              \
        if (!(cond)) {                                         \
            printf("FAIL: %s\n", name);                        \
            failures = 1;                                      \
        }                                                      \
    } while (0)

static int text_is(const char *field, const char *want)
{
    return strcmp(field, want) == 0;
}

static void layouts(void)
{
    CHECK("sizeof RmStatsErrorDetail", sizeof(RmStatsErrorDetail) == 208);
    CHECK("offset detail.code", offsetof(RmStatsErrorDetail, code) == 0);
    CHECK("offset detail.set", offsetof(RmStatsErrorDetail, set) == 4);
    CHECK("offset detail.expected", offsetof(RmStatsErrorDetail, expected) == 8);
    CHECK("offset detail.found", offsetof(RmStatsErrorDetail, found) == 16);
    CHECK("offset detail.index", offsetof(RmStatsErrorDetail, index) == 24);
    CHECK("offset detail.expected_value", offsetof(RmStatsErrorDetail, expected_value) == 32);
    CHECK("offset detail.found_value", offsetof(RmStatsErrorDetail, found_value) == 40);
    CHECK("offset detail.field", offsetof(RmStatsErrorDetail, field) == 48);
    CHECK("offset detail.reason", offsetof(RmStatsErrorDetail, reason) == 80);
    CHECK("sizeof RmStatsTestResult", sizeof(RmStatsTestResult) == 16);
    CHECK("offset TestResult.statistic", offsetof(RmStatsTestResult, statistic) == 0);
    CHECK("offset TestResult.p_value", offsetof(RmStatsTestResult, p_value) == 8);
    CHECK("sizeof RmStatsTestResultF32", sizeof(RmStatsTestResultF32) == 8);
    CHECK("offset TestResultF32.statistic", offsetof(RmStatsTestResultF32, statistic) == 0);
    CHECK("offset TestResultF32.p_value", offsetof(RmStatsTestResultF32, p_value) == 4);
    CHECK("sizeof RmStatsInterval", sizeof(RmStatsInterval) == 16);
    CHECK("offset Interval.lower", offsetof(RmStatsInterval, lower) == 0);
    CHECK("offset Interval.upper", offsetof(RmStatsInterval, upper) == 8);
    CHECK("sizeof RmStatsIntervalF32", sizeof(RmStatsIntervalF32) == 8);
    CHECK("offset IntervalF32.lower", offsetof(RmStatsIntervalF32, lower) == 0);
    CHECK("offset IntervalF32.upper", offsetof(RmStatsIntervalF32, upper) == 4);
}

/* Writes the suite of one float type T; SUF is the function name suffix. */
#define SUITE(NAME, T, SUF, RES, INT)                                                          \
    static void NAME(void)                                                                     \
    {                                                                                          \
        T x[5] = {1, 2, 3, 4, 5};                                                              \
        T y[5] = {2, 4, 5, 4, 5};                                                              \
        T w[5] = {1, 1, 1, 1, 1};                                                              \
        T scratch[64];                                                                         \
        T v = 0;                                                                               \
        T m[5] = {5, 1, 4, 2, 3};                                                              \
        size_t order[5];                                                                       \
        T ranks[5];                                                                            \
        uint64_t table[4] = {3, 1, 1, 3};                                                      \
        RES r;                                                                                 \
        INT iv;                                                                                \
        RmStatsErrorDetail d;                                                                  \
        int32_t code;                                                                          \
        memset(&d, 0x7f, sizeof d);                                                            \
        code = rm_stats_mean##SUF(x, 5, &v, &d);                                               \
        CHECK("mean" #SUF " code", code == 0);                                                 \
        CHECK("mean" #SUF " value", (double)v == 3.0);                                         \
        CHECK("mean" #SUF " detail cleared", d.code == 0 && d.set == 0 && d.field[0] == 0);    \
        code = rm_stats_variance##SUF(x, 5, 1, &v, NULL);                                      \
        CHECK("variance" #SUF " value", code == 0 && (double)v == 2.5);                        \
        code = rm_stats_median##SUF(m, 5, &v, &d);                                             \
        CHECK("median" #SUF " value", code == 0 && (double)v == 3.0);                          \
        code = rm_stats_sort_values##SUF(m, 5, &d);                                            \
        CHECK("sort_values" #SUF, code == 0 && (double)m[0] == 1.0 && (double)m[4] == 5.0);    \
        code = rm_stats_quantile_sorted##SUF(m, 5, 0.5, 6, &v, &d);                            \
        CHECK("quantile_sorted" #SUF " value", code == 0 && (double)v == 3.0);                 \
        code = rm_stats_weighted_mean##SUF(x, 5, w, 5, &v, &d);                                \
        CHECK("weighted_mean" #SUF " value", code == 0 && (double)v == 3.0);                   \
        code = rm_stats_rank##SUF(y, 5, 0, order, 5, 5, ranks, &d);                            \
        CHECK("rank" #SUF " value", code == 0 && (double)ranks[0] == 1.0);                     \
        code = rm_stats_pearson##SUF(x, 5, y, 5, &v, &d);                                      \
        CHECK("pearson" #SUF " value", code == 0 && fabs((double)v - 0.7745966692) < 1e-5);    \
        code = rm_stats_pearson_test##SUF(x, 5, y, 5, 0, &r, &d);                              \
        CHECK("pearson_test" #SUF " code", code == 0);                                         \
        CHECK("pearson_test" #SUF " p_value", (double)r.p_value > 0.0 && (double)r.p_value < 1.0); \
        code = rm_stats_spearman##SUF(x, 5, y, 5, scratch, 64, &v, &d);                        \
        CHECK("spearman" #SUF " code", code == 0);                                             \
        code = rm_stats_spearman_test##SUF(x, 5, y, 5, 0, scratch, 64, &r, &d);                \
        CHECK("spearman_test" #SUF " code", code == 0);                                        \
        code = rm_stats_kendall_tau_b##SUF(x, 5, x, 5, &v, &d);                                \
        CHECK("kendall_tau_b" #SUF " value", code == 0 && (double)v == 1.0);                   \
        code = rm_stats_kendall_tau_b_merge##SUF(x, 5, x, 5, scratch, 64, &v, &d);             \
        CHECK("kendall_tau_b_merge" #SUF " value", code == 0 && (double)v == 1.0);             \
        code = rm_stats_fisher_exact##SUF(table, 0, &r, &d);                                   \
        CHECK("fisher_exact" #SUF " code", code == 0);                                         \
        code = rm_stats_fisher_conditional_odds_ratio##SUF(table, &v, &d);                     \
        CHECK("fisher_conditional_odds_ratio" #SUF " code", code == 0);                        \
        code = rm_stats_fisher_odds_ratio_interval##SUF(table, 0.5, 0, &iv, &d);               \
        CHECK("fisher_odds_ratio_interval" #SUF " order", code == 0 && iv.lower < iv.upper);   \
        code = rm_stats_mann_whitney##SUF(x, 5, y, 5, 0, 1, 1, scratch, 64, &r, &d);           \
        CHECK("mann_whitney" #SUF " code", code == 0);                                         \
        code = rm_stats_skewness##SUF(x, 5, 1, &v, &d);                                        \
        CHECK("skewness" #SUF " value", code == 0 && (double)v == 0.0);                        \
        code = rm_stats_kurtosis##SUF(x, 5, 1, &v, &d);                                        \
        CHECK("kurtosis" #SUF " code", code == 0);                                             \
        code = rm_stats_weighted_variance##SUF(x, 5, w, 5, &v, &d);                            \
        CHECK("weighted_variance" #SUF " code", code == 0);                                    \
        code = rm_stats_weighted_variance_frequency##SUF(x, 5, w, 5, &v, &d);                  \
        CHECK("weighted_variance_frequency" #SUF " code", code == 0);                          \
        code = rm_stats_weighted_variance_reliability##SUF(x, 5, w, 5, &v, &d);                \
        CHECK("weighted_variance_reliability" #SUF " code", code == 0);                        \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_trimmed_mean##SUF(m, 5, 0.2, &v, &d);                                  \
        CHECK("trimmed_mean" #SUF " value", code == 0 && (double)v == 3.0);                    \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_winsorized_mean##SUF(m, 5, 0.2, &v, &d);                               \
        CHECK("winsorized_mean" #SUF " value", code == 0 && (double)v == 3.0);                 \
        code = rm_stats_hodges_lehmann##SUF(x, 5, scratch, 64, &v, &d);                        \
        CHECK("hodges_lehmann" #SUF " value", code == 0 && (double)v == 3.0);                  \
        code = rm_stats_hodges_lehmann_shift##SUF(x, 5, x, 5, scratch, 64, &v, &d);            \
        CHECK("hodges_lehmann_shift" #SUF " value", code == 0 && (double)v == 0.0);            \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_quantile##SUF(m, 5, 0.5, 6, &v, &d);                                   \
        CHECK("quantile" #SUF " value", code == 0 && (double)v == 3.0);                        \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_iqr##SUF(m, 5, 6, &v, &d);                                             \
        CHECK("iqr" #SUF " value", code == 0 && (double)v == 2.0);                             \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_weighted_quantile##SUF(m, 5, y, 5, 0.5, &v, &d);                       \
        CHECK("weighted_quantile" #SUF " code", code == 0);                                    \
        code = rm_stats_weighted_quantile_sorted##SUF(x, 5, w, 5, 0.5, &v, &d);                \
        CHECK("weighted_quantile_sorted" #SUF " code", code == 0);                             \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_weighted_median##SUF(m, 5, w, 5, &v, &d);                              \
        CHECK("weighted_median" #SUF " code", code == 0);                                      \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_mad##SUF(m, 5, scratch, 64, &v, &d);                                   \
        CHECK("mad" #SUF " value", code == 0 && (double)v == 1.0);                             \
        memcpy(m, x, sizeof m);                                                                \
        code = rm_stats_mad_normal##SUF(m, 5, scratch, 64, &v, &d);                            \
        CHECK("mad_normal" #SUF " code", code == 0);                                           \
        code = rm_stats_sn##SUF(x, 5, scratch, 64, &v, &d);                                    \
        CHECK("sn" #SUF " code", code == 0);                                                   \
        code = rm_stats_qn##SUF(x, 5, scratch, 64, &v, &d);                                    \
        CHECK("qn" #SUF " code", code == 0);                                                   \
        code = rm_stats_wilcoxon##SUF(x, 5, 0, 0, 0, 0, scratch, 64, &r, &d);                  \
        CHECK("wilcoxon" #SUF " code", code == 0);                                             \
        /* errors: one per module, full code, field, reason and set */                         \
        code = rm_stats_pearson_test##SUF(x, 1, y, 1, 0, &r, &d);                              \
        CHECK("pearson_test" #SUF " error code", code == 257);                                 \
        CHECK("pearson_test" #SUF " detail", d.code == 257 && d.set == 0                       \
              && text_is(d.field, "x") && text_is(d.reason, "has too few values"));            \
        code = rm_stats_mean##SUF(x, 0, &v, &d);                                               \
        CHECK("mean" #SUF " error", code == 257 && text_is(d.field, "data"));                  \
        code = rm_stats_fisher_odds_ratio_interval##SUF(table, 2.0, 0, &iv, &d);               \
        CHECK("fisher error code", code == 513 && text_is(d.field, "confidence")               \
              && text_is(d.reason, "must be finite and in (0, 1)"));                           \
        code = rm_stats_quantile##SUF(m, 5, 0.5, 99, &v, &d);                                  \
        CHECK("quantile" #SUF " bad kind", code == 1025 && text_is(d.field, "kind"));          \
        code = rm_stats_median##SUF(m, 0, &v, NULL);                                           \
        CHECK("median" #SUF " null detail", code == 257);                                      \
        code = rm_stats_wilcoxon##SUF(x, 0, 0, 0, 0, 0, scratch, 64, &r, &d);                  \
        CHECK("wilcoxon" #SUF " error", code == 257 && text_is(d.field, "data"));              \
        code = rm_stats_mad##SUF(m, 0, scratch, 64, &v, &d);                                   \
        CHECK("mad" #SUF " error", code == 257 && text_is(d.field, "data"));                   \
        code = rm_stats_trimmed_mean##SUF(m, 0, 0.2, &v, &d);                                  \
        CHECK("trimmed_mean" #SUF " error", code == 257);                                      \
        /* null out: null pointer code at its position, no write */                            \
        v = 7;                                                                                 \
        code = rm_stats_mean##SUF(x, 5, NULL, &d);                                             \
        CHECK("mean" #SUF " null out", code == 3 + 256 * 3 && text_is(d.field, "out")          \
              && text_is(d.reason, "the pointer is null"));                                    \
        code = rm_stats_mean##SUF(x, 5, NULL, NULL);                                           \
        CHECK("mean" #SUF " null out and detail", code == 3 + 256 * 3);                        \
        code = rm_stats_pearson_test##SUF(x, 5, y, 5, 0, NULL, &d);                            \
        CHECK("pearson_test" #SUF " null out", code == 3 + 256 * 6);                           \
        code = rm_stats_fisher_exact##SUF(table, 0, NULL, &d);                                 \
        CHECK("fisher_exact" #SUF " null out", code == 3 + 256 * 3);                           \
        CHECK("null out leaves value", (double)v == 7.0);                                      \
    }

SUITE(suite_f64, double, , RmStatsTestResult, RmStatsInterval)
SUITE(suite_f32, float, _f32, RmStatsTestResultF32, RmStatsIntervalF32)

static void metadata(void)
{
    CHECK("error_kind ok", rm_stats_error_kind(0) == RM_STATS_OK);
    CHECK("error_kind positioned", rm_stats_error_kind(257) == RM_STATS_INVALID_INPUT);
    CHECK("error_kind null", rm_stats_error_kind(3 + 256) == RM_STATS_NULL_POINTER);
    CHECK("kind name ok", text_is(rm_stats_error_kind_name(0), "ok"));
    CHECK("kind name invalid", text_is(rm_stats_error_kind_name(257), "invalid_input"));
    CHECK("kind name no_value", text_is(rm_stats_error_kind_name(2), "no_value"));
    CHECK("kind name null", text_is(rm_stats_error_kind_name(3), "null_pointer"));
    CHECK("kind name panic", text_is(rm_stats_error_kind_name(4), "panic"));
    CHECK("kind name unknown_error", text_is(rm_stats_error_kind_name(5), "unknown_error"));
    CHECK("kind name unknown", text_is(rm_stats_error_kind_name(255), "unknown"));
    CHECK("version", rm_stats_version() != NULL && rm_stats_version()[0] != 0);
}

int main(void)
{
    layouts();
    suite_f64();
    suite_f32();
    metadata();
    printf("checks: %d\n", checks);
    return failures;
}
