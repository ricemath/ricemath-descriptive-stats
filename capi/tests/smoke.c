/* C99 smoke test of the static library: layouts, values, error codes and the detail struct. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_descriptive_stats.h"

static int failures = 0;
static int checks = 0;

static void record(const char *name, int ok)
{
    checks++;
    if (ok == 0) {
        printf("FAIL: %s\n", name);
        failures = 1;
    }
}

/* One macro writes the check of every type: the values are compared as double. */
#define CHECK(name, cond) record(name, (cond))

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

/* Writes the value checks of one float type; SUF is the function name suffix. */
#define VALUES(NAME, T, SUF)                                                              \
    static void NAME(void)                                                                \
    {                                                                                     \
        const T x[5] = {1, 2, 3, 4, 5};                                                   \
        const T w[5] = {1, 1, 1, 1, 1};                                                   \
        T m[5] = {5, 1, 4, 2, 3};                                                         \
        T v = 0;                                                                          \
        RmStatsErrorDetail d;                                                             \
        memset(&d, 0x7f, sizeof d);                                                       \
        CHECK("mean" #SUF " code", rm_stats_mean##SUF(x, 5, &v, &d) == 0);                \
        CHECK("mean" #SUF " value", (double)v == 3.0);                                    \
        CHECK("mean" #SUF " detail cleared", d.code == 0);                                \
        CHECK("mean" #SUF " set cleared", d.set == 0);                                    \
        CHECK("variance" #SUF " code", rm_stats_variance##SUF(x, 5, 1, &v, NULL) == 0);   \
        CHECK("variance" #SUF " value", (double)v == 2.5);                                \
        CHECK("median" #SUF " code", rm_stats_median##SUF(m, 5, &v, &d) == 0);            \
        CHECK("median" #SUF " value", (double)v == 3.0);                                  \
        CHECK("sort_values" #SUF " code", rm_stats_sort_values##SUF(m, 5, &d) == 0);      \
        CHECK("sort_values" #SUF " first", (double)m[0] == 1.0);                          \
        CHECK("sort_values" #SUF " last", (double)m[4] == 5.0);                           \
        CHECK("quantile_sorted" #SUF " code",                                             \
              rm_stats_quantile_sorted##SUF(m, 5, 0.5, 6, &v, &d) == 0);                  \
        CHECK("quantile_sorted" #SUF " value", (double)v == 3.0);                         \
        CHECK("weighted_mean" #SUF " code", rm_stats_weighted_mean##SUF(x, 5, w, 5, &v, &d) == 0); \
        CHECK("weighted_mean" #SUF " value", (double)v == 3.0);                           \
        CHECK("kendall_tau_b" #SUF " code", rm_stats_kendall_tau_b##SUF(x, 5, x, 5, &v, &d) == 0); \
        CHECK("kendall_tau_b" #SUF " value", (double)v == 1.0);                           \
        CHECK("skewness" #SUF " code", rm_stats_skewness##SUF(x, 5, 1, &v, &d) == 0);     \
        CHECK("skewness" #SUF " value", (double)v == 0.0);                                \
    }

/* Writes the location and scale checks of one float type. */
#define SPREAD(NAME, T, SUF)                                                              \
    static void NAME(void)                                                                \
    {                                                                                     \
        const T x[5] = {1, 2, 3, 4, 5};                                                   \
        T m[5] = {1, 2, 3, 4, 5};                                                         \
        T scratch[64];                                                                    \
        T v = 0;                                                                          \
        RmStatsErrorDetail d;                                                             \
        CHECK("trimmed_mean" #SUF " code", rm_stats_trimmed_mean##SUF(m, 5, 0.25, &v, &d) == 0); \
        CHECK("trimmed_mean" #SUF " value", (double)v == 3.0);                            \
        CHECK("winsorized_mean" #SUF " code",                                             \
              rm_stats_winsorized_mean##SUF(m, 5, 0.25, &v, &d) == 0);                    \
        CHECK("winsorized_mean" #SUF " value", (double)v == 3.0);                         \
        CHECK("hodges_lehmann" #SUF " code",                                              \
              rm_stats_hodges_lehmann##SUF(x, 5, scratch, 64, &v, &d) == 0);              \
        CHECK("hodges_lehmann" #SUF " value", (double)v == 3.0);                          \
        CHECK("hodges_lehmann_shift" #SUF " code",                                        \
              rm_stats_hodges_lehmann_shift##SUF(x, 5, x, 5, scratch, 64, &v, &d) == 0);  \
        CHECK("hodges_lehmann_shift" #SUF " value", (double)v == 0.0);                    \
        CHECK("quantile" #SUF " code", rm_stats_quantile##SUF(m, 5, 0.5, 6, &v, &d) == 0); \
        CHECK("quantile" #SUF " value", (double)v == 3.0);                                \
        CHECK("iqr" #SUF " code", rm_stats_iqr##SUF(m, 5, 6, &v, &d) == 0);               \
        CHECK("iqr" #SUF " value", (double)v == 2.0);                                     \
        CHECK("mad" #SUF " code", rm_stats_mad##SUF(m, 5, scratch, 64, &v, &d) == 0);     \
        CHECK("mad" #SUF " value", (double)v == 1.0);                                     \
        CHECK("mad_normal" #SUF " code", rm_stats_mad_normal##SUF(m, 5, scratch, 64, &v, &d) == 0); \
        CHECK("sn" #SUF " code", rm_stats_sn##SUF(x, 5, scratch, 64, &v, &d) == 0);       \
        CHECK("qn" #SUF " code", rm_stats_qn##SUF(x, 5, scratch, 64, &v, &d) == 0);       \
    }

/* Writes the test and weighted checks of one float type; the results are in range. */
#define TESTS(NAME, T, SUF, RES, INT)                                                     \
    static void NAME(void)                                                                \
    {                                                                                     \
        const T x[5] = {1, 2, 3, 4, 5};                                                   \
        const T y[5] = {2, 4, 5, 4, 5};                                                   \
        const T w[5] = {1, 1, 1, 1, 1};                                                   \
        T scratch[64];                                                                    \
        T v = 0;                                                                          \
        size_t order[5];                                                                  \
        T ranks[5];                                                                       \
        const uint64_t table[4] = {3, 1, 1, 3};                                           \
        RES r;                                                                            \
        INT iv;                                                                           \
        RmStatsErrorDetail d;                                                             \
        CHECK("rank" #SUF " code", rm_stats_rank##SUF(y, 5, 0, order, 5, 5, ranks, &d) == 0); \
        CHECK("rank" #SUF " value", (double)ranks[0] == 1.0);                             \
        CHECK("pearson" #SUF " code", rm_stats_pearson##SUF(x, 5, y, 5, &v, &d) == 0);    \
        CHECK("pearson" #SUF " value", fabs((double)v - 0.7745966692) < 1e-5);            \
        CHECK("pearson_test" #SUF " code", rm_stats_pearson_test##SUF(x, 5, y, 5, 0, &r, &d) == 0); \
        CHECK("pearson_test" #SUF " p_value", (double)r.p_value < 1.0);                   \
        CHECK("spearman" #SUF " code", rm_stats_spearman##SUF(x, 5, y, 5, scratch, 64, &v, &d) == 0); \
        CHECK("spearman_test" #SUF " code",                                               \
              rm_stats_spearman_test##SUF(x, 5, y, 5, 0, scratch, 64, &r, &d) == 0);      \
        CHECK("kendall_tau_b_merge" #SUF " code",                                         \
              rm_stats_kendall_tau_b_merge##SUF(x, 5, x, 5, scratch, 64, &v, &d) == 0);   \
        CHECK("kendall_tau_b_merge" #SUF " value", (double)v == 1.0);                     \
        CHECK("fisher_exact" #SUF " code", rm_stats_fisher_exact##SUF(table, 0, &r, &d) == 0); \
        CHECK("fisher_conditional_odds_ratio" #SUF " code",                               \
              rm_stats_fisher_conditional_odds_ratio##SUF(table, &v, &d) == 0);           \
        CHECK("fisher_odds_ratio_interval" #SUF " code",                                  \
              rm_stats_fisher_odds_ratio_interval##SUF(table, 0.5, 0, &iv, &d) == 0);     \
        CHECK("fisher_odds_ratio_interval" #SUF " order", iv.lower < iv.upper);           \
        CHECK("mann_whitney" #SUF " code",                                                \
              rm_stats_mann_whitney##SUF(x, 5, y, 5, 0, 1, 1, scratch, 64, &r, &d) == 0); \
        CHECK("kurtosis" #SUF " code", rm_stats_kurtosis##SUF(x, 5, 1, &v, &d) == 0);     \
        CHECK("weighted_variance" #SUF " code",                                           \
              rm_stats_weighted_variance##SUF(x, 5, w, 5, &v, &d) == 0);                  \
        CHECK("weighted_variance_frequency" #SUF " code",                                 \
              rm_stats_weighted_variance_frequency##SUF(x, 5, w, 5, &v, &d) == 0);        \
        CHECK("weighted_variance_reliability" #SUF " code",                               \
              rm_stats_weighted_variance_reliability##SUF(x, 5, w, 5, &v, &d) == 0);      \
        CHECK("weighted_quantile_sorted" #SUF " code",                                    \
              rm_stats_weighted_quantile_sorted##SUF(x, 5, w, 5, 0.5, &v, &d) == 0);      \
        CHECK("wilcoxon" #SUF " code",                                                    \
              rm_stats_wilcoxon##SUF(x, 5, 0, 0, 0, 0, scratch, 64, &r, &d) == 0);        \
    }

/* Writes the weighted median and quantile checks; both inputs are reordered. */
#define REORDER(NAME, T, SUF)                                                             \
    static void NAME(void)                                                                \
    {                                                                                     \
        T m[5] = {1, 2, 3, 4, 5};                                                         \
        T w[5] = {1, 1, 1, 1, 1};                                                         \
        T v = 0;                                                                          \
        RmStatsErrorDetail d;                                                             \
        CHECK("weighted_quantile" #SUF " code",                                           \
              rm_stats_weighted_quantile##SUF(m, 5, w, 5, 0.5, &v, &d) == 0);             \
        CHECK("weighted_median" #SUF " code",                                             \
              rm_stats_weighted_median##SUF(m, 5, w, 5, &v, &d) == 0);                    \
    }

/* Writes the error checks: one per module with the full code, field, reason and set. */
#define ERRORS(NAME, T, SUF, RES, INT)                                                    \
    static void NAME(void)                                                                \
    {                                                                                     \
        T m[5] = {1, 2, 3, 4, 5};                                                         \
        T scratch[64];                                                                    \
        T v = 0;                                                                          \
        const uint64_t table[4] = {3, 1, 1, 3};                                           \
        RES r;                                                                            \
        INT iv;                                                                           \
        RmStatsErrorDetail d;                                                             \
        CHECK("pearson_test" #SUF " code", rm_stats_pearson_test##SUF(m, 1, m, 1, 0, &r, &d) == 257); \
        CHECK("pearson_test" #SUF " detail code", d.code == 257);                         \
        CHECK("pearson_test" #SUF " detail set", d.set == 0);                             \
        CHECK("pearson_test" #SUF " detail field", text_is(d.field, "x"));                \
        CHECK("pearson_test" #SUF " detail reason", text_is(d.reason, "has too few values")); \
        CHECK("mean" #SUF " code", rm_stats_mean##SUF(m, 0, &v, &d) == 257);              \
        CHECK("mean" #SUF " field", text_is(d.field, "data"));                            \
        CHECK("fisher interval code",                                                     \
              rm_stats_fisher_odds_ratio_interval##SUF(table, 2.0, 0, &iv, &d) == 513);   \
        CHECK("fisher interval field", text_is(d.field, "confidence"));                   \
        CHECK("fisher interval reason", text_is(d.reason, "must be finite and in (0, 1)")); \
        CHECK("quantile" #SUF " bad kind code", rm_stats_quantile##SUF(m, 5, 0.5, 99, &v, &d) == 1025); \
        CHECK("quantile" #SUF " bad kind field", text_is(d.field, "kind"));               \
        CHECK("median" #SUF " null detail", rm_stats_median##SUF(m, 0, &v, NULL) == 257); \
        CHECK("wilcoxon" #SUF " code",                                                    \
              rm_stats_wilcoxon##SUF(m, 0, 0, 0, 0, 0, scratch, 64, &r, &d) == 257);      \
        CHECK("wilcoxon" #SUF " field", text_is(d.field, "data"));                        \
        CHECK("mad" #SUF " code", rm_stats_mad##SUF(m, 0, scratch, 64, &v, &d) == 257);   \
        CHECK("trimmed_mean" #SUF " code", rm_stats_trimmed_mean##SUF(m, 0, 0.25, &v, &d) == 257); \
    }

/* Writes the null out checks: the null pointer code at its position, and no write. */
#define NULLS(NAME, T, SUF, RES)                                                          \
    static void NAME(void)                                                                \
    {                                                                                     \
        const T x[5] = {1, 2, 3, 4, 5};                                                   \
        const uint64_t table[4] = {3, 1, 1, 3};                                           \
        RmStatsErrorDetail d;                                                             \
        CHECK("mean" #SUF " null out", rm_stats_mean##SUF(x, 5, NULL, &d) == 771);        \
        CHECK("mean" #SUF " null out field", text_is(d.field, "out"));                    \
        CHECK("mean" #SUF " null out reason", text_is(d.reason, "the pointer is null"));  \
        CHECK("mean" #SUF " null out and detail", rm_stats_mean##SUF(x, 5, NULL, NULL) == 771); \
        CHECK("pearson_test" #SUF " null out",                                            \
              rm_stats_pearson_test##SUF(x, 5, x, 5, 0, NULL, &d) == 1539);               \
        CHECK("fisher_exact" #SUF " null out", rm_stats_fisher_exact##SUF(table, 0, NULL, &d) == 771); \
    }

VALUES(values_f64, double, )
VALUES(values_f32, float, _f32)
SPREAD(spread_f64, double, )
SPREAD(spread_f32, float, _f32)
TESTS(tests_f64, double, , RmStatsTestResult, RmStatsInterval)
TESTS(tests_f32, float, _f32, RmStatsTestResultF32, RmStatsIntervalF32)
REORDER(reorder_f64, double, )
REORDER(reorder_f32, float, _f32)
ERRORS(errors_f64, double, , RmStatsTestResult, RmStatsInterval)
ERRORS(errors_f32, float, _f32, RmStatsTestResultF32, RmStatsIntervalF32)
NULLS(nulls_f64, double, , RmStatsTestResult)
NULLS(nulls_f32, float, _f32, RmStatsTestResultF32)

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
    CHECK("version", rm_stats_version()[0] != 0);
}

int main(void)
{
    layouts();
    values_f64();
    values_f32();
    spread_f64();
    spread_f32();
    tests_f64();
    tests_f32();
    reorder_f64();
    reorder_f32();
    errors_f64();
    errors_f32();
    nulls_f64();
    nulls_f32();
    metadata();
    printf("checks: %d\n", checks);
    return failures;
}
