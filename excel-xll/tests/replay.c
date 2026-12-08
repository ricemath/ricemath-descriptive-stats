/* Replay the native f64 results through loaded Excel entry points. */
#include "xll_abi.h"
#include "ricemath_descriptive_stats.h"
#include <stdio.h>
#include <stdint.h>
#include <string.h>
#include <minwindef.h>
#include <libloaderapi.h>
#define UDF(name, id, shape, help)
#include "udf_list.h"
#undef UDF
unsigned replay(HMODULE dll, const char *path);
#include <stdlib.h>
#include <inttypes.h>
#include <math.h>
static const char *const replay_names[] = {
    "pearson_test", "spearman_test", "pearson", "spearman", "kendall_tau_b", "kendall_tau_b_merge",
    "fisher_exact", "fisher_conditional_odds_ratio", "fisher_odds_ratio_interval", "mann_whitney",
    "mean", "variance", "skewness", "kurtosis", "weighted_mean", "weighted_variance",
    "weighted_variance_frequency", "weighted_variance_reliability", "sort_values", "median", "rank",
    "trimmed_mean", "winsorized_mean", "hodges_lehmann", "hodges_lehmann_shift", "quantile",
    "quantile_sorted", "iqr", "weighted_quantile", "weighted_quantile_sorted", "weighted_median",
    "mad", "mad_normal", "sn", "qn", "wilcoxon"
};
static size_t bit_list(char *text, double *values, size_t capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0; char *end = text;
    while (*end != '\0' && n < capacity) {
        char *start = end; uint64_t bits = strtoull(start, &end, 16);
        if (end == start || (*end != ',' && *end != '\0')) { return capacity + 1; }
        memcpy(&values[n++], &bits, sizeof bits);
        if (*end == ',') { ++end; }
    }
    return *end == '\0' ? n : capacity + 1;
}
static XLOPER12 replay_range(XLOPER12 *cells, const double *values, size_t n) {
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values == NULL ? 0 : values[i]; }
    XLOPER12 range = {.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti}; return range;
}
static int replay_equal(const XLOPER12 *out, const double *expected, size_t n, int status) {
    if (out == NULL) { return 0; }
    if (status != 0) { int kind = rm_stats_error_kind(status); return out->xltype == xltypeErr && out->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    const XLOPER12 *cells = out; size_t count = 1;
    if (out->xltype == xltypeMulti) {
        if (out->val.array.rows != 1 || out->val.array.columns < 0) { return 0; }
        count = (size_t)out->val.array.columns; cells = out->val.array.lparray;
    }
    if (count != n || cells == NULL) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        uint64_t actual = 0; uint64_t want = 0;
        if (cells[i].xltype != xltypeNum) { return 0; }
        memcpy(&actual, &cells[i].val.num, sizeof actual); memcpy(&want, &expected[i], sizeof want);
        if (actual != want) { return 0; }
    }
    return 1;
}
/* The packed format ends with options; paired slices start with the first length. */
typedef struct { size_t nx; size_t ny; size_t ns; double *v; double *data; double *weights; XLOPER12 x; XLOPER12 y; XLOPER12 s; XLOPER12 *cells; } ReplayInput;
static int prepare(ReplayInput *in, unsigned fn, double *args, size_t n) {
    static const unsigned options[] = {1,1,0,0,0,0,1,0,2,3,0,1,1,1,0,0,0,0,0,0,1,1,1,0,0,2,2,1,1,1,0,0,0,0,0,4};
    if (fn >= 36 || n < options[fn]) { return 0; }
    size_t data = n - options[fn]; size_t offset = 0;
    in->nx = data; in->v = args + data;
    int paired = fn <= 5 || fn == 9 || (fn >= 14 && fn <= 17) || fn == 24 || (fn >= 28 && fn <= 30);
    if (paired) {
        if (data == 0 || !(args[0] >= 0 && args[0] <= (double)(data - 1)) || floor(args[0]) != args[0]) { return 0; }
        in->nx = (size_t)args[0]; in->ny = data - in->nx - 1; offset = 1;
    }
    if (fn >= 6 && fn <= 8) {
        if (data != 4) { return 0; }
        for (size_t i = 0; i < 4; ++i) { uint64_t bits = 0; memcpy(&bits, &args[i], sizeof bits); args[i] = (double)bits; }
    }
    in->ns = in->nx * (in->nx + in->ny + 1) + in->ny + 3 * in->nx + 1;
    if (in->ns > 4194304) { return 0; }
    in->cells = calloc(in->nx + in->ny + in->ns + 3, sizeof *in->cells);
    if (in->cells == NULL) { return 0; }
    in->data = args + offset; in->weights = args + offset + in->nx;
    in->x = replay_range(in->cells, in->data, in->nx);
    in->y = replay_range(in->cells + in->nx, args + offset + in->nx, in->ny);
    in->s = replay_range(in->cells + in->nx + in->ny, NULL, in->ns); return 1;
}
static int c_equal(unsigned fn, const ReplayInput *in, double *x, double *y, const XLOPER12 *out) {
    double *scratch = calloc(in->ns + in->nx + 3, sizeof *scratch); size_t *order = calloc(in->nx + 1, sizeof *order);
    if (scratch == NULL || order == NULL) { free(scratch); free(order); return 0; }
    double *r = scratch + in->ns; const double *v = in->v; RmStatsTestResult test = {0,0}; RmStatsInterval interval = {0,0};
    uint64_t table[4] = {0};
    if (fn >= 6 && fn <= 8) { for (size_t i = 0; i < 4; ++i) { table[i] = (uint64_t)x[i]; } }
    int32_t code = 0; size_t count = 1;
    switch (fn) {
    case 0: code = rm_stats_pearson_test(x, in->nx,y, in->ny,(int32_t)v[0],&test, NULL); r[0] = test.statistic; r[1] = test.p_value; count = 2; break;
    case 1: code = rm_stats_spearman_test(x, in->nx,y, in->ny,(int32_t)v[0],scratch, in->ns,&test, NULL); r[0] = test.statistic; r[1] = test.p_value; count = 2; break;
    case 2: code = rm_stats_pearson(x, in->nx,y, in->ny,r, NULL); break;
    case 3: code = rm_stats_spearman(x, in->nx,y, in->ny,scratch, in->ns,r, NULL); break;
    case 4: code = rm_stats_kendall_tau_b(x, in->nx,y, in->ny,r, NULL); break;
    case 5: code = rm_stats_kendall_tau_b_merge(x, in->nx,y, in->ny,scratch, in->ns,r, NULL); break;
    case 6: code = rm_stats_fisher_exact(table,(int32_t)v[0],&test, NULL); r[0] = test.statistic; r[1] = test.p_value; count = 2; break;
    case 7: code = rm_stats_fisher_conditional_odds_ratio(table,r, NULL); break;
    case 8: code = rm_stats_fisher_odds_ratio_interval(table,v[0],(int32_t)v[1],&interval, NULL); r[0] = interval.lower; r[1] = interval.upper; count = 2; break;
    case 9: code = rm_stats_mann_whitney(x, in->nx,y, in->ny,(int32_t)v[0],(int32_t)v[1],(int32_t)v[2],scratch, in->ns,&test, NULL); r[0] = test.statistic; r[1] = test.p_value; count = 2; break;
    case 10: code = rm_stats_mean(x, in->nx,r, NULL); break;
    case 11: code = rm_stats_variance(x, in->nx,(int32_t)v[0],r, NULL); break;
    case 12: code = rm_stats_skewness(x, in->nx,(int32_t)v[0],r, NULL); break;
    case 13: code = rm_stats_kurtosis(x, in->nx,(int32_t)v[0],r, NULL); break;
    case 14: code = rm_stats_weighted_mean(x, in->nx,y, in->ny,r, NULL); break;
    case 15: code = rm_stats_weighted_variance(x, in->nx,y, in->ny,r, NULL); break;
    case 16: code = rm_stats_weighted_variance_frequency(x, in->nx,y, in->ny,r, NULL); break;
    case 17: code = rm_stats_weighted_variance_reliability(x, in->nx,y, in->ny,r, NULL); break;
    case 18: code = rm_stats_sort_values(x, in->nx, NULL); r = x; count = in->nx; break;
    case 19: code = rm_stats_median(x, in->nx,r, NULL); break;
    case 20: code = rm_stats_rank(x, in->nx,(int32_t)v[0],order,in->nx,in->nx,r, NULL); count = in->nx; break;
    case 21: code = rm_stats_trimmed_mean(x, in->nx,v[0],r, NULL); break;
    case 22: code = rm_stats_winsorized_mean(x, in->nx,v[0],r, NULL); break;
    case 23: code = rm_stats_hodges_lehmann(x, in->nx,scratch, in->ns,r, NULL); break;
    case 24: code = rm_stats_hodges_lehmann_shift(x, in->nx,y, in->ny,scratch, in->ns,r, NULL); break;
    case 25: code = rm_stats_quantile(x, in->nx,v[0],(int32_t)v[1],r, NULL); break;
    case 26: code = rm_stats_quantile_sorted(x, in->nx,v[0],(int32_t)v[1],r, NULL); break;
    case 27: code = rm_stats_iqr(x, in->nx,(int32_t)v[0],r, NULL); break;
    case 28: code = rm_stats_weighted_quantile(x, in->nx,y, in->ny,v[0],r, NULL); break;
    case 29: code = rm_stats_weighted_quantile_sorted(x, in->nx,y, in->ny,v[0],r, NULL); break;
    case 30: code = rm_stats_weighted_median(x, in->nx,y, in->ny,r, NULL); break;
    case 31: code = rm_stats_mad(x, in->nx,scratch, in->ns,r, NULL); break;
    case 32: code = rm_stats_mad_normal(x, in->nx,scratch, in->ns,r, NULL); break;
    case 33: code = rm_stats_sn(x, in->nx,scratch, in->ns,r, NULL); break;
    case 34: code = rm_stats_qn(x, in->nx,scratch, in->ns,r, NULL); break;
    case 35: code = rm_stats_wilcoxon(x, in->nx,(int32_t)v[0],(int32_t)v[1],(int32_t)v[2],(int32_t)v[3],scratch, in->ns,&test, NULL); r[0] = test.statistic; r[1] = test.p_value; count = 2; break;
    default: code = RM_STATS_UNKNOWN_ERROR; break;
    }
    for (size_t i = 0; i < count; ++i) { if (isnan(r[i])) { r[i] = NAN; } }
    int equal = code == 0 && replay_equal(out, r, count, 0); free(scratch); free(order); return equal;
}
static int replay_call(HMODULE dll, unsigned fn, double *args, size_t n, const double *expected, size_t ne, int status) {
    ReplayInput in = {0};
    if (!prepare(&in, fn, args, n)) { return 0; }
    XLOPER12 x = in.x; XLOPER12 y = in.y; XLOPER12 s = in.s; double *v = in.v;
    const XLOPER12 *out = NULL;
    char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_names[fn]);
    if (GetProcAddress(dll, procedure) == NULL) { free(in.cells); return 0; }
