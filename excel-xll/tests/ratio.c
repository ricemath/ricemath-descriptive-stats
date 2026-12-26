/* Given the loaded XLL, replay the oracle rows of tests/data/ratio.tsv (made by tools/oracle/gen_ratio.py)
 * through the three ratio-of-means functions. A limit that does not exist must be the #N/A error in its
 * cell and never a number. No reference value is typed here. */
#include "xll_abi.h"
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
typedef XLOPER12 *(WINAPI *Fn_ratio_of_means)(RM_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_ratio_of_means_from_summary)(RS_PARAMS);
typedef XLOPER12 *(WINAPI *Fn_ratio_of_means_paired)(RP_PARAMS);

#define RCAP 512u
typedef struct { XLOPER12 cells[RCAP]; XLOPER12 op; } RRange;
static unsigned ratio_bad;
static void ratio_flag(int ok, const char *what, const char *detail) {
    if (!ok) { ++ratio_bad; if (ratio_bad <= 20) { fprintf(stderr, "XLL ratio: %s %s\n", what, detail); } }
}
static size_t ratio_list(const char *text, double *out, size_t cap) {
    size_t n = 0;
    while (*text != '\0' && n < cap) {
        char *end = NULL; out[n++] = strtod(text, &end);
        if (end == text) { return 0; }
        text = end; if (*text == ',') { ++text; }
    }
    return n;
}
static void ratio_range(RRange *r, const double *v, size_t n) {
    for (size_t i = 0; i < n; ++i) { r->cells[i].xltype = xltypeNum; r->cells[i].val.num = v[i]; }
    memset(&r->op, 0, sizeof r->op);
    r->op.xltype = xltypeMulti; r->op.val.array.lparray = r->cells;
    r->op.val.array.rows = 1; r->op.val.array.columns = (int32_t)n;
}
static char ratio_text[1u << 20];
static int ratio_close(double got, double want, double scale, double tol) { return fabs(got - want) <= tol * scale; }
static int ratio_absent(const XLOPER12 *c) { return c->xltype == xltypeErr && c->val.err == xlerrNA; }
static int ratio_num(const XLOPER12 *c) { return c->xltype == xltypeNum; }
static int ratio_name(const XLOPER12 *c, const char *want) {
    if (c->xltype != xltypeStr) { return 0; }
    size_t len = strlen(want);
    if (c->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (c->val.str[i + 1] != (unsigned char)want[i]) { return 0; } }
    return 1;
}
/* One row of eight cells against the oracle fields. */
static void ratio_compare(const XLOPER12 *r, char **f, const char *id) {
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 8) {
        ratio_flag(0, id, "not one row of eight cells"); return;
    }
    const XLOPER12 *c = r->val.array.lparray;
    const char *kind = f[5];
    ratio_flag(ratio_name(&c[7], kind), id, "status name");
    int outside = strcmp(kind, "outside") == 0; int bounded = strcmp(kind, "bounded") == 0;
    double ratio = strtod(f[6], NULL);
    ratio_flag(ratio_num(&c[0]) && fabs(c[0].val.num - ratio) <= 1e-12 * fabs(ratio), id, "ratio");
    ratio_flag(ratio_num(&c[1]) && ratio_num(&c[2]), id, "df and t_quantile");
    if (strcmp(kind, "unlimited") == 0) {
        for (size_t i = 3; i < 7; ++i) { ratio_flag(ratio_absent(&c[i]), id, "limit is not #N/A"); }
        return;
    }
    double a = strtod(f[9], NULL); double b = strtod(f[10], NULL);
    double scale = fmax(fmax(fabs(a), fabs(b)), fabs(ratio));
    size_t first = bounded ? 3 : 5;
    ratio_flag(ratio_num(&c[first]) && ratio_close(c[first].val.num, a, scale, 1e-9), id, "first limit");
    ratio_flag(ratio_num(&c[first + 1]) && ratio_close(c[first + 1].val.num, b, scale, 1e-9), id, "second limit");
    size_t other = bounded ? 5 : 3;
    ratio_flag(ratio_absent(&c[other]) && ratio_absent(&c[other + 1]), id, "unused limits are not #N/A");
    (void)outside;
}
static void ratio_row(char *at, unsigned *rows, RRange *rx, RRange *ry, Fn_ratio_of_means raw,
                      Fn_ratio_of_means_from_summary summary, Fn_ratio_of_means_paired paired) {
    char *f[11]; size_t k = 0; char *p = at; f[k++] = p;
    while (k < 11 && (p = strchr(p, '\t')) != NULL) { *p++ = '\0'; f[k++] = p; }
    if (k != 11) { return; }
    double conf = strtod(f[4], NULL);
    double u[RCAP]; double w[RCAP]; size_t nu = ratio_list(f[1], u, RCAP); size_t nw = ratio_list(f[2], w, RCAP);
    double welch = strcmp(f[3], "welch") == 0 ? 1.0 : 0.0;
    if (nu == 0 || nw == 0) { ratio_flag(0, f[0], "row not read"); return; }
    if (strcmp(f[0], "ratio_of_means_from_summary") == 0) {
        ++rows[1];
        ratio_compare(summary(u[0], u[1], u[2], w[0], w[1], w[2], welch, conf), f, f[0]);
        return;
    }
    ratio_range(rx, u, nu); ratio_range(ry, w, nw);
    if (strcmp(f[0], "ratio_of_means_paired") == 0) {
        ++rows[2];
        ratio_compare(paired(&rx->op, &ry->op, conf), f, f[0]);
    } else {
        ++rows[0];
        ratio_compare(raw(&rx->op, &ry->op, welch, conf), f, f[0]);
    }
}
unsigned check_ratio(HMODULE dll);
unsigned check_ratio(HMODULE dll) {
    Fn_ratio_of_means raw; LOAD_PROC(raw, dll, "xll_ratio_of_means");
    Fn_ratio_of_means_from_summary summary; LOAD_PROC(summary, dll, "xll_ratio_of_means_from_summary");
    Fn_ratio_of_means_paired paired; LOAD_PROC(paired, dll, "xll_ratio_of_means_paired");
    FILE *file = fopen("tests/data/ratio.tsv", "r");
    if (raw == NULL || summary == NULL || paired == NULL) { if (file != NULL) { (void)fclose(file); } return 1; }
    if (file == NULL) { return 1; }
    size_t len = fread(ratio_text, 1, sizeof ratio_text - 1, file); (void)fclose(file);
    ratio_text[len] = '\0';
    static RRange rx; static RRange ry;
    unsigned rows[3] = {0, 0, 0};
    char *at = ratio_text;
    while (*at != '\0') {
        char *end = strchr(at, '\n'); if (end != NULL) { *end = '\0'; }
        if (*at != '#' && strlen(at) > 0U) { ratio_row(at, rows, &rx, &ry, raw, summary, paired); }
        if (end == NULL) { break; }
        at = end + 1;
    }
    ratio_flag(rows[0] > 10 && rows[1] > 10 && rows[2] > 10, "rows", "missing");
    /* An invalid input gives an error value, not a row. */
    const double one[1] = {1.0}; ratio_range(&rx, one, 1); ratio_range(&ry, one, 1);
    const XLOPER12 *bad = raw(&rx.op, &ry.op, 0.0, 0.9);
    ratio_flag(bad != NULL && bad->xltype == xltypeErr && bad->val.err == xlerrNum, "short samples", "not #NUM!");
    return ratio_bad;
}
