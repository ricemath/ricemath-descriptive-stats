/* MEX gateway over the ricemath-stats C library: one translation unit. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_stats.h"
#include "ricemath_stats_mex_table.h"

static void rmx_fail(const char *text)
{
    mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "%s", text);
}

static void rmx_raise(const char *name, int32_t code, const RmStatsErrorDetail *d)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:stats:%s", rm_stats_error_kind_name(code));
    mexErrMsgIdAndTxt(id, "%s: %s: %s", name, d->field, d->reason);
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

static void rmx_check_scalar(char kind, double v)
{
    if (kind == 'i' && (!(v >= -2147483648.0 && v <= 2147483647.0) || v != floor(v))) {
        rmx_fail("an integer argument is not an integer or is out of range");
    }
}

static mxArray *rmx_call(const mxArray *prhs[])
{
    const rmx_entry *e = rmx_find(prhs[1]);
    if (e == NULL) {
        return NULL;
    }
    if (!mxIsDouble(prhs[2]) || mxGetNumberOfElements(prhs[2]) != 1) {
        rmx_fail("the single flag must be a real scalar");
        return NULL;
    }
    const uint64_t *table = NULL;
    if (e->has_table != 0) {
        if (!mxIsUint64(prhs[3]) || mxGetNumberOfElements(prhs[3]) != 4) {
            rmx_fail("the table must be 4 uint64 values");
            return NULL;
        }
        table = (const uint64_t *)mxGetData(prhs[3]);
    }
    if (!mxIsDouble(prhs[4]) || mxGetM(prhs[4]) != e->nscalar) {
        rmx_fail("the scalar matrix must be double with one row per scalar argument");
        return NULL;
    }
    const size_t n = mxGetN(prhs[4]);
    mxArray *res = mxCreateDoubleMatrix((mwSize)e->nout, (mwSize)n, mxREAL);
    const double *s = mxGetPr(prhs[4]);
    double *o = mxGetPr(res);
    const int single = mxGetScalar(prhs[2]) != 0.0;
    for (size_t j = 0; j < n; j++) {
        for (size_t k = 0; k < e->nscalar; k++) {
            rmx_check_scalar(e->kinds[k], s[j * e->nscalar + k]);
        }
        RmStatsErrorDetail d;
        (void)memset(&d, 0, sizeof d);
        const int32_t code = e->fn(single, table, &s[j * e->nscalar], &o[j * e->nout], &d);
        if (code != 0) {
            rmx_raise(e->name, code, &d);
        }
    }
    return res;
}

static mxArray *rmx_functions(void)
{
    mxArray *list = mxCreateCellMatrix(1, (mwSize)RMX_COUNT);
    for (size_t i = 0; i < RMX_COUNT; i++) {
        mxSetCell(list, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    return list;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[16];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0])
        || mxGetString(prhs[0], command, sizeof command) != 0) {
        rmx_fail("usage: ricemath_stats_mex(command, ...) with at most one output");
        return;
    }
    if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_stats_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = rmx_functions();
    } else if (strcmp(command, "call") == 0 && nrhs == 5) {
        plhs[0] = rmx_call(prhs);
    } else {
        rmx_fail("unknown command or wrong argument count");
    }
}
