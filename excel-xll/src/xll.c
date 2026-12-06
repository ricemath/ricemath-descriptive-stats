#include "xll_abi.h"
#include "ricemath_stats.h"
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
    pair[0].xltype = xltypeNum; pair[0].val.num = first;
    pair[1].xltype = xltypeNum; pair[1].val.num = second;
    result.xltype = xltypeMulti; result.val.array.lparray = pair;
    result.val.array.rows = 1; result.val.array.columns = 2; return &result;
}
typedef struct { double *data; size_t len; } Cells;
/* Coerce a range to a multi, row by row. With values set every cell must be a number. */
static int read_cells(XLOPER12 *input, Cells *out, int values) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    out->data = NULL; out->len = 0;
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
    if (valid) { out->len = count; } else { free(out->data); out->data = NULL; }
    XLOPER12 *owned[] = {&multi};
    (void)excel12v(xlFree, NULL, 1, owned);
    return valid;
}
/* The checked integer: finite, whole and in the int32 range; the library judges the value. */
static int read_code(double value, int32_t *code) {
    if (!(value >= -2147483648.0 && value <= 2147483647.0) || floor(value) != value) { return 0; }
    *code = (int32_t)value; return 1;
}
typedef struct { Cells x; Cells y; Cells s; int32_t alt; } Inputs;
static void release(Inputs *in) { free(in->x.data); free(in->y.data); free(in->s.data); }
static int load(Inputs *in, XLOPER12 *x, XLOPER12 *y, XLOPER12 *scratch, int has_scratch) {
    int ok = read_cells(x, &in->x, 1) && read_cells(y, &in->y, 1);
    return ok && (!has_scratch || read_cells(scratch, &in->s, 0));
}
typedef int32_t (*ScalarFn)(const double *, size_t, const double *, size_t, double *, RmStatsErrorDetail *);
typedef int32_t (*ScalarScratchFn)(const double *, size_t, const double *, size_t, double *, size_t, double *, RmStatsErrorDetail *);
typedef int32_t (*TestFn)(const double *, size_t, const double *, size_t, int32_t, RmStatsTestResult *, RmStatsErrorDetail *);
typedef int32_t (*TestScratchFn)(const double *, size_t, const double *, size_t, int32_t, double *, size_t, RmStatsTestResult *, RmStatsErrorDetail *);
static XLOPER12 *call_xy(ScalarFn function, XLOPER12 *x, XLOPER12 *y) {
    Inputs in = {0}; double value = 0; XLOPER12 *out;
    if (!load(&in, x, y, NULL, 0)) { out = error_result(xlerrValue); }
    else {
        int32_t code = function(in.x.data, in.x.len, in.y.data, in.y.len, &value, NULL);
        out = code != 0 ? fail(code) : number(value);
    }
    release(&in); return out;
}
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
#define MAKE_XY(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y) { return call_xy(rm_stats_##name, x, y); }
#define MAKE_XYS(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *s); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, XLOPER12 *s) { return call_xys(rm_stats_##name, x, y, s); }
#define MAKE_XYA(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a) { return call_xya(rm_stats_##name, x, y, a); }
#define MAKE_XYAS(name) \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a, XLOPER12 *s); \
    EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *x, XLOPER12 *y, double a, XLOPER12 *s) { return call_xyas(rm_stats_##name, x, y, a, s); }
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
#define UDF(name, id, shape, help) ok = register_udf(&module, "xll_" #name, shape##_TYPE, "STATS." #id, shape##_ARGS, help) && ok;
#include "udf_list.h"
#undef UDF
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
