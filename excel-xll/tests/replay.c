/* Replay the native f64 results through loaded Excel entry points. Included by harness.c. */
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
        uint64_t actual = 0, want = 0;
        if (cells[i].xltype != xltypeNum) { return 0; }
        memcpy(&actual, &cells[i].val.num, sizeof actual); memcpy(&want, &expected[i], sizeof want);
        if (actual != want) { return 0; }
    }
    return 1;
}
/* The packed format ends with options; paired slices start with the first length. */
static XLOPER12 *replay_call(HMODULE dll, unsigned fn, double *args, size_t n) {
    static const unsigned options[] = {1,1,0,0,0,0,1,0,2,3,0,1,1,1,0,0,0,0,0,0,1,1,1,0,0,2,2,1,1,1,0,0,0,0,0,4};
    if (fn >= 36 || n < options[fn]) { return NULL; }
    size_t data = n - options[fn], nx = data, ny = 0, offset = 0;
    double *v = args + data;
    int paired = fn <= 5 || fn == 9 || (fn >= 14 && fn <= 17) || fn == 24 || (fn >= 28 && fn <= 30);
    if (paired) {
        if (data == 0 || !(args[0] >= 0 && args[0] <= (double)(data - 1)) || floor(args[0]) != args[0]) { return NULL; }
        nx = (size_t)args[0]; ny = data - nx - 1; offset = 1;
    }
    if (fn >= 6 && fn <= 8) {
        if (data != 4) { return NULL; }
        for (size_t i = 0; i < 4; ++i) { uint64_t bits = 0; memcpy(&bits, &args[i], sizeof bits); args[i] = (double)bits; }
    }
    size_t ns = nx * (nx + ny + 1) + ny + 3 * nx + 1;
    if (ns > 4194304 || nx > 4194304 || ny > 4194304) { return NULL; }
    XLOPER12 *xc = calloc(nx + 1, sizeof *xc), *yc = calloc(ny + 1, sizeof *yc), *sc = calloc(ns + 1, sizeof *sc);
    XLOPER12 *out = NULL;
    if (xc != NULL && yc != NULL && sc != NULL) {
        XLOPER12 x = replay_range(xc, args + offset, nx), y = replay_range(yc, args + offset + nx, ny), s = replay_range(sc, NULL, ns);
        /* Dispatch uses typed pointers so scalar B and range Q arguments follow the ABI. */
#define INVOKE(shape, ...) do { typedef XLOPER12 *(WINAPI *Fn)(shape##_PARAMS); Fn udf; LOAD_PROC(udf, dll, procedure); if (udf != NULL) { out = udf(__VA_ARGS__); } } while (0)
        char procedure[96]; (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_names[fn]);
        switch (fn) {
