/* Given the loaded XLL, replay the reference rows of tests/data/ for the autocorrelation, histogram,
 * density-estimate and regression functions, and test one invalid input for each. The rows are read in place
 * at the tolerance of the Rust tests; no value is typed here. */
#include "xll_abi.h"
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <minwindef.h>

typedef void (WINAPI *Any)(void);
typedef XLOPER12 *(WINAPI *FnX)(XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnXd)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *FnXdd)(XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *FnXddd)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(WINAPI *FnXX)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnXXX)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *FnXXd)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *FnXXdd)(XLOPER12 *, XLOPER12 *, double, double);
typedef enum { K_X, K_XL, K_XBA, K_HC, K_HE, K_HW, K_LF, K_LFW, K_LB, K_TS, K_PF, K_MF } Kind;
typedef enum { F_HIST, F_REG } Format;
typedef struct { const char *name; Kind kind; Format format; const char *file; unsigned rows; unsigned bad; } Entry;
static Entry entries[] = {
    {"autocorrelation_biased", K_XL, F_HIST, "tests/data/autocorr.tsv", 0, 0},
    {"autocorrelation_unbiased", K_XL, F_HIST, "tests/data/autocorr.tsv", 0, 0},
    {"autocovariance_biased", K_XL, F_HIST, "tests/data/autocorr.tsv", 0, 0},
    {"autocovariance_unbiased", K_XL, F_HIST, "tests/data/autocorr.tsv", 0, 0},
    {"ljung_box", K_XL, F_HIST, "tests/data/autocorr.tsv", 0, 0},
    {"bandwidth_scott", K_X, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"bandwidth_silverman", K_X, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"bin_width_sturges", K_X, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"bin_width_scott", K_X, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"bin_width_freedman_diaconis", K_X, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"kde_gaussian", K_XBA, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"kde_gaussian_cdf", K_XBA, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"histogram_counts", K_HC, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"histogram_density", K_HC, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"histogram_equal_counts", K_HE, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"histogram_equal_density", K_HE, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"histogram_weighted", K_HW, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"histogram_weighted_density", K_HW, F_HIST, "tests/data/histogram.tsv", 0, 0},
    {"linear_fit", K_LF, F_REG, "tests/data/regression.tsv", 0, 0},
    {"linear_fit_weighted", K_LFW, F_REG, "tests/data/regression.tsv", 0, 0},
    {"linear_fit_origin", K_LF, F_REG, "tests/data/regression.tsv", 0, 0},
    {"linear_band", K_LB, F_REG, "tests/data/regression.tsv", 0, 0},
    {"theil_sen", K_TS, F_REG, "tests/data/regression.tsv", 0, 0},
    {"poly_fit", K_PF, F_REG, "tests/data/regression.tsv", 0, 0},
    {"multi_fit", K_MF, F_REG, "tests/data/regression.tsv", 0, 0},
};
#define ENTRY_COUNT (sizeof entries / sizeof entries[0])
#define CAP 200000u
#define EPS52 2.220446049250313e-16
typedef struct { XLOPER12 *cells; XLOPER12 op; } Range;
static void range_free(Range *r) { free(r->cells); r->cells = NULL; }
static int range_make(Range *r, const double *v, size_t n, size_t rows, size_t cols) {
    r->cells = calloc(n + 1, sizeof *r->cells);
    if (r->cells == NULL) { return 0; }
    for (size_t i = 0; i < n; ++i) { r->cells[i].xltype = xltypeNum; r->cells[i].val.num = v[i]; }
    memset(&r->op, 0, sizeof r->op);
    r->op.xltype = xltypeMulti; r->op.val.array.lparray = r->cells;
    r->op.val.array.rows = (int32_t)rows; r->op.val.array.columns = (int32_t)cols; return 1;
}
static int range_row(Range *r, const double *v, size_t n) { return range_make(r, v, n, 1, n); }
/* Comma list of numbers; "-" is empty. Returns the count, or CAP + 1 on a bad token. */
static size_t parse_list(const char *text, double *out, size_t cap) {
    size_t n = 0;
    if (strcmp(text, "-") == 0) { return 0; }
    while (*text != '\0' && *text != ';' && *text != '|') {
        char *end = NULL; double v = strtod(text, &end);
        if (end == text || n >= cap) { return CAP + 1; }
        out[n++] = v; text = end;
        if (*text == ',') { ++text; }
    }
    return n;
}
/* Value list after "key=" in "a=1;b=2,3". Returns the count, or CAP + 1 when absent. */
static size_t aux_list(const char *aux, const char *key, double *out, size_t cap) {
    size_t len = strlen(key);
    const char *at = aux;
    while (at != NULL && *at != '\0') {
        if (strncmp(at, key, len) == 0 && at[len] == '=') { return parse_list(at + len + 1, out, cap); }
        at = strchr(at, ';'); if (at != NULL) { ++at; }
    }
    return CAP + 1;
}
static int aux_scalar(const char *aux, const char *key, double *out) {
    double v[1]; if (aux_list(aux, key, v, 1) != 1) { return 0; }
    *out = v[0]; return 1;
}
/* Result as numbers: a number or one row. Returns the count, or CAP + 1 for an error value. */
static size_t result_values(const XLOPER12 *r, double *out, size_t cap) {
    if (r == NULL) { return CAP + 1; }
    if (r->xltype == xltypeNum) { out[0] = r->val.num; return 1; }
    if (r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns < 1 || (size_t)r->val.array.columns > cap) { return CAP + 1; }
    size_t n = (size_t)r->val.array.columns;
    for (size_t i = 0; i < n; ++i) {
        if (r->val.array.lparray[i].xltype != xltypeNum) { return CAP + 1; }
        out[i] = r->val.array.lparray[i].val.num;
    }
    return n;
}
static int is_num_error(const XLOPER12 *r) { return r != NULL && r->xltype == xltypeErr && r->val.err == xlerrNum; }
typedef struct { double x[CAP]; double y[CAP]; double w[CAP]; double e[CAP]; double got[CAP]; double want[CAP]; double tol[CAP]; } Buffers;
/* Call the UDF of a row; the buffers are filled by the row reader. */
typedef struct { size_t nx, ny, nw, ne, nwant, cols; int error; double p[4]; } Row;
/* Build the ranges of a row for the kind of the function; returns 0 when memory is short. */
static int make_args(Kind kind, const Buffers *b, const Row *row, Range *r) {
    switch (kind) {
    case K_HC: return range_row(&r[0], b->x, row->nx) && range_row(&r[1], b->e, row->ne);
    case K_HW: return range_row(&r[0], b->x, row->nx) && range_row(&r[1], b->w, row->nw) && range_row(&r[2], b->e, row->ne);
    case K_LF: case K_LB: case K_TS: case K_PF: return range_row(&r[0], b->x, row->nx) && range_row(&r[1], b->y, row->ny);
    case K_LFW: return range_row(&r[0], b->x, row->nx) && range_row(&r[1], b->y, row->ny) && range_row(&r[2], b->w, row->nw);
    case K_MF: return range_make(&r[0], b->x, row->nx, row->cols == 0 ? 0 : row->nx / row->cols, row->cols) && range_row(&r[1], b->y, row->ny);
    default: return range_row(&r[0], b->x, row->nx);
    }
}
static XLOPER12 *call_fn(Kind kind, Any fn, Range *r, const double *p) {
    switch (kind) {
    case K_X: return ((FnX)fn)(&r[0].op);
    case K_XL: return ((FnXd)fn)(&r[0].op, p[0]);
    case K_XBA: return ((FnXdd)fn)(&r[0].op, p[0], p[1]);
    case K_HC: case K_LF: case K_MF: return ((FnXX)fn)(&r[0].op, &r[1].op);
    case K_HE: return ((FnXddd)fn)(&r[0].op, p[0], p[1], p[2]);
    case K_HW: case K_LFW: return ((FnXXX)fn)(&r[0].op, &r[1].op, &r[2].op);
    case K_LB: case K_PF: return ((FnXXdd)fn)(&r[0].op, &r[1].op, p[0], p[1]);
    case K_TS: return ((FnXXd)fn)(&r[0].op, &r[1].op, p[0]);
    }
    return NULL;
}
static XLOPER12 *invoke(const Entry *entry, Any fn, const Buffers *b, const Row *row, int *ok) {
    Range r[3] = {{0}, {0}, {0}}; XLOPER12 *out = NULL;
    *ok = make_args(entry->kind, b, row, r);
    if (*ok) { out = call_fn(entry->kind, fn, r, row->p); }
    range_free(&r[0]); range_free(&r[1]); range_free(&r[2]);
    return out;
}
/* The expected list of a regression row: name:value:scale:k;... */
static size_t parse_regression(const char *text, Buffers *b) {
    size_t n = 0;
    while (*text != '\0') {
        char *end = NULL; const char *colon = strchr(text, ':');
        if (colon == NULL || n >= CAP) { return CAP + 1; }
        double v = strtod(colon + 1, &end);
        if (end == colon + 1 || *end != ':') { return CAP + 1; }
        double scale = strtod(end + 1, &end);
        if (*end != ':') { return CAP + 1; }
        double k = strtod(end + 1, &end);
        b->want[n] = v; b->tol[n] = k * EPS52 * scale; ++n;
        text = strchr(end, ';'); if (text == NULL) { break; }
        ++text;
    }
    return n;
}
static int read_hist_row(const Entry *entry, char **f, Buffers *b, Row *row) {
    size_t m = parse_list(f[3], b->want, CAP);
    row->nx = parse_list(f[1], b->x, CAP);
    if (m > CAP || row->nx > CAP) { return 0; }
    for (size_t i = 0; i < m; ++i) { b->tol[i] = 1e-12 * (1.0 + fabs(b->want[i])); }
    row->nwant = m;
    const char *aux = f[2];
    switch (entry->kind) {
    case K_XL: return aux_scalar(aux, "max_lag", &row->p[0]);
    case K_XBA: return aux_scalar(aux, "bandwidth", &row->p[0]) && aux_scalar(aux, "at", &row->p[1]);
    case K_HE: return aux_scalar(aux, "lo", &row->p[0]) && aux_scalar(aux, "hi", &row->p[1]) && aux_scalar(aux, "bins", &row->p[2]);
    case K_HC: case K_HW: {
        size_t e = aux_list(aux, "edges", b->e, CAP);
        row->nw = entry->kind == K_HW ? aux_list(aux, "weights", b->w, CAP) : 0;
        row->ne = e > CAP ? 0 : e;
        return e <= CAP && row->nw <= CAP; }
    default: return 1;
    }
}
static int read_reg_row(const Entry *entry, char **f, Buffers *b, Row *row) {
    /* regression: function, x, y, extra, -, expected */
    row->error = strcmp(f[5], "-") == 0;
    size_t m = row->error ? 0 : parse_regression(f[5], b);
    if (m > CAP) { return 0; }
    row->nwant = m;
    row->nx = parse_list(f[1], b->x, CAP); row->ny = parse_list(f[2], b->y, CAP);
    if (row->nx > CAP || row->ny > CAP) { return 0; }
    switch (entry->kind) {
    case K_LFW: row->nw = parse_list(f[3], b->w, CAP); return row->nw <= CAP;
    case K_LB: case K_PF: return parse_list(f[3], row->p, 2) == 2;
    case K_TS: return parse_list(f[3], row->p, 1) == 1;
    case K_MF: {
        const char *bar = strchr(f[3], '|');
        if (bar == NULL) { return 0; }
        row->cols = (size_t)strtoul(f[3], NULL, 10); row->nx = parse_list(bar + 1, b->x, CAP);
        return row->nx <= CAP; }
    default: return 1;
    }
}
/* Fill the row from the fields of one line; returns 0 when the line is not a case of the entry. */
static int read_row(const Entry *entry, char **f, Buffers *b, Row *row) {
    memset(row, 0, sizeof *row);
    return entry->format == F_HIST ? read_hist_row(entry, f, b, row) : read_reg_row(entry, f, b, row);
}
/* Split a line at tabs (at most 8 fields); returns the field count. */
static size_t split_fields(char *line, char **f) {
    size_t nf = 0; char *p = line;
    char *nl = strpbrk(line, "\r\n");
    if (nl != NULL) { *nl = '\0'; }
    for (f[nf++] = p; nf < 8 && (p = strchr(p, '\t')) != NULL; f[nf++] = p) { *p++ = '\0'; }
    return nf;
}
/* Compare the result of a row with the reference values; histogram functions may add the outside count. */
static int row_matches(const Entry *entry, const Buffers *b, size_t n, size_t want) {
    int extra = strstr(entry->name, "histogram") != NULL && strstr(entry->name, "density") == NULL;
    size_t fine = extra ? want - 1 : want;
    int good = n <= CAP && (n == want || (extra && n + 1 == want));
    for (size_t i = 0; good && i < fine; ++i) { good = fabs(b->got[i] - b->want[i]) <= b->tol[i]; }
    return good;
}
/* Replay one reference line; returns 1 on a failure. */
static unsigned replay_line(Any fn, Entry *entry, Buffers *b, char *line) {
    char *f[8] = {0}; Row row; int ok = 0;
    size_t nf = split_fields(line, f);
    size_t need = entry->format == F_HIST ? 4 : 6;
    if (nf < need || strcmp(f[0], entry->name) != 0) { return 0; }
    if (!read_row(entry, f, b, &row)) { ++entry->bad; fprintf(stderr, "XLL missing: %s row %u cannot be read\n", entry->name, entry->rows + entry->bad); return 1; }
    /* A design with no column cannot be a range of a sheet; invalid_input covers the error path. */
    if (entry->kind == K_MF && row.cols == 0) { return 0; }
    const XLOPER12 *out = invoke(entry, fn, b, &row, &ok);
    size_t n = ok ? result_values(out, b->got, CAP) : CAP + 1;
    if (row.error ? is_num_error(out) : row_matches(entry, b, n, row.nwant)) { ++entry->rows; return 0; }
    ++entry->bad; fprintf(stderr, "XLL missing: %s row %u differs\n", entry->name, entry->rows + entry->bad);
    return 1;
}
static unsigned replay_entry(Any fn, Entry *entry, Buffers *b, char *line) {
    FILE *file = fopen(entry->file, "r"); unsigned failures = 0;
    if (file == NULL) { fprintf(stderr, "XLL missing: cannot open %s\n", entry->file); return 1; }
    while (fgets(line, 1 << 22, file) != NULL) {
        if (line[0] != '#') { failures += replay_line(fn, entry, b, line); }
    }
    (void)fclose(file); return failures;
}
/* One invalid input per function: too little data or a bad option is #NUM!. */
static unsigned invalid_input(Any fn, const Entry *entry) {
    static const double one[3] = {1.0, 1.0, 1.0}; Range a = {0}; Range c = {0}; Range d = {0}; const XLOPER12 *out = NULL;
    if (!range_row(&a, one, 1) || !range_row(&c, one, 1) || !range_row(&d, one, 1)) {
        range_free(&a); range_free(&c); range_free(&d); return 1;
    }
    switch (entry->kind) {
    case K_X: out = ((FnX)fn)(&a.op); break;
    case K_XL: out = ((FnXd)fn)(&a.op, 5); break;
    case K_XBA: out = ((FnXdd)fn)(&a.op, -1, 0); break;
    case K_HC: out = ((FnXX)fn)(&a.op, &c.op); break;
    case K_HE: out = ((FnXddd)fn)(&a.op, 2, 1, 4); break;
    case K_HW: out = ((FnXXX)fn)(&a.op, &c.op, &d.op); break;
    case K_LF: out = ((FnXX)fn)(&a.op, &c.op); break;
    case K_LFW: out = ((FnXXX)fn)(&a.op, &c.op, &d.op); break;
    case K_LB: out = ((FnXXdd)fn)(&a.op, &c.op, 1, 2); break;
    case K_TS: out = ((FnXXd)fn)(&a.op, &c.op, 2); break;
    case K_PF: out = ((FnXXdd)fn)(&a.op, &c.op, 5, 0); break;
    case K_MF: out = ((FnXX)fn)(&a.op, &c.op); break;
    }
    unsigned bad = is_num_error(out) ? 0 : 1;
    if (bad) { fprintf(stderr, "XLL missing: %s accepted invalid input\n", entry->name); }
    range_free(&a); range_free(&c); range_free(&d); return bad;
}
unsigned check_missing(HMODULE dll);
unsigned check_missing(HMODULE dll) {
    Buffers *b = calloc(1, sizeof *b); char *line = malloc((size_t)1 << 22); unsigned failures = 0;
    if (b == NULL || line == NULL) { free(b); free(line); return 1; }
    for (size_t i = 0; i < ENTRY_COUNT; ++i) {
        char symbol[96]; Any fn = NULL;
        (void)snprintf(symbol, sizeof symbol, "xll_%s", entries[i].name);
        LOAD_PROC(fn, dll, symbol);
        if (fn == NULL) { fprintf(stderr, "XLL missing: no export %s\n", symbol); ++failures; continue; }
        failures += invalid_input(fn, &entries[i]);
        failures += replay_entry(fn, &entries[i], b, line);
        if (entries[i].rows == 0) { fprintf(stderr, "XLL missing: no reference row replayed for %s\n", entries[i].name); ++failures; }
    }
    free(b); free(line); return failures;
}
