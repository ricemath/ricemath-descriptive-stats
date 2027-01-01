#include "xll_abi.h"
#include "ricemath_descriptive_stats.h"
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <minwindef.h>
#include <libloaderapi.h>

#define MAX_CELLS ((size_t)1 << 22)
static ExcelCallback excel;
/* Excel12v argument order differs from the exported host callback order. */
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return excel(fn, count, args, out);
}
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 pair[2];
static XLOPER12 *error_result(int code) {
    result.xltype = xltypeErr; result.val.err = code; return &result;
}
/* Invalid input and no value are #NUM!; every other kind is #VALUE!. */
static XLOPER12 *fail(int32_t code) {
    int32_t kind = rm_stats_error_kind(code);
    return error_result(kind == RM_STATS_INVALID_INPUT || kind == RM_STATS_NO_VALUE ? xlerrNum : xlerrValue);
}
static XLOPER12 *number(double value) {
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
static XLOPER12 *row_of_two(double first, double second) {
    /* Keep successful NaN statistics canonical across optimization levels. */
    if (isnan(first)) { first = NAN; }
    if (isnan(second)) { second = NAN; }
    pair[0].xltype = xltypeNum; pair[0].val.num = first;
    pair[1].xltype = xltypeNum; pair[1].val.num = second;
    result.xltype = xltypeMulti; result.val.array.lparray = pair;
    result.val.array.rows = 1; result.val.array.columns = 2; return &result;
}
typedef struct { double *data; size_t len; size_t cols; } Cells;
/* Coerce a range to a multi, row by row. With values set every cell must be a number. */
static int read_cells(XLOPER12 *input, Cells *out, int values) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    out->data = NULL; out->len = 0; out->cols = 0;
    if (excel == NULL || input == NULL || excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    int valid = (multi.xltype & ~(uint32_t)xlbitXLFree) == xltypeMulti &&
        multi.val.array.rows >= 0 && multi.val.array.columns >= 0;
    size_t count = valid ? (size_t)multi.val.array.rows * (size_t)multi.val.array.columns : 0;
    valid = valid && count <= MAX_CELLS && (count == 0 || multi.val.array.lparray != NULL);
    if (valid) {
        out->data = calloc(count + 1, sizeof(double));
        valid = out->data != NULL;
    }
    for (size_t i = 0; valid && values && i < count; ++i) {
        const XLOPER12 *cell = &multi.val.array.lparray[i];
        if (cell->xltype != xltypeNum) { valid = 0; } else { out->data[i] = cell->val.num; }
    }
    if (valid) { out->len = count; out->cols = (size_t)multi.val.array.columns; } else { free(out->data); out->data = NULL; }
    XLOPER12 *owned[] = {&multi};
    (void)excel12v(xlFree, NULL, 1, owned);
    return valid;
}
/* The checked integer: finite, whole and in the int32 range; the library judges the value. */
static int read_code(double value, int32_t *code) {
    if (!(value >= -2147483648.0 && value <= 2147483647.0) || floor(value) != value) { return 0; }
    *code = (int32_t)value; return 1;
}
typedef struct { Cells x; Cells y; Cells s; Cells o; size_t *order; int32_t alt;
    RmStatsLineFit lf; RmStatsOriginFit of; RmStatsBand band; RmStatsTheilSen ts; RmStatsFitSummary fs;
    Cells c1; Cells c2; uint8_t *fx; uint8_t *fy; size_t *sizes; RmStatsAdK adk; RmStatsKaplanMeier km; RmStatsKaplanMeierMean kmm;
    RmStatsLogrank lr; RmStatsCensoredKendall gk; RmStatsRatio ratio; uint64_t *counts; RmStatsAnovaResult an; RmStatsKruskalWallisResult kw; RmStatsFTestResult ft; RmStatsLeveneResult lv; RmStatsBartlettResult bt; RmStatsCategorical cat; RmStatsSampleSummary desc; RmStatsGroupComparison cmp; RmStatsPairedComparison paired; RmStatsTTestResult tt; } Inputs;
static void release(Inputs *in) { free(in->x.data); free(in->y.data); free(in->s.data); free(in->o.data); free(in->order);
    free(in->counts); free(in->c1.data); free(in->c2.data); free(in->fx); free(in->fy); free(in->sizes); }
static int load(Inputs *in, XLOPER12 *x, XLOPER12 *y, XLOPER12 *scratch, int has_scratch) {
    int ok = read_cells(x, &in->x, 1) && read_cells(y, &in->y, 1);
    return ok && (!has_scratch || read_cells(scratch, &in->s, 0));
}
typedef int32_t (*ScalarScratchFn)(const double *, size_t, const double *, size_t, double *, size_t, double *, RmStatsErrorDetail *);
typedef int32_t (*TestFn)(const double *, size_t, const double *, size_t, int32_t, RmStatsTestResult *, RmStatsErrorDetail *);
typedef int32_t (*TestScratchFn)(const double *, size_t, const double *, size_t, int32_t, double *, size_t, RmStatsTestResult *, RmStatsErrorDetail *);
static XLOPER12 *call_xys(ScalarScratchFn function, XLOPER12 *x, XLOPER12 *y, XLOPER12 *scratch) {
    Inputs in = {0}; double value = 0; XLOPER12 *out;
    if (!load(&in, x, y, scratch, 1)) { out = error_result(xlerrValue); }
    else {
        int32_t code = function(in.x.data, in.x.len, in.y.data, in.y.len, in.s.data, in.s.len, &value, NULL);
        out = code != 0 ? fail(code) : number(value);
    }
    release(&in); return out;
}
static XLOPER12 *call_xya(TestFn function, XLOPER12 *x, XLOPER12 *y, double alternative) {
    Inputs in = {0}; RmStatsTestResult value = {0, 0}; XLOPER12 *out;
    if (!load(&in, x, y, NULL, 0)) { out = error_result(xlerrValue); }
    else if (!read_code(alternative, &in.alt)) { out = error_result(xlerrNum); }
    else {
        int32_t code = function(in.x.data, in.x.len, in.y.data, in.y.len, in.alt, &value, NULL);
        out = code != 0 ? fail(code) : row_of_two(value.statistic, value.p_value);
    }
    release(&in); return out;
}
static XLOPER12 *call_xyas(TestScratchFn function, XLOPER12 *x, XLOPER12 *y, double alternative, XLOPER12 *scratch) {
    Inputs in = {0}; RmStatsTestResult value = {0, 0}; XLOPER12 *out;
    if (!load(&in, x, y, scratch, 1)) { out = error_result(xlerrValue); }
    else if (!read_code(alternative, &in.alt)) { out = error_result(xlerrNum); }
    else {
        int32_t code = function(in.x.data, in.x.len, in.y.data, in.y.len, in.alt, in.s.data, in.s.len, &value, NULL);
        out = code != 0 ? fail(code) : row_of_two(value.statistic, value.p_value);
    }
    release(&in); return out;
}
#define EXPORT __declspec(dllexport)
#define MAKE_XYS(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *s); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *s) { return call_xys(rm_stats_##name, x, y, s); }
#define MAKE_XYA(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a) { return call_xya(rm_stats_##name, x, y, a); }
#define MAKE_XYAS(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a, XLOPER12 *s); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a, XLOPER12 *s) { return call_xyas(rm_stats_##name, x, y, a, s); }
/* Array results remain owned by this thread until its next array result. */
static XLOPER12 *vector(const Cells *cells) {
    static _Thread_local XLOPER12 *buffer;
    XLOPER12 *next = realloc(buffer, (cells->len + 1) * sizeof *next);
    if (next == NULL) { return error_result(xlerrValue); }
    buffer = next;
    for (size_t i = 0; i < cells->len; ++i) { buffer[i].xltype = xltypeNum; buffer[i].val.num = cells->data[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = buffer;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)cells->len; return &result;
}
static int rank_buffers(Inputs *in, XLOPER12 *o) {
    if (!read_cells(o, &in->o, 0)) { return 0; }
    in->order = calloc(in->s.len + 1, sizeof *in->order); return in->order != NULL;
}
static int table_counts(const Cells *cells, uint64_t table[4]) {
    if (cells->len != 4) { return 0; }
    for (size_t i = 0; i < 4; ++i) {
        double v = cells->data[i];
        if (!(v >= 0 && v < 18446744073709551616.0) || floor(v) != v) { return 0; }
        table[i] = (uint64_t)v;
    }
    return 1;
}
#define DX in.x.data, in.x.len
#define DY in.y.data, in.y.len
#define DS in.s.data, in.s.len
/* Each shape expands a typed call; Excel range copies never alias writable core buffers. */
#define WRAP(name, shape, loading, checking, call, answer) \
    EXPORT XLOPER12 *WINAPI xll_##name(shape##_PARAMS); \
    EXPORT XLOPER12 *WINAPI xll_##name(shape##_PARAMS) { \
        Inputs in = {0}; double value = 0; int32_t ca = 0; int32_t cb = 0; int32_t cc = 0; int32_t cd = 0; \
        RmStatsTestResult test = {0,0}; RmStatsInterval interval = {0,0}; uint64_t table[4] = {0}; \
        size_t sa = 0; size_t sb = 0; (void)sa; (void)sb; \
        (void)value; (void)ca; (void)cb; (void)cc; (void)cd; (void)test; (void)interval; (void)table; \
        XLOPER12 *out; \
        if (!(loading)) { out = error_result(xlerrValue); } \
        else if (!(checking)) { out = error_result(xlerrNum); } \
        else { int32_t code = (call); out = code != 0 ? fail(code) : (answer); } \
        release(&in); return out; \
    }
#define RX read_cells(x, &in.x, 1)
#define RS read_cells(s, &in.s, 0)
#define CA read_code(a, &ca)
#define TEST row_of_two(test.statistic, test.p_value)
#define MAKE_X(name) WRAP(name, X, RX, 1, rm_stats_##name(DX, &value, NULL), number(value))
#define MAKE_XB(name) WRAP(name, XB, RX, CA, rm_stats_##name(DX, ca, &value, NULL), number(value))
#define MAKE_XP(name) WRAP(name, XP, RX, 1, rm_stats_##name(DX, p, &value, NULL), number(value))
#define MAKE_XPK(name) WRAP(name, XPK, RX, CA, rm_stats_##name(DX, p, ca, &value, NULL), number(value))
#define MAKE_XS(name) WRAP(name, XS, RX && RS, 1, rm_stats_##name(DX, DS, &value, NULL), number(value))
#define MAKE_XYP(name) WRAP(name, XYP, load(&in,x,y,NULL,0), 1, rm_stats_##name(DX, DY, p, &value, NULL), number(value))
#define MAKE_XY(name) WRAP(name, XY, load(&in,x,y,NULL,0), 1, rm_stats_##name(DX, DY, &value, NULL), number(value))
#define MAKE_SORT(name) WRAP(name, SORT, RX, 1, rm_stats_##name(DX, NULL), vector(&in.x))
#define MAKE_RANK(name) WRAP(name, RANK, RX && RS && rank_buffers(&in, o), CA, rm_stats_##name(DX, ca, in.order, in.s.len, in.o.len, in.o.data, NULL), vector(&in.o))
#define MAKE_T(name) WRAP(name, T, RX, table_counts(&in.x, table), rm_stats_##name(table, &value, NULL), number(value))
#define MAKE_TA(name) WRAP(name, TA, RX, table_counts(&in.x, table) && CA, rm_stats_##name(table, ca, &test, NULL), TEST)
#define MAKE_TCA(name) WRAP(name, TCA, RX, table_counts(&in.x, table) && CA, rm_stats_##name(table, p, ca, &interval, NULL), row_of_two(interval.lower, interval.upper))
#define MAKE_MW(name) WRAP(name, MW, load(&in,x,y,s,1), CA && read_code(b,&cb) && read_code(c,&cc), rm_stats_##name(DX, DY, ca, cb, cc, DS, &test, NULL), TEST)
#define MAKE_WX(name) WRAP(name, WX, RX && RS, CA && read_code(b,&cb) && read_code(c,&cc) && read_code(d,&cd), rm_stats_##name(DX, ca, cb, cc, cd, DS, &test, NULL), TEST)

/* Whole count in 0..MAX_CELLS; the library judges the meaning. */
static int read_size(double value, size_t *out) {
    if (!(value >= 0 && value <= (double)MAX_CELLS) || floor(value) != value) { return 0; }
    *out = (size_t)value; return 1;
}
/* Row of n numbers; the result buffer is copied, so the caller may free its own. */
static XLOPER12 *numbers(double *values, size_t n) { Cells cells = {values, n, 0}; return vector(&cells); }
/* The output cells of a call: n doubles, zero filled. */
static int alloc_out(Inputs *in, size_t n) {
    if (n == 0 || n > MAX_CELLS) { return 0; }
    in->o.data = calloc(n, sizeof(double)); in->o.len = n; return in->o.data != NULL;
}
/* Histogram buffers for nbins bins: counts and cells for the answer. */
static int bins_buffers(Inputs *in, size_t nbins) {
    if (nbins > MAX_CELLS) { return 0; }
    in->order = calloc(nbins + 1, sizeof *in->order);
    if (in->order == NULL || !alloc_out(in, nbins + 1)) { return 0; }
    in->o.len = nbins; return 1;
}
static XLOPER12 *counts_answer(Inputs *in) {
    for (size_t i = 0; i < in->o.len; ++i) { in->o.data[i] = (double)in->order[i]; }
    return vector(&in->o);
}
static int edge_bins(Inputs *in, XLOPER12 *edges, XLOPER12 *x, int weighted, XLOPER12 *w) {
    int ok = read_cells(x, &in->x, 1) && read_cells(edges, &in->y, 1) && (!weighted || read_cells(w, &in->s, 1));
    return ok && bins_buffers(in, in->y.len > 0 ? in->y.len - 1 : 0);
}
static XLOPER12 *line_answer(const RmStatsLineFit *f) {
    double v[10] = {f->slope, f->intercept, f->slope_se, f->intercept_se, f->covariance, f->r_squared, f->residual_sd, f->t_slope, f->p_slope, f->df};
    return numbers(v, 10);
}
static XLOPER12 *origin_answer(const RmStatsOriginFit *f) {
    double v[7] = {f->slope, f->slope_se, f->r_squared, f->residual_sd, f->t_slope, f->p_slope, f->df};
    return numbers(v, 7);
}
static XLOPER12 *band_answer(const RmStatsBand *f) {
    double v[5] = {f->estimate, f->conf_lower, f->conf_upper, f->pred_lower, f->pred_upper};
    return numbers(v, 5);
}
static XLOPER12 *sen_answer(const RmStatsTheilSen *f) {
    double v[4] = {f->slope, f->intercept, f->slope_lower, f->slope_upper};
    return numbers(v, 4);
}
/* Coefficients, standard errors, then r squared, residual sd and df. */
static XLOPER12 *fit_answer(Inputs *in, size_t p) {
    in->o.data[2 * p] = in->fs.r_squared; in->o.data[2 * p + 1] = in->fs.residual_sd; in->o.data[2 * p + 2] = in->fs.df;
    return vector(&in->o);
}
/* Output and work cells of a polynomial or multiple fit with p columns. */
static int fit_buffers(Inputs *in, size_t p) {
    if (p == 0 || p > 4096 || in->y.len > MAX_CELLS) { return 0; }
    size_t work = rm_stats_fit_work_len(in->y.len, p);
    if (work > 4 * MAX_CELLS) { return 0; }
    in->s.data = calloc(work + 1, sizeof(double)); in->s.len = work;
    return in->s.data != NULL && alloc_out(in, 2 * p + 3);
}
static int theil_buffers(Inputs *in) {
    size_t work = rm_stats_theil_sen_work_len(in->x.len);
    if (work > 4 * MAX_CELLS) { return 0; }
    in->s.data = calloc(work + 1, sizeof(double)); in->s.len = work; return in->s.data != NULL;
}
#define SA read_size(a, &sa)
#define LXY load(&in, x, y, NULL, 0)
#define MAKE_XL(name) WRAP(name, XL, RX, SA, rm_stats_##name(DX, sa, &value, NULL), number(value))
#define MAKE_XLV(name) WRAP(name, XL, RX && SA && alloc_out(&in, sa + 1), 1, rm_stats_##name(DX, sa, in.o.data, in.o.len, NULL), vector(&in.o))
#define MAKE_XBA(name) WRAP(name, XBA, RX, 1, rm_stats_##name(DX, a, b, &value, NULL), number(value))
#define MAKE_HC(name) WRAP(name, HC, edge_bins(&in, y, x, 0, NULL), 1, rm_stats_##name(DX, in.y.data, in.y.len, in.order, in.o.len, &sa, NULL), counts_answer(&in))
#define MAKE_HD(name) WRAP(name, HC, edge_bins(&in, y, x, 0, NULL), 1, rm_stats_##name(DX, in.y.data, in.y.len, in.order, in.o.len, in.o.data, in.o.len, NULL), vector(&in.o))
#define MAKE_HEC(name) WRAP(name, HE, RX && read_size(c, &sb) && bins_buffers(&in, sb), 1, rm_stats_##name(DX, a, b, sb, in.order, in.o.len, &sa, NULL), counts_answer(&in))
#define MAKE_HED(name) WRAP(name, HE, RX && read_size(c, &sb) && bins_buffers(&in, sb), 1, rm_stats_##name(DX, a, b, sb, in.order, in.o.len, in.o.data, in.o.len, NULL), vector(&in.o))
#define MAKE_HW(name) WRAP(name, HW, edge_bins(&in, s, x, 0, NULL) && read_cells(y, &in.s, 1), 1, rm_stats_##name(DX, in.s.data, in.s.len, in.y.data, in.y.len, in.o.data, in.o.len, &value, NULL), vector(&in.o))
#define MAKE_HWD(name) WRAP(name, HW, edge_bins(&in, s, x, 0, NULL) && read_cells(y, &in.s, 1), 1, rm_stats_##name(DX, in.s.data, in.s.len, in.y.data, in.y.len, in.o.data, in.o.len, NULL), vector(&in.o))
#define MAKE_LF(name) WRAP(name, LF, LXY, 1, rm_stats_##name(DX, DY, &in.lf, NULL), line_answer(&in.lf))
#define MAKE_LFW(name) WRAP(name, LFW, LXY && read_cells(s, &in.s, 1), 1, rm_stats_##name(DX, DY, DS, &in.lf, NULL), line_answer(&in.lf))
#define MAKE_LFO(name) WRAP(name, LF, LXY, 1, rm_stats_##name(DX, DY, &in.of, NULL), origin_answer(&in.of))
#define MAKE_LB(name) WRAP(name, LB, LXY, 1, rm_stats_##name(DX, DY, a, b, &in.band, NULL), band_answer(&in.band))
#define MAKE_TS(name) WRAP(name, TS, LXY && theil_buffers(&in), 1, rm_stats_##name(DX, DY, a, in.s.data, in.s.len, &in.ts, NULL), sen_answer(&in.ts))
#define MAKE_PF(name) WRAP(name, PF, LXY && SA && sa < 4096 && fit_buffers(&in, sa + 1), 1, rm_stats_##name(DX, DY, sa, b, DS, in.o.data, sa + 1, in.o.data + sa + 1, sa + 1, &in.fs, NULL), fit_answer(&in, sa + 1))
#define MAKE_MF(name) WRAP(name, MF, LXY && fit_buffers(&in, in.x.cols), 1, rm_stats_##name(DX, in.x.cols, DY, DS, in.o.data, in.x.cols, in.o.data + in.x.cols, in.x.cols, &in.fs, NULL), fit_answer(&in, in.x.cols))
/* Flag cells: whole numbers 0 to 255; the library judges which flags are valid. */
static int flag_array(const Cells *cells, uint8_t **out) {
    *out = calloc(cells->len + 1, sizeof **out);
    if (*out == NULL) { return 0; }
    for (size_t i = 0; i < cells->len; ++i) {
        double v = cells->data[i];
        if (!(v >= 0 && v <= 255) || floor(v) != v) { return 0; }
        (*out)[i] = (uint8_t)v;
    }
    return 1;
}
/* Sample sizes: whole numbers 0 to MAX_CELLS. */
static int size_array(const Cells *cells, size_t **out) {
    *out = calloc(cells->len + 1, sizeof **out);
    if (*out == NULL) { return 0; }
    for (size_t i = 0; i < cells->len; ++i) {
        if (!read_size(cells->data[i], &(*out)[i])) { return 0; }
    }
    return 1;
}
/* Work cells: a length over the cap becomes 0, so the library reports the short scratch. */
static int scratch_alloc(Inputs *in, size_t n) {
    if (n > 4 * MAX_CELLS) { n = 0; }
    in->s.data = calloc(n + 1, sizeof(double)); in->s.len = n; return in->s.data != NULL;
}
static int order_alloc(Inputs *in, size_t n) {
    in->order = calloc(n + 1, sizeof *in->order); return in->order != NULL;
}
/* Product-limit buffers: an order list and three output columns of one entry per value. */
static int km_buffers(Inputs *in) {
    size_t n = in->x.len;
    in->o.data = calloc(3 * n + 1, sizeof(double)); in->o.len = 3 * n;
    return order_alloc(in, n) && in->o.data != NULL;
}
/* A NaN result is canonical. */
static double clean(double v) { return isnan(v) ? (double)NAN : v; }
/* A row of n numbers. */
static XLOPER12 *row_of(const double *values, size_t n) {
    double copy[5];
    for (size_t i = 0; i < n && i < 5; ++i) { copy[i] = clean(values[i]); }
    return numbers(copy, n);
}
static XLOPER12 *km_answer(Inputs *in) {
    static _Thread_local XLOPER12 *grid;
    size_t n = in->x.len; size_t rows = in->km.steps < n ? in->km.steps + 1 : n + 1;
    XLOPER12 *next = realloc(grid, 3 * rows * sizeof *next);
    if (next == NULL) { return error_result(xlerrValue); }
    grid = next;
    const double head[3] = {(double)in->km.steps, in->km.below_first, in->km.below_first_variance};
    for (size_t c = 0; c < 3; ++c) { grid[c].xltype = xltypeNum; grid[c].val.num = clean(head[c]); }
    for (size_t r = 1; r < rows; ++r) {
        for (size_t c = 0; c < 3; ++c) {
            double v = in->o.data[c * n + r - 1];
            grid[3 * r + c].xltype = xltypeNum; grid[3 * r + c].val.num = clean(v);
        }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = grid;
    result.val.array.rows = (int32_t)rows; result.val.array.columns = 3; return &result;
}
#define SB read_size(b, &sb)
#define TESTROW row_of_two(test.statistic, test.p_value)
#define MAKE_D1(name) WRAP(name, D1, 1, 1, rm_stats_##name(a, &value, NULL), number(value))
#define MAKE_KE(name) WRAP(name, KE, 1, read_size(a, &sa) && scratch_alloc(&in, rm_stats_ks_one_sample_work_len(sa)), rm_stats_##name(sa, b, DS, &value, NULL), number(value))
#define MAKE_AS(name) WRAP(name, AS, 1, SB, rm_stats_##name(a, sb, &value, NULL), number(value))
#define MAKE_ASC(name) WRAP(name, ASC, 1, SB, rm_stats_##name(a, sb, c, &value, NULL), number(value))
#define MAKE_CV(name) WRAP(name, CV, RX, 1, rm_stats_##name(DX, &test, NULL), TESTROW)
#define MAKE_KS1(name) WRAP(name, KS1, RX, CA && scratch_alloc(&in, rm_stats_ks_one_sample_work_len(in.x.len)), rm_stats_##name(DX, ca, DS, &test, NULL), TESTROW)
#define MAKE_KS2(name) WRAP(name, KS2, LXY, CA && scratch_alloc(&in, in.x.len + 2 * in.y.len + 1), rm_stats_##name(DX, DY, ca, DS, &test, NULL), TESTROW)
#define MAKE_KU2(name) WRAP(name, KU2, LXY, scratch_alloc(&in, in.x.len + in.y.len), rm_stats_##name(DX, DY, DS, &test, NULL), TESTROW)
#define MAKE_ADK(name) WRAP(name, ADK, LXY, size_array(&in.y, &in.sizes) && scratch_alloc(&in, 2 * in.x.len), rm_stats_##name(DX, in.sizes, in.y.len, DS, &in.adk, NULL), row_of((const double[]){in.adk.statistic, in.adk.mean, in.adk.variance, in.adk.p_value}, 4))
#define KM_LOAD (RX && read_cells(y, &in.c1, 1) && km_buffers(&in))
#define KM_CHECK (in.c1.len == in.x.len && flag_array(&in.c1, &in.fx) && CA)
#define MAKE_KM(name) WRAP(name, KM, KM_LOAD, KM_CHECK, rm_stats_##name(DX, in.fx, ca, in.order, in.x.len, in.o.data, in.o.data + in.x.len, in.o.data + 2 * in.x.len, in.x.len, &in.km, NULL), km_answer(&in))
#define MAKE_KMM(name) WRAP(name, KMM, KM_LOAD, KM_CHECK, rm_stats_kaplan_meier_mean(DX, in.fx, ca, in.order, in.x.len, &in.kmm, NULL), row_of((const double[]){in.kmm.mean, in.kmm.variance, (double)in.kmm.restricted}, 3))
#define STEPS_LOAD (read_cells(x, &in.x, 1) && read_cells(y, &in.y, 1))
#define MAKE_KMA(name) WRAP(name, KMA, STEPS_LOAD, in.x.len == in.y.len, rm_stats_##name(a, DX_P, DY_P, in.x.len, b, &value, NULL), number(value))
#define DX_P in.x.data
#define DY_P in.y.data
#define MAKE_KMQ(name) MAKE_KMA(name)
#define MAKE_KMI(name) WRAP(name, KMI, 1, read_code(c, &ca), rm_stats_##name(a, b, ca, d, &interval, NULL), row_of_two(interval.lower, interval.upper))
#define MAKE_LR(name) WRAP(name, LR, read_cells(x, &in.x, 1) && read_cells(xd, &in.c1, 1) && read_cells(y, &in.y, 1) && read_cells(yd, &in.c2, 1) && order_alloc(&in, in.x.len + in.y.len), \
    in.c1.len == in.x.len && in.c2.len == in.y.len && flag_array(&in.c1, &in.fx) && flag_array(&in.c2, &in.fy) && read_code(a, &ca) && read_code(b, &cb) && read_code(c, &cc), \
    rm_stats_##name(DX, in.fx, DY, in.fy, ca, cb, cc, in.order, in.x.len + in.y.len, &in.lr, NULL), \
    row_of((const double[]){in.lr.score, in.lr.variance, in.lr.statistic, in.lr.p_value}, 4))
#define MAKE_GK(name) WRAP(name, GK, read_cells(x, &in.x, 1) && read_cells(xd, &in.c1, 1) && read_cells(y, &in.y, 1) && read_cells(yd, &in.c2, 1), \
    in.c1.len == in.x.len && in.c2.len == in.y.len && flag_array(&in.c1, &in.fx) && flag_array(&in.c2, &in.fy) && read_code(a, &ca) && read_code(b, &cb) && read_code(c, &cc), \
    rm_stats_##name(DX, in.fx, ca, DY, in.fy, cb, cc, &in.gk, NULL), \
    row_of((const double[]){in.gk.tau, in.gk.score, in.gk.variance, in.gk.statistic, in.gk.p_value}, 5))
