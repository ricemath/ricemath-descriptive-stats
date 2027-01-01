/* MEX gateway over the ricemath-descriptive-stats C library: one translation unit. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_descriptive_stats.h"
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

static double *rmx_load_d(const mxArray *a, size_t n)
{
    double *r = rmx_alloc(n, sizeof *r);
    for (size_t i = 0; i < n; i++) {
        r[i] = mxIsUint64(a) ? (double)((const uint64_t *)mxGetData(a))[i] : mxGetPr(a)[i];
    }
    return r;
}

static float *rmx_load_f(const mxArray *a, size_t n)
{
    float *r = rmx_alloc(n, sizeof *r);
    for (size_t i = 0; i < n; i++) {
        r[i] = mxIsUint64(a) ? (float)((const uint64_t *)mxGetData(a))[i] : (float)mxGetPr(a)[i];
    }
    return r;
}

/* Count argument of a buffer length; a negative or fractional value is not a count. */
static size_t rmx_count(double v)
{
    if (!(v >= 0.0 && v <= 2147483647.0) || v != floor(v)) {
        mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "a count argument is not a non-negative integer");
        return 0;
    }
    return (size_t)v;
}

/* Count vectors retain all uint64 bits. Floating inputs must be exact integers. */
static uint64_t *rmx_load_u(const mxArray *a, size_t n)
{
    uint64_t *r = rmx_alloc(n, sizeof *r);
    if (mxIsUint64(a)) {
        (void)memcpy(r, mxGetData(a), n * sizeof *r);
        return r;
    }
    for (size_t i = 0; i < n; i++) {
        const double value = mxGetPr(a)[i];
        if (!(value >= 0.0 && value <= 9007199254740992.0) || value != floor(value)) {
            mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "counts must be exact non-negative integers; use uint64 for large counts");
            return r;
        }
        r[i] = (uint64_t)value;
    }
    return r;
}

static size_t *rmx_load_z(const mxArray *a, size_t n)
{
    size_t *r = rmx_alloc(n, sizeof *r);
    uint64_t *counts = rmx_load_u(a, n);
    for (size_t i = 0; i < n; i++) {
        if (counts[i] > SIZE_MAX) {
            mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "a group size exceeds size_t");
            break;
        }
        r[i] = (size_t)counts[i];
    }
    mxFree(counts);
    return r;
}

/* Detection flags of a limit sample: 0 or 1; any other value stays an invalid flag for the C check. */
static uint8_t *rmx_flags_d(const double *v, size_t have, size_t want)
{
    uint8_t *r = rmx_alloc(want, sizeof *r);
    if (have != want) {
        mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "a flag vector and its sample need the same length");
        return r;
    }
    for (size_t i = 0; i < want; i++) {
        const double f = (double)v[i];
        r[i] = 2;
        if (f == 0.0) {
            r[i] = 0;
        }
        if (f == 1.0) {
            r[i] = 1;
        }
    }
    return r;
}

/* Sample sizes of a pooled sample as counts. */
static size_t *rmx_sizes_d(const double *v, size_t n)
{
    size_t *r = rmx_alloc(n, sizeof *r);
    for (size_t i = 0; i < n; i++) {
        r[i] = rmx_count((double)v[i]);
    }
    return r;
}

/* Detection flags of a limit sample: 0 or 1; any other value stays an invalid flag for the C check. */
static uint8_t *rmx_flags_f(const float *v, size_t have, size_t want)
{
    uint8_t *r = rmx_alloc(want, sizeof *r);
    if (have != want) {
        mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "a flag vector and its sample need the same length");
        return r;
    }
    for (size_t i = 0; i < want; i++) {
        const double f = (double)v[i];
        r[i] = 2;
        if (f == 0.0) {
            r[i] = 0;
        }
        if (f == 1.0) {
            r[i] = 1;
        }
    }
    return r;
}

/* Sample sizes of a pooled sample as counts. */
static size_t *rmx_sizes_f(const float *v, size_t n)
{
    size_t *r = rmx_alloc(n, sizeof *r);
    for (size_t i = 0; i < n; i++) {
        r[i] = rmx_count((double)v[i]);
    }
    return r;
}

/* The common length of two step vectors. */
static size_t rmx_same(size_t a, size_t b)
{
    if (a != b) {
        mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "the input vectors need matching lengths");
    }
    return a;
}

/* Number of bins of an edge list; no edges give no bins. */
static size_t rmx_bins(size_t edges_len)
{
    return edges_len == 0 ? 0 : edges_len - 1;
}

