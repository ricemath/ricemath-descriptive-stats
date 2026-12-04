/* MEX gateway over the ricemath-stats C library: one translation unit. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_stats.h"
static size_t rmx_product(size_t a, size_t b)
{
    if (b != 0 && a > SIZE_MAX / b) {
        mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "buffer size overflow");
        return 0;
    }
    return a * b;
}

static void *rmx_alloc(size_t n, size_t width)
{
    (void)rmx_product(n, width);
    return mxCalloc(n == 0 ? 1 : n, width);
}

#include "ricemath_stats_mex_table.h"

static void rmx_fail(const char *text)
{
    mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "%s", text);
}

static const rmx_entry *rmx_find(const mxArray *name)
{
    char buf[96];
    if (!mxIsChar(name) || mxGetString(name, buf, sizeof buf) != 0) {
        rmx_fail("the function name must be a short character vector");
        return NULL;
    }
    for (size_t i = 0; i < RMX_COUNT; i++) {
        if (strcmp(rmx_table[i].name, buf) == 0) {
            return &rmx_table[i];
        }
    }
    rmx_fail("unknown function name");
    return NULL;
}

static int rmx_args_ok(const rmx_entry *e, const mxArray *prhs[])
{
    const int flag = mxIsDouble(prhs[2]) && mxGetNumberOfElements(prhs[2]) == 1;
    const int table = e->has_table == 0 || (mxIsUint64(prhs[3]) && mxGetNumberOfElements(prhs[3]) == 4);
    const int scalars = mxIsDouble(prhs[4]) && !mxIsComplex(prhs[4])
        && !mxIsSparse(prhs[4]) && mxGetM(prhs[4]) == e->nscalar;
    if (e->nvector != 0) {
        if (!mxIsCell(prhs[3]) || mxGetNumberOfElements(prhs[3]) != e->nvector) {
            rmx_fail("expected a cell per vector input");
            return 0;
        }
        for (size_t i = 0; i < e->nvector; i++) {
            const mxArray *v = mxGetCell(prhs[3], (mwIndex)i);
            if (v == NULL || !mxIsDouble(v) || mxIsComplex(v) || mxIsSparse(v)
                || (mxGetNumberOfElements(v) != 0 && mxGetM(v) != 1 && mxGetN(v) != 1)) {
                rmx_fail("expected a real full double vector");
                return 0;
            }
        }
    }
    if (flag == 0 || table == 0 || scalars == 0) {
        rmx_fail("bad single flag, table (4 uint64 values) or scalar matrix (one row per scalar)");
        return 0;
    }
    return 1;
}

static mxArray *rmx_call(const mxArray *prhs[])
{
    const rmx_entry *e = rmx_find(prhs[1]);
    if (e == NULL || rmx_args_ok(e, prhs) == 0) {
        return NULL;
    }
    const uint64_t *table = e->has_table != 0 ? (const uint64_t *)mxGetData(prhs[3]) : NULL;
    const size_t n = mxGetN(prhs[4]);
    const size_t nout = e->vector_out != 0
        ? mxGetNumberOfElements(mxGetCell(prhs[3], 0)) : e->nout;
    mxArray *res = mxCreateDoubleMatrix((mwSize)nout, (mwSize)n, mxREAL);
    double empty = 0.0;
    const double *s = e->nscalar == 0 ? &empty : mxGetPr(prhs[4]);
    double *o = nout == 0 ? &empty : mxGetPr(res);
    for (size_t j = 0; j < n; j++) {
        for (size_t k = 0; k < e->nscalar; k++) {
            const double v = s[(j * e->nscalar) + k];
            if (e->kinds[k] == 'i' && (!(v >= -2147483648.0 && v <= 2147483647.0) || v != floor(v))) {
                rmx_fail("an integer argument is not an integer or is out of range");
            }
        }
        RmStatsErrorDetail d;
        (void)memset(&d, 0, sizeof d);
        const int single = mxGetScalar(prhs[2]) != 0.0;
        const int32_t code = e->fn(single, table, s + j * e->nscalar, prhs[3], o + j * nout, &d);
        if (code != 0) {
            char id[64];
            (void)snprintf(id, sizeof id, "ricemath:stats:%s", rm_stats_error_kind_name(code));
            mexErrMsgIdAndTxt(id, "%s: %s: %s", e->name, d.field, d.reason);
        }
    }
    return res;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[16];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0])
        || mxGetString(prhs[0], command, sizeof command) != 0) {
        rmx_fail("usage: ricemath_stats_mex(command, ...) with at most one output");
    } else if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_stats_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RMX_COUNT);
        for (size_t i = 0; i < RMX_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rmx_table[i].name));
        }
    } else if (strcmp(command, "call") == 0 && nrhs == 5) {
        plhs[0] = rmx_call(prhs);
    } else {
        rmx_fail("unknown command or wrong argument count");
    }
}