#define INVOKE(shape, ...) { typedef XLOPER12 *(WINAPI *Fn)(shape##_PARAMS); Fn udf; LOAD_PROC(udf, dll, procedure); out = udf(__VA_ARGS__); }
        switch (fn) {
        case 0: INVOKE(XYA, &x, &y, v[0]); break;
        case 1: INVOKE(XYAS, &x, &y, v[0], &s); break;
        case 2: INVOKE(XY, &x, &y); break;
        case 3: INVOKE(XYS, &x, &y, &s); break;
        case 4: INVOKE(XY, &x, &y); break;
        case 5: INVOKE(XYS, &x, &y, &s); break;
        case 6: INVOKE(TA, &x, v[0]); break;
        case 7: INVOKE(T, &x); break;
        case 8: INVOKE(TCA, &x, v[0], v[1]); break;
        case 9: INVOKE(MW, &x, &y, v[0], v[1], v[2], &s); break;
        case 10: INVOKE(X, &x); break;
        case 11: INVOKE(XB, &x, v[0]); break;
        case 12: INVOKE(XB, &x, v[0]); break;
        case 13: INVOKE(XB, &x, v[0]); break;
        case 14: INVOKE(XY, &x, &y); break;
        case 15: INVOKE(XY, &x, &y); break;
        case 16: INVOKE(XY, &x, &y); break;
        case 17: INVOKE(XY, &x, &y); break;
        case 18: INVOKE(SORT, &x); break;
        case 19: INVOKE(X, &x); break;
        case 20: s.val.array.columns = (int32_t)in.nx; INVOKE(RANK, &x, v[0], &s, &x); break;
        case 21: INVOKE(XP, &x, v[0]); break;
        case 22: INVOKE(XP, &x, v[0]); break;
        case 23: INVOKE(XS, &x, &s); break;
        case 24: INVOKE(XYS, &x, &y, &s); break;
        case 25: INVOKE(XPK, &x, v[0], v[1]); break;
        case 26: INVOKE(XPK, &x, v[0], v[1]); break;
        case 27: INVOKE(XB, &x, v[0]); break;
        case 28: INVOKE(XYP, &x, &y, v[0]); break;
        case 29: INVOKE(XYP, &x, &y, v[0]); break;
        case 30: INVOKE(XY, &x, &y); break;
        case 31: INVOKE(XS, &x, &s); break;
        case 32: INVOKE(XS, &x, &s); break;
        case 33: INVOKE(XS, &x, &s); break;
        case 34: INVOKE(XS, &x, &s); break;
        case 35: INVOKE(WX, &x, v[0], v[1], v[2], v[3], &s); break;
        default: break;
        }
