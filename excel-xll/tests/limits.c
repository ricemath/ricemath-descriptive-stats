/* Given the loaded XLL, check the two-sample tests and the functions for data with limits.
 * Rows of tests/fixtures/ecdf_tests.tsv and tests/fixtures/censored.tsv are read in place, at the tolerance
 * of the Rust tests (tests/ecdf_tests.rs, tests/censored.rs). The functions without a reference row are
 * compared bit for bit with the C library on small caller inputs (not fixtures). One invalid input per
 * function must give an error value. No reference value is typed here. */
#include "xll_abi.h"
#include "ricemath_descriptive_stats.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <minwindef.h>
#define UDF(name, id, shape, help)
#include "udf_list.h"
#undef UDF
typedef XLOPER12 *(WINAPI *Fn_kolmogorov_sf)(D1_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kuiper_sf)(D1_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kolmogorov_exact_sf)(KE_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_anderson_darling_sf)(AS_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_anderson_darling_sf_at)(ASC_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_ks_one_sample)(KS1_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_ks_two_sample)(KS2_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kuiper_one_sample)(CV_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kuiper_two_sample)(KU2_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_anderson_darling_one_sample)(CV_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_anderson_darling_k_sample)(ADK_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kaplan_meier)(KM_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kaplan_meier_at)(KMA_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kaplan_meier_quantile)(KMQ_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kaplan_meier_mean)(KMM_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_kaplan_meier_interval)(KMI_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_logrank_test)(LR_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_generalized_kendall)(GK_PARAMS);

