/* Given a console Excel host, verify registration and replay all statistical exports.
 * Arguments are the XLL and the native fixture results file. */
#include "xll_abi.h"
#include "docs.h"
#include "ricemath_descriptive_stats.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>

enum {
#define UDF(name, id, shape, help) INDEX_##name,
#include "udf_list.h"
#undef UDF
    UDF_COUNT
};
static unsigned failures;
static unsigned registrations;
static unsigned frees;
static unsigned seen[UDF_COUNT];
static int fail_register;
static int same_text(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
static void check(int condition) { if (!condition) { ++failures; } }
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {7, 'h', 'o', 's', 't', '.', 'e', 'x'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { ++failures; return 1; }
    ++registrations;
    check(same_text(args[6], "ricemath stats"));
    static const struct { const char *name; const char *procedure; const char *types; const char *args; const char *help; } entries[] = {
#define UDF(name, id, shape, help) {"STATS." #id, "xll_" #name, shape##_TYPE, shape##_ARGS, help},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i = 0; i < UDF_COUNT; ++i) {
        if (same_text(args[3], entries[i].name)) {
            ++seen[i]; check(same_text(args[1], entries[i].procedure));
            check(same_text(args[2], entries[i].types)); check(same_text(args[4], entries[i].args)); check(same_text(args[9], entries[i].help));
        }
    }
    result->xltype = fail_register ? xltypeErr : xltypeNum;
    result->val.num = 1;
    return xlretSuccess;
}
typedef XLOPER12 * (WINAPI *Xy)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *Xys)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 * (WINAPI *Xya)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 * (WINAPI *Xyas)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *);
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 * (WINAPI *Manager)(const XLOPER12 *);
static void same_bits(double actual, double expected) {
    uint64_t a = 0; uint64_t e = 0;
    memcpy(&a, &actual, sizeof a); memcpy(&e, &expected, sizeof e); check(a == e);
}
static void numeric(const XLOPER12 *result, double expected) {
    if (result == NULL || result->xltype != xltypeNum) { ++failures; return; }
    same_bits(result->val.num, expected);
}
static void pair_of(const XLOPER12 *result, double first, double second) {
    if (result == NULL || result->xltype != xltypeMulti || result->val.array.rows != 1 ||
        result->val.array.columns != 2 || result->val.array.lparray == NULL) { ++failures; return; }
    /* The type is exactly xltypeMulti: no xlbitDLLFree. */
    numeric(&result->val.array.lparray[0], first); numeric(&result->val.array.lparray[1], second);
}
static void error(const XLOPER12 *result, int expected) {
    check(result != NULL && result->xltype == xltypeErr && result->val.err == expected);
}
/* Made-up caller inputs, not oracle fixtures: five pairs with one swap. */
static double xs[5] = {1, 2, 3, 4, 5};
static double ys[5] = {2, 1, 4, 3, 5};
static double scratch_cells[15];
static double short_scratch[3];
static XLOPER12 range_x[5], range_y[5], range_s[15], range_short[3];
static XLOPER12 multi_x = {.val.array = {range_x, 1, 5}, .xltype = xltypeMulti};
static XLOPER12 multi_y = {.val.array = {range_y, 5, 1}, .xltype = xltypeMulti};
static XLOPER12 multi_s = {.val.array = {range_s, 3, 5}, .xltype = xltypeMulti};
static XLOPER12 multi_short = {.val.array = {range_short, 1, 3}, .xltype = xltypeMulti};
static void fill(XLOPER12 *cells, const double *values, size_t count) {
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
}
/* Each case: valid bits, bad alternative (#NUM!), length mismatch (#NUM!), text cell (#VALUE!). */
static void test_pearson(HMODULE dll) {
    Xy udf; LOAD_PROC(udf, dll, "xll_pearson"); double expected = 0;
    if (udf == NULL) { ++failures; return; }
    check(rm_stats_pearson(xs, 5, ys, 5, &expected, NULL) == 0);
    numeric(udf(&multi_x, &multi_y), expected);
    multi_y.val.array.rows = 4; error(udf(&multi_x, &multi_y), xlerrNum); multi_y.val.array.rows = 5;
    range_x[0].xltype = xltypeStr; error(udf(&multi_x, &multi_y), xlerrValue); range_x[0].xltype = xltypeNum;
    error(udf(NULL, &multi_y), xlerrValue);
}
static void test_spearman(HMODULE dll) {
    Xys udf; LOAD_PROC(udf, dll, "xll_spearman"); double expected = 0;
    if (udf == NULL) { ++failures; return; }
    check(rm_stats_spearman(xs, 5, ys, 5, scratch_cells, 15, &expected, NULL) == 0);
    numeric(udf(&multi_x, &multi_y, &multi_s), expected);
    error(udf(&multi_x, &multi_y, &multi_short), xlerrNum);
    range_y[4].xltype = xltypeErr; error(udf(&multi_x, &multi_y, &multi_s), xlerrValue); range_y[4].xltype = xltypeNum;
}
static void test_pearson_test(HMODULE dll) {
    Xya udf; LOAD_PROC(udf, dll, "xll_pearson_test"); RmStatsTestResult expected = {0, 0};
    if (udf == NULL) { ++failures; return; }
    for (int32_t alt = 0; alt < 3; ++alt) {
        check(rm_stats_pearson_test(xs, 5, ys, 5, alt, &expected, NULL) == 0);
        pair_of(udf(&multi_x, &multi_y, (double)alt), expected.statistic, expected.p_value);
    }
    error(udf(&multi_x, &multi_y, 3), xlerrNum); error(udf(&multi_x, &multi_y, 0.5), xlerrNum);
    error(udf(&multi_x, &multi_y, -1), xlerrNum); error(udf(&multi_x, &multi_y, 1e300), xlerrNum);
    multi_x.val.array.columns = 4; error(udf(&multi_x, &multi_y, 0), xlerrNum); multi_x.val.array.columns = 5;
}
static void test_spearman_test(HMODULE dll) {
    Xyas udf; LOAD_PROC(udf, dll, "xll_spearman_test"); RmStatsTestResult expected = {0, 0};
    if (udf == NULL) { ++failures; return; }
    check(rm_stats_spearman_test(xs, 5, ys, 5, 0, scratch_cells, 15, &expected, NULL) == 0);
    pair_of(udf(&multi_x, &multi_y, 0, &multi_s), expected.statistic, expected.p_value);
    error(udf(&multi_x, &multi_y, 3, &multi_s), xlerrNum);
    error(udf(&multi_x, &multi_y, 0, &multi_short), xlerrNum);
}
unsigned replay(HMODULE dll, const char *path);
unsigned check_missing(HMODULE dll);
unsigned check_limits(HMODULE dll);
unsigned check_ratio(HMODULE dll);
#include "stats.h"
int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    fill(range_x, xs, 5); fill(range_y, ys, 5);
    fill(range_s, scratch_cells, 15); fill(range_short, short_scratch, 3);
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 2; }
    Lifecycle open; LOAD_PROC(open, dll, "xlAutoOpen");
    Lifecycle close; LOAD_PROC(close, dll, "xlAutoClose");
    Manager manager; LOAD_PROC(manager, dll, "xlAddInManagerInfo12");
    if (open == NULL || close == NULL || manager == NULL) { return 2; }
    check(open() == 1); check(registrations == UDF_COUNT);
    const unsigned opened = registrations;
    for (size_t i = 0; i < UDF_COUNT; ++i) { check(seen[i] == 1); }
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(same_text(manager(&action), "ricemath stats"));
    action.val.num = 0; error(manager(&action), xlerrValue);
    action.xltype = xltypeInt; action.val.w = 1; check(same_text(manager(&action), "ricemath stats"));
    test_pearson(dll); test_spearman(dll); test_pearson_test(dll); test_spearman_test(dll);
    failures += check_docs(dll);
    failures += replay(dll, argv[2]);
    failures += check_missing(dll);
    failures += check_limits(dll);
    failures += check_ratio(dll);
    failures += check_stats(dll);
    check(frees > 1); check(close() == 1);
    fail_register = 1; check(open() == 0);
    check(FreeLibrary(dll) != 0);
    printf("XLL: %u registrations; %u failures\n", opened, failures);
    return failures == 0 ? 0 : 1;
}