#undef INVOKE
    int equal = replay_equal(out, expected, ne, status);
    if (equal && status == 0) { equal = c_equal(fn, &in, in.data, in.weights, out); }
    free(in.cells); return equal;
}
static size_t replay_fields(char *line, char *fields[8]) {
    char *part = strtok(line, "\t\r\n"); size_t nf = 0;
    while (part != NULL && nf < 8) { fields[nf++] = part; part = strtok(NULL, "\t\r\n"); }
    return nf;
}
static unsigned check_coverage(const unsigned coverage[36]) {
    unsigned differences = 0;
    for (unsigned i = 0; i < 36; ++i) {
        if (coverage[i] == 0) { fprintf(stderr, "no successful replay for rm_stats_%s\n", replay_names[i]); ++differences; }
    }
    return differences;
}
unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[131072]; unsigned rows = 0; unsigned total = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end_count = 0;
    unsigned coverage[36] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end_count = (unsigned)strtoul(line + 4, NULL, 10); continue; }
        char *fields[8]; size_t nf = replay_fields(line, fields);
        if (nf != 8 || strcmp(fields[0], "R") != 0) { ++differences; continue; }
        ++total;
        if (strcmp(fields[1], "f64") != 0) { ++skipped; continue; }
        unsigned fn = (unsigned)strtoul(fields[2], NULL, 10);
        if (fn >= 36) { ++skipped; continue; }
        double args[8192] = {0}; double expected[8192] = {0};
        size_t na = bit_list(fields[4], args, 8192); size_t ne = bit_list(fields[5], expected, 8192);
        int status = (int)strtol(fields[6], NULL, 10);
        int equal = na <= 8192 && ne <= 8192 && replay_call(dll, fn, args, na, expected, ne, status);
        ++rows; if (equal && status == 0) { ++coverage[fn]; }
        if (!equal && ++differences <= 10) { fprintf(stderr, "replay difference: %s %s status %d\n", replay_names[fn], fields[3], status); }
    }
    if (ferror(file) || end_count != total || total == 0) { ++differences; }
    (void)fclose(file);
    differences += check_coverage(coverage);
    printf("XLL replay: %u f64 rows; %u skipped; %u differences\n", rows, skipped, differences); return differences;
}
