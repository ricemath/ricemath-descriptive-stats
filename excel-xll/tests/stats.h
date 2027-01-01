/* Given reference inputs, when each statistical UDF is called, then its output
 * matches the C ABI field by field, and malformed ranges/options return Excel errors. */
#ifndef RICEMATH_XLL_STATS_TEST_H
#define RICEMATH_XLL_STATS_TEST_H
#include <stdlib.h>
#include <math.h>
static unsigned stats_checks;
static unsigned stats_failures;
static void stats_check(int ok, const char *name) {
    ++stats_checks;
    if (!ok) { ++stats_failures; fprintf(stderr, "XLL stats: %s failed\n", name); }
}
static XLOPER12 stats_range(XLOPER12 *cells, const double *v, size_t n, size_t cols) {
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
    XLOPER12 out = {.val.array = {cells, (int32_t)(cols == 0 ? 0 : n / cols), (int32_t)cols}, .xltype = xltypeMulti};
    return out;
}
static int stats_error(const XLOPER12 *out, int32_t code) {
    int32_t kind = rm_stats_error_kind(code);
    return out != NULL && out->xltype == xltypeErr && out->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
}
static int stats_equal(const XLOPER12 *out, const double *v, size_t n, int32_t code) {
    if (code != 0) { return stats_error(out, code); }
    if (out == NULL) { return 0; }
    const XLOPER12 *c = out;
    if (n != 1) {
        if (out->xltype != xltypeMulti || out->val.array.rows != 1 || out->val.array.columns != (int32_t)n) { return 0; }
        c = out->val.array.lparray;
    }
    for (size_t i = 0; i < n; ++i) {
        if (c[i].xltype != xltypeNum || !(c[i].val.num == v[i] || (isnan(c[i].val.num) && isnan(v[i])))) { return 0; }
    }
    return 1;
}
#define STATS_CALL(name, shape, arguments, expression, ...) { \
    typedef XLOPER12 *(WINAPI *StatsFn)(shape##_PARAMS); \
    StatsFn fn; LOAD_PROC(fn, dll, "xll_" #name); \
    stats_check(fn != NULL, #name " export"); \
    if (fn != NULL) { \
        int32_t code = (expression); \
        double wanted_fields[] = {__VA_ARGS__}; \
        const XLOPER12 *actual = fn arguments; \
        stats_check(stats_equal(actual, wanted_fields, sizeof wanted_fields / sizeof wanted_fields[0], code), #name); \
    } \
}
typedef struct { double x[4096]; double y[4096]; size_t nx; size_t ny; } StatsSamples;
static void stats_pairs(HMODULE dll, const StatsSamples *input) {
    XLOPER12 cx[4096]; XLOPER12 cy[4096];
    const double *x = input->x; const double *y = input->y; size_t nx = input->nx; size_t ny = input->ny;
    XLOPER12 rx = stats_range(cx, x, nx, nx); XLOPER12 ry = stats_range(cy, y, ny, ny);
    double scalar = 0; RmStatsFTestResult ft = {0}; RmStatsGroupComparison cmp = {0};
    RmStatsPairedComparison paired = {0}; RmStatsSampleSummary desc = {0}; double work[4096];
    STATS_CALL(cohen_d, XY, (&rx, &ry), rm_stats_cohen_d(x, nx, y, ny, &scalar, NULL), scalar);
    STATS_CALL(hedges_g, XY, (&rx, &ry), rm_stats_hedges_g(x, nx, y, ny, &scalar, NULL), scalar);
    STATS_CALL(f_test_variances, FT, (&rx, &ry), rm_stats_f_test_variances(x, nx, y, ny, &ft, NULL), ft.statistic, ft.df1, ft.df2, ft.p_less, ft.p_greater, ft.p_two_sided);
    STATS_CALL(compare_two_groups, CMP, (&rx, &ry, 0.95), rm_stats_compare_two_groups(x, nx, y, ny, 0.95, &cmp, NULL), (double)cmp.count_x, (double)cmp.count_y, cmp.mean_x, cmp.mean_y, cmp.difference, cmp.t, cmp.df, cmp.p_two_sided, cmp.difference_low, cmp.difference_high, cmp.cohen_d, cmp.hedges_g, cmp.g_low, cmp.g_high);
    STATS_CALL(describe_sample, DESC, (&rx, 0.95), rm_stats_describe_sample(x, nx, 0.95, work, nx, &desc, NULL), (double)desc.count, desc.mean, desc.variance, desc.std_dev, desc.std_error, desc.mean_low, desc.mean_high, desc.smallest, desc.q1, desc.median, desc.q3, desc.largest, desc.iqr, desc.skewness, (double)desc.has_skewness, desc.kurtosis, (double)desc.has_kurtosis);
    for (size_t small = 2; small < 4; ++small) {
        rx = stats_range(cx, x, small, small);
        STATS_CALL(describe_sample, DESC, (&rx, 0.95), rm_stats_describe_sample(x, small, 0.95, work, small, &desc, NULL), (double)desc.count, desc.mean, desc.variance, desc.std_dev, desc.std_error, desc.mean_low, desc.mean_high, desc.smallest, desc.q1, desc.median, desc.q3, desc.largest, desc.iqr, desc.skewness, (double)desc.has_skewness, desc.kurtosis, (double)desc.has_kurtosis);
    }
    size_t count = nx < ny ? nx : ny;
    ry = stats_range(cy, y, count, count); rx = stats_range(cx, x, count, count);
    STATS_CALL(compare_paired, PAI, (&rx, &ry, 0.95), rm_stats_compare_paired(x, count, y, count, 0.95, &paired, NULL), (double)paired.count, paired.mean_difference, paired.sd_difference, paired.t, paired.df, paired.p_two_sided, paired.difference_low, paired.difference_high, paired.effect_dz, paired.dz_low, paired.dz_high);
    rx.val.array.lparray[0].xltype = xltypeStr;
    typedef XLOPER12 *(WINAPI *PairFn)(XLOPER12 *, XLOPER12 *);
    PairFn fn; LOAD_PROC(fn, dll, "xll_cohen_d");
    if (fn != NULL) { const XLOPER12 *out = fn(&rx, &ry); stats_check(out->xltype == xltypeErr && out->val.err == xlerrValue, "text cell"); }
}
static void stats_groups(HMODULE dll, const StatsSamples *input) {
    double values[8192]; double sizes[2]; double means[2]; double sd[2]; double variance[2]; double work[16384]; size_t order[8192];
    size_t n[2] = {input->nx, input->ny}; size_t total = n[0] + n[1];
    memcpy(values, input->x, n[0] * sizeof(double)); memcpy(values + n[0], input->y, n[1] * sizeof(double));
    for (size_t i = 0; i < 2; ++i) {
        const double *data = i == 0 ? input->x : input->y; sizes[i] = (double)n[i];
        stats_check(rm_stats_mean(data, n[i], &means[i], NULL) == 0, "summary mean");
        stats_check(rm_stats_variance(data, n[i], 1, &variance[i], NULL) == 0, "summary variance"); sd[i] = sqrt(variance[i]);
    }
    XLOPER12 cv[8192]; XLOPER12 cn[2]; XLOPER12 cm[2]; XLOPER12 cs[2];
    XLOPER12 rv = stats_range(cv, values, total, total); XLOPER12 rn = stats_range(cn, sizes, 2, 2);
    XLOPER12 rm = stats_range(cm, means, 2, 2); XLOPER12 rs = stats_range(cs, sd, 2, 2);
    RmStatsAnovaResult an = {0}; RmStatsKruskalWallisResult kw = {0}; RmStatsBartlettResult bt = {0}; RmStatsLeveneResult lv = {0};
    STATS_CALL(anova_one_way, AN, (&rv, &rn), rm_stats_anova_one_way(values, total, n, 2, &an, NULL), an.ss_between, an.ss_within, an.ss_total, an.df_between, an.df_within, an.ms_between, an.ms_within, an.f, an.p_value, an.eta_squared, an.omega_squared);
    STATS_CALL(anova_one_way_from_summary, ANS, (&rn, &rm, &rs), rm_stats_anova_one_way_from_summary(n, means, sd, 2, &an, NULL), an.ss_between, an.ss_within, an.ss_total, an.df_between, an.df_within, an.ms_between, an.ms_within, an.f, an.p_value, an.eta_squared, an.omega_squared);
    STATS_CALL(bartlett, BT, (&rv, &rn), rm_stats_bartlett(values, total, n, 2, &bt, NULL), bt.statistic, bt.df, bt.p);
    STATS_CALL(brown_forsythe, BF, (&rv, &rn), rm_stats_brown_forsythe(values, total, n, 2, work, total, &lv, NULL), lv.statistic, lv.df1, lv.df2, lv.p);
    STATS_CALL(levene, LV, (&rv, &rn, 1, 0), rm_stats_levene(values, total, n, 2, 1, 0, work, total, &lv, NULL), lv.statistic, lv.df1, lv.df2, lv.p);
    STATS_CALL(kruskal_wallis, KW, (&rv, &rn), rm_stats_kruskal_wallis(values, total, n, 2, work, 2 * total, order, total, &kw, NULL), kw.h, kw.df, kw.p_value, kw.tie_correction);
    rs = stats_range(cs, variance, 2, 2);
    STATS_CALL(bartlett_from_summary, BTS, (&rn, &rs), rm_stats_bartlett_from_summary(n, variance, 2, &bt, NULL), bt.statistic, bt.df, bt.p);
    cn[0].val.num += 0.5;
    typedef XLOPER12 *(WINAPI *GroupFn)(XLOPER12 *, XLOPER12 *);
    GroupFn fn; LOAD_PROC(fn, dll, "xll_anova_one_way");
    if (fn != NULL) { const XLOPER12 *out = fn(&rv, &rn); stats_check(out->xltype == xltypeErr && out->val.err == xlerrNum, "fractional group size"); }
}
static void stats_categories(HMODULE dll, const double values[4]) {
    uint64_t counts[4]; double expected[4];
    for (size_t i = 0; i < 4; ++i) { counts[i] = (uint64_t)values[i]; }
    stats_check(rm_stats_expected_counts(counts, 2, 2, expected, 4, NULL) == 0, "expected reference");
    XLOPER12 cells[4]; XLOPER12 ecells[4]; XLOPER12 table = stats_range(cells, values, 4, 2);
    XLOPER12 re = stats_range(ecells, expected, 4, 4);
    RmStatsCategorical cat = {0}; RmStatsTestResult test = {0}; double scalar = 0; double out[4] = {0};
    STATS_CALL(chi_square_independence, CI, (&table, 0), rm_stats_chi_square_independence(counts, 2, 2, 0, &cat, NULL), cat.statistic, cat.df, cat.p_value, cat.min_expected);
    STATS_CALL(g_test_independence, GI, (&table), rm_stats_g_test_independence(counts, 2, 2, &cat, NULL), cat.statistic, cat.df, cat.p_value, cat.min_expected);
    STATS_CALL(cramers_v, CVS, (&table), rm_stats_cramers_v(counts, 2, 2, &scalar, NULL), scalar);
    STATS_CALL(phi_coefficient, PHI, (&table), rm_stats_phi_coefficient(counts[0], counts[1], counts[2], counts[3], &scalar, NULL), scalar);
    STATS_CALL(expected_counts, EC, (&table), rm_stats_expected_counts(counts, 2, 2, out, 4, NULL), out[0], out[1], out[2], out[3]);
    STATS_CALL(chi_square_gof_uniform, CU, (&table), rm_stats_chi_square_gof_uniform(counts, 4, &cat, NULL), cat.statistic, cat.df, cat.p_value, cat.min_expected);
    STATS_CALL(chi_square_gof, CG, (&table, &re, 0), rm_stats_chi_square_gof(counts, 4, expected, 4, 0, &cat, NULL), cat.statistic, cat.df, cat.p_value, cat.min_expected);
    STATS_CALL(g_test_gof, GG, (&table, &re, 0), rm_stats_g_test_gof(counts, 4, expected, 4, 0, &cat, NULL), cat.statistic, cat.df, cat.p_value, cat.min_expected);
    XLOPER12 discordant = stats_range(cells, values + 1, 2, 2);
    STATS_CALL(mcnemar, MC, (&discordant, 1), rm_stats_mcnemar(counts[1], counts[2], 1, &test, NULL), test.statistic, test.p_value);
    cells[0].val.num = -1;
    typedef XLOPER12 *(WINAPI *CountFn)(XLOPER12 *);
    CountFn fn; LOAD_PROC(fn, dll, "xll_chi_square_gof_uniform");
    if (fn != NULL) { const XLOPER12 *bad = fn(&discordant); stats_check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "negative count"); }
}
static void stats_adjust(HMODULE dll, const double *p) {
    XLOPER12 cells[4]; XLOPER12 rp = stats_range(cells, p, 4, 4);
    double out[4]; uint8_t flags[4]; size_t work[4]; size_t count;
    for (int32_t method = 0; method < 7; ++method) {
        STATS_CALL(p_adjust, PA, (&rp, (double)method), rm_stats_p_adjust(p, 4, method, out, 4, work, 4, NULL), out[0], out[1], out[2], out[3]);
        STATS_CALL(reject, REJ, (&rp, 0.05, (double)method), rm_stats_reject(p, 4, 0.05, method, flags, 4, work, 4, &count, NULL), flags[0], flags[1], flags[2], flags[3], (double)count);
    }
    typedef XLOPER12 *(WINAPI *AdjustFn)(XLOPER12 *, double);
    AdjustFn fn; LOAD_PROC(fn, dll, "xll_p_adjust");
    if (fn != NULL) { const XLOPER12 *bad = fn(&rp, 0.5); stats_check(bad->xltype == xltypeErr && bad->val.err == xlerrNum, "fractional method"); }
}
static size_t stats_list(char *text, double *v) {
    size_t n = 0; char *end = text;
    while (n < 4096 && *text != '\0') {
        v[n] = strtod(text, &end); if (end == text) { return 0; } ++n;
        if (*end != ',') { break; } text = end + 1;
    }
    return n;
}
static void stats_replay_samples(HMODULE dll) {
    FILE *file = fopen("tests/data/t_tests.tsv", "r");
    if (file == NULL) { stats_check(0, "sample replay file"); return; }
    char line[65536]; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "cohen_d\t", 8) != 0) { continue; }
        char *x = strchr(line, '\t') + 1; char *y = strchr(x, '\t'); if (y == NULL) { continue; } *y++ = '\0';
        char *end = strchr(y, '\t'); if (end == NULL) { continue; } *end = '\0';
        StatsSamples input; input.nx = stats_list(x, input.x); input.ny = stats_list(y, input.y);
        if (input.nx < 4 || input.ny < 4) { continue; }
        stats_pairs(dll, &input); stats_groups(dll, &input); ++rows;
    }
    (void)fclose(file); stats_check(rows > 0, "sample replay coverage");
}
#include "t_tests.h"
static unsigned check_stats(HMODULE dll) {
    t_replay(dll); t_edges(dll);
    stats_replay_samples(dll);
    FILE *file = fopen("tests/fixtures/categorical.tsv", "r");
    if (file == NULL) { stats_check(0, "categorical replay file"); return stats_failures; }
    char line[4096]; double p[4]; size_t np = 0; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "indep\t2,2,", 10) != 0) { continue; }
        double v[4096]; if (stats_list(line + 6, v) != 7) { continue; }
        stats_categories(dll, v + 2); ++rows;
        const char *at = strchr(line, '\t');
        for (unsigned i = 0; i < 3 && at != NULL; ++i) { at = strchr(at + 1, '\t'); }
        if (at != NULL && np < 4) { p[np++] = strtod(at + 1, NULL); }
    }
    (void)fclose(file); stats_check(rows > 0, "categorical coverage");
    stats_check(np == 4, "p-value replay coverage"); if (np == 4) { stats_adjust(dll, p); }
    printf("XLL stats: %u checks; %u failures\n", stats_checks, stats_failures);
    return stats_failures;
}
#undef STATS_CALL
#endif
