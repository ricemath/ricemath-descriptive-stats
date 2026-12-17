/* Prints the C library's own results for the functions that have no fixture rows.
 * The tests of the R package compare with them. Line: name, precision, values. */
#include <stdio.h>
#include "ricemath_descriptive_stats.h"

#define CHECK(call) do { if ((call) != RM_STATS_OK) { fprintf(stderr, "failed: %s\n", #call); return 1; } } while (0)
#define ONE(name, a) printf("%s\t%d\t%.17g\n", name, single, (double)(a))
#define TWO(name, a, b) printf("%s\t%d\t%.17g\t%.17g\n", name, single, (double)(a), (double)(b))

#define RUN(FN, T, RES, IVL, N)                                                       \
    static int FN(void) {                                                             \
        const int single = sizeof(T) == sizeof(float);                                \
        const T x[6] = {1, 4, 2, 8, 5, 7}, y[6] = {2, 3, 1, 9, 7, 6};                 \
        const T w[6] = {1, 2, 1, 3, 1, 2}, sorted[6] = {1, 2, 4, 5, 7, 8};            \
        const uint64_t table[4] = {3, 1, 2, 4};                                       \
        T s[64], d[6], dw[6], v;                                                      \
        RES t;                                                                        \
        IVL ci;                                                                       \
        CHECK(N(pearson_test)(x, 6, y, 6, 1, &t, NULL));                              \
        TWO("pearson_test", t.statistic, t.p_value);                                  \
        CHECK(N(spearman_test)(x, 6, y, 6, 2, s, 64, &t, NULL));                      \
        TWO("spearman_test", t.statistic, t.p_value);                                 \
        CHECK(N(kendall_tau_b_merge)(x, 6, y, 6, s, 64, &v, NULL));                   \
        ONE("kendall_tau_b_merge", v);                                                \
        CHECK(N(fisher_conditional_odds_ratio)(table, &v, NULL));                     \
        ONE("fisher_conditional_odds_ratio", v);                                      \
        CHECK(N(fisher_odds_ratio_interval)(table, (T)0.9, 0, &ci, NULL));            \
        TWO("fisher_odds_ratio_interval", ci.lower, ci.upper);                        \
        CHECK(N(hodges_lehmann_shift)(x, 6, y, 6, s, 64, &v, NULL));                  \
        ONE("hodges_lehmann_shift", v);                                               \
        CHECK(N(weighted_variance_frequency)(x, 6, w, 6, &v, NULL));                  \
        ONE("weighted_variance_frequency", v);                                        \
        CHECK(N(weighted_variance_reliability)(x, 6, w, 6, &v, NULL));                \
        ONE("weighted_variance_reliability", v);                                      \
        for (int i = 0; i < 6; i++) { d[i] = x[i]; dw[i] = w[i]; }                    \
        CHECK(N(weighted_quantile)(d, 6, dw, 6, (T)0.3, &v, NULL));                   \
        ONE("weighted_quantile", v);                                                  \
        CHECK(N(weighted_quantile_sorted)(sorted, 6, w, 6, (T)0.7, &v, NULL));        \
        ONE("weighted_quantile_sorted", v);                                           \
        for (int i = 0; i < 6; i++) { d[i] = x[i]; dw[i] = w[i]; }                    \
        CHECK(N(weighted_median)(d, 6, dw, 6, &v, NULL));                             \
        ONE("weighted_median", v);                                                    \
        return 0;                                                                     \
    }

#define F64(name) rm_stats_##name
#define F32(name) rm_stats_##name##_f32
RUN(run_f64, double, RmStatsTestResult, RmStatsInterval, F64)
RUN(run_f32, float, RmStatsTestResultF32, RmStatsIntervalF32, F32)

int main(void) { return run_f64() || run_f32(); }