/* Ratio of means: one row of eight cells. A limit that does not exist is #N/A; the last cell names the kind. */
static XLOPER12 *ratio_answer(const RmStatsRatio *r) {
    static _Thread_local XLOPER12 cells[8];
    static _Thread_local XCHAR name[16];
    static const char *const kinds[] = {"bounded", "outside", "at_most", "at_least", "unlimited"};
    const double v[7] = {r->ratio, r->df, r->t_quantile, r->lower, r->upper, r->up_to, r->from};
    if (r->kind < 0 || r->kind > 4) { return error_result(xlerrValue); }
    for (size_t i = 0; i < 7; ++i) {
        if (i >= 3 && isnan(v[i])) { cells[i].xltype = xltypeErr; cells[i].val.err = xlerrNA; }
        else { cells[i].xltype = xltypeNum; cells[i].val.num = clean(v[i]); }
    }
    const char *text = kinds[r->kind]; size_t len = strlen(text);
    name[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { name[i + 1] = (unsigned char)text[i]; }
    cells[7].xltype = xltypeStr; cells[7].val.str = name;
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = 1; result.val.array.columns = 8; return &result;
}
#define MAKE_RM(name) WRAP(name, RM, LXY, read_code(a, &ca), rm_stats_##name(DX, DY, ca, b, &in.ratio, NULL), ratio_answer(&in.ratio))
#define MAKE_RS(name) WRAP(name, RS, 1, read_size(n1, &sa) && read_size(n2, &sb) && read_code(a, &ca), rm_stats_##name(m1, s1, sa, m2, s2, sb, ca, b, &in.ratio, NULL), ratio_answer(&in.ratio))
#define MAKE_RP(name) WRAP(name, RP, LXY, 1, rm_stats_##name(DX, DY, a, &in.ratio, NULL), ratio_answer(&in.ratio))
static void text(XLOPER12 *out, XCHAR *buffer, const char *ascii);
#include "stats.h"
#define UDF(name, id, shape, help) MAKE_##shape(name)
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *out, XCHAR *buffer, const char *ascii) {
    size_t len = strlen(ascii);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    out->xltype = xltypeStr; out->val.str = buffer;
}
static int register_udf(XLOPER12 *module, const char *procedure, const char *types, const char *name, const char *arguments, const char *help) {
    const char *strings[] = {procedure, types, name, arguments, "1", "ricemath stats", "", "", help};
    XCHAR buffers[9][256]; XLOPER12 values[9]; XLOPER12 registered = {0}; XLOPER12 *args[10];
    args[0] = module;
    for (size_t i = 0; i < 9; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; } /* macro_type is numeric */
        else { text(&values[i], buffers[i], strings[i]); }
        args[i + 1] = &values[i];
    }
    return excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
EXPORT int WINAPI xlAutoOpen(void);
EXPORT int WINAPI xlAutoOpen(void) {
    LOAD_PROC(excel, GetModuleHandleW(NULL), "MdCallBack12");
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    static const struct { const char *procedure; const char *types; const char *name; const char *args; const char *help; } entries[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape##_TYPE, "STATS." #id, shape##_ARGS, help},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < sizeof entries / sizeof entries[0]; ++i) {
        int registered = register_udf(&module, entries[i].procedure, entries[i].types, entries[i].name, entries[i].args, entries[i].help);
        ok = registered && ok;
    }
    XLOPER12 *owned[] = {&module}; (void)excel12v(xlFree, NULL, 1, owned); return ok;
}
EXPORT int WINAPI xlAutoClose(void);
EXPORT int WINAPI xlAutoClose(void) { return 1; }
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || !((action->xltype == xltypeNum && action->val.num == 1) || (action->xltype == xltypeInt && action->val.w == 1))) { return error_result(xlerrValue); }
    text(&result, buffer, "ricemath stats"); return &result;
}