#include "ricemath_descriptive_stats_mex_table.h"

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
            if (v == NULL || (!mxIsDouble(v) && !mxIsUint64(v)) || mxIsComplex(v) || mxIsSparse(v)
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

static mxArray *rmx_detail(const RmStatsErrorDetail *d)
{
    const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
    const char *numbers[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t counts[] = {d->expected, d->found, d->index};
    const double values[] = {d->expected_value, d->found_value};
    mxArray *r = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(r, 0, "status", mxCreateDoubleScalar((double)d->code));
    mxSetField(r, 0, "kind_name", mxCreateString(rm_stats_error_kind_name(d->code)));
    mxSetField(r, 0, "code", mxCreateDoubleScalar((double)d->code));
    mxSetField(r, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(r, 0, "field", mxCreateString(d->field));
    mxSetField(r, 0, "reason", mxCreateString(d->reason));
    for (size_t i = 0; i < 5; i++) {
        if ((d->set & (UINT32_C(1) << i)) != 0) {
            mxArray *v;
            if (i < 3) {
                v = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(v) = counts[i];
            } else {
                v = mxCreateDoubleScalar(values[i - 3]);
            }
            (void)mxAddField(r, numbers[i]);
            mxSetField(r, 0, numbers[i], v);
        }
    }
    return r;
}

static size_t rmx_out_length(const rmx_entry *e, const mxArray *prhs[], const double *s0)
{
    if (e->outlen != NULL) {
        return e->outlen(prhs[3], s0);
    }
    return e->vector_out != 0 ? mxGetNumberOfElements(mxGetCell(prhs[3], 0)) : e->nout;
}

static void rmx_check_column(const rmx_entry *e, const mxArray *prhs[], const double *col, size_t nout)
{
    for (size_t k = 0; k < e->nscalar; k++) {
        const double v = col[k];
        if (e->kinds[k] == 'i' && (!(v >= -2147483648.0 && v <= 2147483647.0) || v != floor(v))) {
            rmx_fail("an integer argument is not an integer or is out of range");
        }
    }
    if (e->outlen != NULL && e->outlen(prhs[3], col) != nout) {
        rmx_fail("the output length differs between the broadcast columns");
    }
}

static mxArray *rmx_call(const mxArray *prhs[], mxArray **detail)
{
    const rmx_entry *e = rmx_find(prhs[1]);
    if (e == NULL || rmx_args_ok(e, prhs) == 0) {
        return NULL;
    }
    const uint64_t *table = e->has_table != 0 ? (const uint64_t *)mxGetData(prhs[3]) : NULL;
    const size_t n = mxGetN(prhs[4]);
    const size_t n0 = e->nscalar == 0 || n == 0 ? 0 : e->nscalar;
    const double *s0 = n0 == 0 ? NULL : mxGetPr(prhs[4]);
    const size_t nout = rmx_out_length(e, prhs, s0);
    mxArray *res = mxCreateDoubleMatrix((mwSize)nout, (mwSize)n, mxREAL);
    double empty = 0.0;
    const double *s = e->nscalar == 0 ? &empty : mxGetPr(prhs[4]);
    double *o = nout == 0 ? &empty : mxGetPr(res);
    for (size_t j = 0; j < n; j++) {
        rmx_check_column(e, prhs, s + j * e->nscalar, nout);
        RmStatsErrorDetail d;
        (void)memset(&d, 0, sizeof d);
        const int single = mxGetScalar(prhs[2]) != 0.0;
        const int32_t code = e->fn(single, table, s + j * e->nscalar, prhs[3], o + j * nout, &d);
        if (code != 0) {
            *detail = rmx_detail(&d);
            mxDestroyArray(res);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return res;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[16];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0])
        || mxGetString(prhs[0], command, sizeof command) != 0) {
        rmx_fail("usage: ricemath_descriptive_stats_mex(command, ...) with at most two outputs");
    } else if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_stats_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RMX_COUNT);
        for (size_t i = 0; i < RMX_COUNT; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rmx_table[i].name));
        }
    } else if (strcmp(command, "call") == 0 && nrhs == 5) {
        mxArray *detail = NULL;
        plhs[0] = rmx_call(prhs, &detail);
        if (nlhs > 1) {
            plhs[1] = detail != NULL ? detail : mxCreateDoubleMatrix(0, 0, mxREAL);
        } else if (detail != NULL) {
            mxDestroyArray(detail);
            rmx_fail("request two gateway outputs for C error details");
        }
    } else {
        rmx_fail("unknown command or wrong argument count");
    }
}