#define MAXN 256u
typedef struct { XLOPER12 cells[MAXN]; XLOPER12 op; } Range;
static unsigned bad;
static void flag(int ok, const char *what, const char *detail) {
    if (!ok) { ++bad; if (bad <= 20) { fprintf(stderr, "XLL limits: %s %s\n", what, detail); } }
}
static void range_set(Range *r, const double *v, size_t n) {
    for (size_t i = 0; i < n && i < MAXN; ++i) { r->cells[i].xltype = xltypeNum; r->cells[i].val.num = v[i]; }
    memset(&r->op, 0, sizeof r->op);
    r->op.xltype = xltypeMulti; r->op.val.array.lparray = r->cells;
    r->op.val.array.rows = 1; r->op.val.array.columns = (int32_t)n;
}
static int close_to(double a, double b, double tol) { return fabs(a - b) <= tol * (1.0 + fabs(b)); }
static int is_num_error(const XLOPER12 *r) { return r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum; }
/* Flatten a number or an array of numbers; returns the count or 0 for anything else. */
static size_t flat(const XLOPER12 *r, double *out, size_t cap) {
    if (r == NULL) { return 0; }
    if (r->xltype == xltypeNum) { out[0] = r->val.num; return 1; }
    if (r->xltype != xltypeMulti || r->val.array.rows < 1 || r->val.array.columns < 1) { return 0; }
    size_t n = (size_t)r->val.array.rows * (size_t)r->val.array.columns;
    if (n > cap) { return 0; }
    for (size_t i = 0; i < n; ++i) {
        if (r->val.array.lparray[i].xltype != xltypeNum) { return 0; }
        out[i] = r->val.array.lparray[i].val.num;
    }
    return n;
}
static int same_bits(double a, double b) {
    if (isnan(a) && isnan(b)) { return 1; }
    uint64_t ua = 0; uint64_t ub = 0;
    memcpy(&ua, &a, sizeof ua); memcpy(&ub, &b, sizeof ub); return ua == ub;
}
static int same_all(const XLOPER12 *r, const double *want, size_t n) {
    double got[64]; if (flat(r, got, 64) != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (!same_bits(got[i], want[i])) { return 0; } }
    return 1;
}
/* ---- reference files ---- */
typedef struct { char *f[7]; } Line;
static char file_text[1u << 20];
static Line lines[2000];
static size_t line_count;
static int split_file(const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "XLL limits: cannot open %s\n", path); return 0; }
    size_t len = fread(file_text, 1, sizeof file_text - 1, file); (void)fclose(file);
    file_text[len] = '\0'; line_count = 0;
    char *at = file_text;
    while (*at != '\0' && line_count < 2000) {
        char *end = strchr(at, '\n'); if (end != NULL) { *end = '\0'; }
        if (*at != '#') {
            Line *l = &lines[line_count]; memset(l, 0, sizeof *l);
            size_t k = 0; char *p = at; l->f[k++] = p;
            while ((p = strchr(p, '\t')) != NULL && k < 7) { *p++ = '\0'; l->f[k++] = p; }
            ++line_count;
        }
        if (end == NULL) { break; }
        at = end + 1;
    }
    return 1;
}
static double fraction(const char *s) {
    char *end = NULL; double a = strtod(s, &end);
    return *end == '/' ? a / strtod(end + 1, NULL) : a;
}
static void check_ecdf(HMODULE dll) {
    Fn_kolmogorov_exact_sf exact; LOAD_PROC(exact, dll, "xll_kolmogorov_exact_sf");
    Fn_anderson_darling_sf ad; LOAD_PROC(ad, dll, "xll_anderson_darling_sf");
    Fn_anderson_darling_sf_at at; LOAD_PROC(at, dll, "xll_anderson_darling_sf_at");
    if (exact == NULL || ad == NULL || at == NULL || !split_file("tests/fixtures/ecdf_tests.tsv")) { ++bad; return; }
    unsigned volume = 0; unsigned adrows = 0;
    for (size_t i = 0; i < line_count; ++i) {
        const Line *l = &lines[i]; double got[1];
        if (l->f[3] == NULL) { continue; }
        double want = strtod(l->f[3], NULL);
        if (strcmp(l->f[0], "ks_volume") == 0) {
            ++volume;
            flag(flat(exact(strtod(l->f[1], NULL), fraction(l->f[2])), got, 1) == 1 && fabs(1.0 - got[0] - want) < 1e-12, "kolmogorov_exact_sf", l->f[1]);
        } else if (strcmp(l->f[0], "ad_sf") == 0) {
            ++adrows; double copies = strtod(l->f[1], NULL); double x = strtod(l->f[2], NULL); double b[1];
            flag(flat(ad(x, copies), got, 1) == 1 && fabs(got[0] - want) < 1e-8, "anderson_darling_sf", l->f[2]);
            flag(flat(at(x, copies, 0.5), got, 1) == 1 && flat(at(x, copies, 0.8), b, 1) == 1 && fabs(got[0] - b[0]) < 1e-9, "anderson_darling_sf_at", l->f[2]);
        }
    }
    flag(volume >= 10 && adrows >= 8, "ecdf rows", "missing");
}
/* "v:d,v:d" into values and flags. */
static size_t parse_pairs(const char *text, double *v, double *d) {
    size_t n = 0;
    while (*text != '\0' && n < MAXN) {
        char *end = NULL; v[n] = strtod(text, &end);
        if (*end != ':') { return 0; }
        d[n++] = strtod(end + 1, &end); text = end; if (*text == ',') { ++text; }
    }
    return n;
}
static const char *field(const char *kind, const char *cname, const char *options, const char *name) {
    for (size_t i = 0; i < line_count; ++i) {
        const Line *l = &lines[i];
        if (l->f[6] != NULL && strcmp(l->f[0], kind) == 0 && strcmp(l->f[1], cname) == 0 && strcmp(l->f[2], options) == 0 && strcmp(l->f[5], name) == 0) { return l->f[6]; }
    }
    return NULL;
}
static double want_of(const Line *l, const char *kind, const char *name) {
    const char *t = field(kind, l->f[1], l->f[2], name); if (t == NULL) { flag(0, "missing field", name); return 0; }
    return strtod(t, NULL);
}
static double side(const char *s) { return strncmp(s, "left", 4) == 0 ? 1.0 : 0.0; }
static int first_of_case(size_t i, const char *kind) {
    for (size_t j = 0; j < i; ++j) { if (strcmp(lines[j].f[0], kind) == 0 && strcmp(lines[j].f[1], lines[i].f[1]) == 0) { return 0; } }
    return 1;
}
static void check_km(HMODULE dll, const Line *l) {
    Fn_kaplan_meier km; LOAD_PROC(km, dll, "xll_kaplan_meier");
    Fn_kaplan_meier_mean mean; LOAD_PROC(mean, dll, "xll_kaplan_meier_mean");
    if (km == NULL || mean == NULL) { ++bad; return; }
    static double v[MAXN]; static double d[MAXN]; static Range rv; static Range rd; static double g[3u * (MAXN + 1u)]; double m[3];
    size_t n = parse_pairs(l->f[3], v, d); range_set(&rv, v, n); range_set(&rd, d, n);
    double c = side(l->f[2]); size_t cnt = flat(km(&rv.op, &rd.op, c), g, (size_t)3 * (MAXN + 1u));
    size_t steps = cnt >= 3 ? (size_t)g[0] : 0;
    flag(cnt == 3 * (steps + 1) && steps > 0, "kaplan_meier shape", l->f[1]);
    if (cnt == 3 * (steps + 1)) {
        flag(close_to(g[1], want_of(l, "km", "below"), 1e-13) && close_to(g[2], want_of(l, "km", "below_var"), 1e-13), "kaplan_meier below", l->f[1]);
        for (size_t j = 0; j < steps; ++j) {
            char name[32];
            (void)snprintf(name, sizeof name, "value[%u]", (unsigned)j); flag(close_to(g[3 * (size_t)(j + 1)], want_of(l, "km", name), 0.0), "kaplan_meier value", l->f[1]);
            (void)snprintf(name, sizeof name, "cdf[%u]", (unsigned)j); flag(close_to(g[3 * (j + 1) + 1], want_of(l, "km", name), 1e-13), "kaplan_meier cdf", l->f[1]);
            (void)snprintf(name, sizeof name, "var[%u]", (unsigned)j); flag(close_to(g[3 * (j + 1) + 2], want_of(l, "km", name), 1e-13), "kaplan_meier var", l->f[1]);
        }
        flag(field("km", l->f[1], l->f[2], steps < 100 ? "value[99]" : "") == NULL, "kaplan_meier steps", l->f[1]);
    }
    flag(flat(mean(&rv.op, &rd.op, c), m, 3) == 3 && close_to(m[0], want_of(l, "km", "mean"), 1e-13) &&
         close_to(m[1], want_of(l, "km", "mean_var"), 1e-13) && (m[2] > 0.5) == (want_of(l, "km", "restricted") > 0.5), "kaplan_meier_mean", l->f[1]);
}
/* One result row of the log-rank or Kendall function against the reference fields. */
static void compare_row(const Line *l, const char *kind, int alt, const double *got, int is_kendall) {
    static const char *const palt[3] = {"p_two", "p_less", "p_greater"};
    size_t k = is_kendall ? 1 : 0;
    flag(close_to(got[k + 3], want_of(l, kind, palt[alt]), 1e-12), kind, palt[alt]);
    if (alt != 0) { return; }
    flag(close_to(got[k], want_of(l, kind, "score"), 1e-13), kind, "score");
    flag(close_to(got[k + 1], want_of(l, kind, "variance"), 1e-13), kind, "variance");
    flag(close_to(got[k + 2], want_of(l, kind, "statistic"), 1e-13), kind, "statistic");
    if (is_kendall) { flag(close_to(got[0], want_of(l, kind, "tau"), 1e-13), kind, "tau"); }
}
static void check_tests(HMODULE dll, const Line *l, int is_kendall) {
    Fn_logrank_test lr; LOAD_PROC(lr, dll, "xll_logrank_test");
    Fn_generalized_kendall gk; LOAD_PROC(gk, dll, "xll_generalized_kendall");
    if (lr == NULL || gk == NULL) { ++bad; return; }
    static double x[MAXN]; static double xd[MAXN]; static double y[MAXN]; static double yd[MAXN]; static Range rx; static Range rxd; static Range ry; static Range ryd;
    size_t nx = parse_pairs(l->f[3], x, xd); size_t ny = parse_pairs(l->f[4], y, yd);
    range_set(&rx, x, nx); range_set(&rxd, xd, nx); range_set(&ry, y, ny); range_set(&ryd, yd, ny);
    const char *bar = strchr(l->f[2], '|'); if (bar == NULL) { ++bad; return; }
    const char *kind = is_kendall ? "gk" : "lr";
    for (int alt = 0; alt < 3; ++alt) {
        double got[5]; size_t want_n = is_kendall ? 5 : 4;
        size_t n = is_kendall ? flat(gk(&rx.op, &rxd.op, side(l->f[2]), &ry.op, &ryd.op, side(bar + 1), alt), got, 5)
                              : flat(lr(&rx.op, &rxd.op, &ry.op, &ryd.op, side(l->f[2]), strcmp(bar + 1, "gehan") == 0 ? 1.0 : 0.0, alt), got, 5);
        flag(n == want_n, kind, l->f[1]);
        if (n == want_n) { compare_row(l, kind, alt, got, is_kendall); }
    }
}
static void check_interval(Fn_kaplan_meier_interval iv, const Line *l) {
    const char *bar = strchr(l->f[2], '|'); double got[2];
    if (bar == NULL || flat(iv(strtod(l->f[3], NULL), strtod(l->f[4], NULL), side(l->f[2]), strtod(bar + 1, NULL)), got, 2) != 2) { ++bad; return; }
    flag(close_to(got[strcmp(l->f[5], "high") == 0 ? 1 : 0], strtod(l->f[6], NULL), 1e-12), "kaplan_meier_interval", l->f[3]);
}
static void check_censored(HMODULE dll) {
    Fn_kaplan_meier_interval iv; LOAD_PROC(iv, dll, "xll_kaplan_meier_interval");
    if (iv == NULL || !split_file("tests/fixtures/censored.tsv")) { ++bad; return; }
    unsigned ivrows = 0;
    unsigned kms = 0;
    unsigned lrs = 0;
    unsigned gks = 0;
    for (size_t i = 0; i < line_count; ++i) {
        const Line *l = &lines[i];
        if (l->f[6] == NULL) { continue; }
        if (strcmp(l->f[0], "km") == 0 && first_of_case(i, "km")) { ++kms; check_km(dll, l); }
        else if (strcmp(l->f[0], "lr") == 0 && strcmp(l->f[5], "score") == 0) { ++lrs; check_tests(dll, l, 0); }
        else if (strcmp(l->f[0], "gk") == 0 && strcmp(l->f[5], "score") == 0) { ++gks; check_tests(dll, l, 1); }
        else if (strcmp(l->f[0], "iv") == 0) { ++ivrows; check_interval(iv, l); }
    }
    flag(ivrows >= 40 && kms >= 5 && lrs >= 5 && gks >= 5, "censored rows", "missing");
}
/* ---- C library parity and invalid inputs on small caller inputs ---- */
static void check_parity(HMODULE dll) {
    Fn_kolmogorov_sf ksf; LOAD_PROC(ksf, dll, "xll_kolmogorov_sf");
    Fn_kuiper_sf usf; LOAD_PROC(usf, dll, "xll_kuiper_sf");
    Fn_ks_one_sample ks1; LOAD_PROC(ks1, dll, "xll_ks_one_sample");
    Fn_ks_two_sample ks2; LOAD_PROC(ks2, dll, "xll_ks_two_sample");
    Fn_kuiper_one_sample ku1; LOAD_PROC(ku1, dll, "xll_kuiper_one_sample");
    Fn_kuiper_two_sample ku2; LOAD_PROC(ku2, dll, "xll_kuiper_two_sample");
    Fn_anderson_darling_one_sample ad1; LOAD_PROC(ad1, dll, "xll_anderson_darling_one_sample");
    Fn_anderson_darling_k_sample adk; LOAD_PROC(adk, dll, "xll_anderson_darling_k_sample");
    Fn_kaplan_meier_at kma; LOAD_PROC(kma, dll, "xll_kaplan_meier_at");
    Fn_kaplan_meier_quantile kmq; LOAD_PROC(kmq, dll, "xll_kaplan_meier_quantile");
    Fn_kaplan_meier kmf; LOAD_PROC(kmf, dll, "xll_kaplan_meier");
    Fn_kaplan_meier_mean kmm; LOAD_PROC(kmm, dll, "xll_kaplan_meier_mean");
    Fn_kaplan_meier_interval kmi; LOAD_PROC(kmi, dll, "xll_kaplan_meier_interval");
    Fn_logrank_test lrf; LOAD_PROC(lrf, dll, "xll_logrank_test");
    Fn_generalized_kendall gkf; LOAD_PROC(gkf, dll, "xll_generalized_kendall");
    Fn_kolmogorov_exact_sf kes; LOAD_PROC(kes, dll, "xll_kolmogorov_exact_sf");
    Fn_anderson_darling_sf adsf; LOAD_PROC(adsf, dll, "xll_anderson_darling_sf");
    Fn_anderson_darling_sf_at adat; LOAD_PROC(adat, dll, "xll_anderson_darling_sf_at");
    if (!ksf || !usf || !ks1 || !ks2 || !ku1 || !ku2 || !ad1 || !adk || !kma || !kmq || !kmf || !kmm || !kmi || !lrf || !gkf || !kes || !adsf || !adat) { ++bad; return; }
    /* Caller examples, not reference fixtures. */
    double cdf[5] = {0.5, 0.125, 0.75, 0.25, 0.875}; double xs[5] = {1.5, 2.25, 4, 8, 9.5}; double ys[6] = {1, 3, 6, 7, 10, 11};
    const double fl[5] = {1, 1, 0, 1, 1}; const double fy[6] = {1, 0, 1, 1, 1, 1}; double sizes[2] = {5, 6}; double pooled[11];
    memcpy(pooled, xs, sizeof xs); memcpy(pooled + 5, ys, sizeof ys);
    const double sv[3] = {1, 2, 3}; const double sc[3] = {0.25, 0.5, 0.875};
    static Range rc; static Range rx; static Range ry; static Range rf; static Range rg; static Range rs; static Range rp; static Range rv; static Range rw;
    double one[1]; double two[2]; RmStatsTestResult t; double scratch[512]; double cdf2[5];
    range_set(&rc, cdf, 5); range_set(&rx, xs, 5); range_set(&ry, ys, 6); range_set(&rf, fl, 5); range_set(&rg, fy, 6);
    range_set(&rs, sizes, 2); range_set(&rp, pooled, 11); range_set(&rv, sv, 3); range_set(&rw, sc, 3);
    flag(rm_stats_kolmogorov_sf(0.8, one, NULL) == 0 && same_all(ksf(0.8), one, 1), "kolmogorov_sf", "parity");
    flag(rm_stats_kuiper_sf(0.8, one, NULL) == 0 && same_all(usf(0.8), one, 1), "kuiper_sf", "parity");
    for (int32_t m = 0; m < 2; ++m) {
        memcpy(cdf2, cdf, sizeof cdf);
        flag(rm_stats_ks_one_sample(cdf2, 5, m, scratch, 512, &t, NULL) == 0 && (two[0] = t.statistic, two[1] = t.p_value, same_all(ks1(&rc.op, m), two, 2)), "ks_one_sample", "parity");
        flag(rm_stats_ks_two_sample(xs, 5, ys, 6, m, scratch, 512, &t, NULL) == 0 && (two[0] = t.statistic, two[1] = t.p_value, same_all(ks2(&rx.op, &ry.op, m), two, 2)), "ks_two_sample", "parity");
    }
    memcpy(cdf2, cdf, sizeof cdf);
    flag(rm_stats_kuiper_one_sample(cdf2, 5, &t, NULL) == 0 && (two[0] = t.statistic, two[1] = t.p_value, same_all(ku1(&rc.op), two, 2)), "kuiper_one_sample", "parity");
    memcpy(cdf2, cdf, sizeof cdf);
    flag(rm_stats_anderson_darling_one_sample(cdf2, 5, &t, NULL) == 0 && (two[0] = t.statistic, two[1] = t.p_value, same_all(ad1(&rc.op), two, 2)), "anderson_darling_one_sample", "parity");
    flag(rm_stats_kuiper_two_sample(xs, 5, ys, 6, scratch, 512, &t, NULL) == 0 && (two[0] = t.statistic, two[1] = t.p_value, same_all(ku2(&rx.op, &ry.op), two, 2)), "kuiper_two_sample", "parity");
    { RmStatsAdK a; const size_t sz[2] = {5, 6}; double w[4];
      flag(rm_stats_anderson_darling_k_sample(pooled, 11, sz, 2, scratch, 512, &a, NULL) == 0 && (w[0] = a.statistic, w[1] = a.mean, w[2] = a.variance, w[3] = a.p_value, same_all(adk(&rp.op, &rs.op), w, 4)), "anderson_darling_k_sample", "parity"); }
    flag(rm_stats_kaplan_meier_at(2.5, sv, sc, 3, 0, one, NULL) == 0 && same_all(kma(2.5, &rv.op, &rw.op, 0), one, 1), "kaplan_meier_at", "parity");
    flag(rm_stats_kaplan_meier_quantile(0.4, sv, sc, 3, 0, one, NULL) == 0 && same_all(kmq(0.4, &rv.op, &rw.op, 0), one, 1), "kaplan_meier_quantile", "parity");
    /* One invalid input for each function: an error value, never a crash. */
    flag(is_num_error(ksf(-1)), "kolmogorov_sf", "invalid");
    flag(is_num_error(usf(-1)), "kuiper_sf", "invalid");
    flag(is_num_error(kes(0, 0.4)) && is_num_error(kes(5, -1)), "kolmogorov_exact_sf", "invalid");
    flag(is_num_error(adsf(1, 0)), "anderson_darling_sf", "invalid");
    flag(is_num_error(adat(1, 0, 0.5)), "anderson_darling_sf_at", "invalid");
    flag(is_num_error(ks1(&rc.op, 7)), "ks_one_sample", "invalid method");
    flag(is_num_error(ks2(&rx.op, &ry.op, 7)), "ks_two_sample", "invalid method");
    cdf2[0] = 2; range_set(&rc, cdf2, 5);
    flag(is_num_error(ku1(&rc.op)), "kuiper_one_sample", "invalid");
    flag(is_num_error(ad1(&rc.op)), "anderson_darling_one_sample", "invalid");
    range_set(&ry, ys, 0);
    flag(is_num_error(ku2(&rx.op, &ry.op)), "kuiper_two_sample", "invalid");
    range_set(&ry, ys, 6); sizes[1] = 5; range_set(&rs, sizes, 2);
    flag(is_num_error(adk(&rp.op, &rs.op)), "anderson_darling_k_sample", "invalid");
    range_set(&rg, fy, 4);
    flag(is_num_error(kmf(&rx.op, &rg.op, 0)) && is_num_error(kmm(&rx.op, &rg.op, 0)), "kaplan_meier", "invalid length");
    flag(is_num_error(kmf(&rx.op, &rf.op, 5)), "kaplan_meier", "invalid censoring");
    flag(is_num_error(kmm(&rx.op, &rf.op, 5)), "kaplan_meier_mean", "invalid censoring");
    range_set(&rw, sc, 2);
    flag(is_num_error(kma(2.5, &rv.op, &rw.op, 0)), "kaplan_meier_at", "invalid");
    flag(is_num_error(kmq(2, &rv.op, &rv.op, 0)), "kaplan_meier_quantile", "invalid");
    flag(is_num_error(kmi(0.4, 0.02, 0, 2)), "kaplan_meier_interval", "invalid");
    range_set(&rg, fy, 6);
    flag(is_num_error(lrf(&rx.op, &rf.op, &ry.op, &rg.op, 7, 0, 0)), "logrank_test", "invalid");
    flag(is_num_error(gkf(&rx.op, &rf.op, 0, &ry.op, &rg.op, 0, 0)), "generalized_kendall", "invalid length");
    range_set(&ry, ys, 5); range_set(&rg, fy, 5);
    flag(is_num_error(gkf(&rx.op, &rf.op, 0, &ry.op, &rg.op, 0, 9)), "generalized_kendall", "invalid alternative");
    /* A text cell is #VALUE!. */
    rx.cells[0].xltype = xltypeStr;
    { const XLOPER12 *r = kmf(&rx.op, &rf.op, 0); flag(r != NULL && r->xltype == xltypeErr && r->val.err == xlerrValue, "kaplan_meier", "text cell"); }
}
unsigned check_limits(HMODULE dll);
unsigned check_limits(HMODULE dll) {
    bad = 0;
    check_ecdf(dll); check_censored(dll); check_parity(dll);
    printf("XLL limits: %u differences\n", bad);
    return bad;
}
