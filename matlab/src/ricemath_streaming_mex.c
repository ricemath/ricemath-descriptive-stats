/* MEX gateway for the running statistics: the state is a row of 8 uint64 words that the caller owns. */
#include <stdint.h>
#include <string.h>
#include "mex.h"
#include "ricemath_descriptive_stats.h"

enum { RMX_NONE, RMX_COUNT_RESULT, RMX_REAL };
#define RMX_COUNT RMX_COUNT_RESULT

typedef struct rmx_stream_entry {
    const char *name;
    int32_t (*fn)(void *, const void *, const double *, size_t, size_t, double *, uint64_t *, RmStatsErrorDetail *);
    int kind;
} rmx_stream_entry;

#include "ricemath_streaming_table.h"

static void rmx_fail(const char *text)
{
    mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "%s", text);
}

static int rmx_is_state(const mxArray *a)
{
    return mxIsUint64(a) && mxGetNumberOfElements(a) == 8U;
}

static mxArray *rmx_detail(const RmStatsErrorDetail *d)
{
    const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *r = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(r, 0, "status", mxCreateDoubleScalar((double)d->code));
    mxSetField(r, 0, "kind_name", mxCreateString(rm_stats_error_kind_name(d->code)));
    mxSetField(r, 0, "code", mxCreateDoubleScalar((double)d->code));
    mxSetField(r, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(r, 0, "field", mxCreateString(d->field));
    mxSetField(r, 0, "reason", mxCreateString(d->reason));
    return r;
}

static const rmx_stream_entry *rmx_find(const mxArray *name)
{
    char buf[96];
    if (!mxIsChar(name) || mxGetString(name, buf, sizeof buf) != 0) {
        rmx_fail("the function name must be a short character vector");
        return NULL;
    }
    for (size_t i = 0; i < RMX_STREAM_COUNT; i++) {
        if (strcmp(rmx_stream_table[i].name, buf) == 0) {
            return &rmx_stream_table[i];
        }
    }
    rmx_fail("unknown function name");
    return NULL;
}

/* [state, value, err] = ricemath_streaming_mex(name, state, other_or_a, b) */
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    if (nrhs != 5 || nlhs > 3 || !rmx_is_state(prhs[1]) || !mxIsUint64(prhs[2]) || !mxIsDouble(prhs[3])
        || !mxIsDouble(prhs[4])) {
        rmx_fail("usage: [state, value, err] = ricemath_streaming_mex(name, state, other, a, b)");
        return;
    }
    const rmx_stream_entry *e = rmx_find(prhs[0]);
    if (e == NULL) {
        return;
    }
    plhs[0] = mxDuplicateArray(prhs[1]);
    const void *other = mxGetNumberOfElements(prhs[2]) == 8U ? mxGetData(prhs[2]) : NULL;
    double value = 0.0;
    uint64_t count = 0U;
    RmStatsErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    const double empty = 0.0;
    const double *a = mxGetNumberOfElements(prhs[3]) == 0U ? &empty : mxGetPr(prhs[3]);
    const double *b = mxGetNumberOfElements(prhs[4]) == 0U ? &empty : mxGetPr(prhs[4]);
    const size_t na = mxGetNumberOfElements(prhs[3]);
    const size_t nb = mxGetNumberOfElements(prhs[4]);
    double *joined = mxCalloc(na + nb == 0U ? 1U : na + nb, sizeof *joined);
    (void)memcpy(joined, a, na * sizeof *joined);
    (void)memcpy(joined + na, b, nb * sizeof *joined);
    const int32_t code = e->fn(mxGetData(plhs[0]), other, joined, na, nb, &value, &count, &d);
    mxFree(joined);
    plhs[1] = mxCreateDoubleScalar(0.0);
    plhs[2] = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (code != 0) {
        mxDestroyArray(plhs[2]);
        plhs[2] = rmx_detail(&d);
    } else if (e->kind == RMX_REAL) {
        *mxGetPr(plhs[1]) = value;
    } else if (e->kind == RMX_COUNT) {
        *mxGetPr(plhs[1]) = (double)count;
    }
}
