/* MEX gateway for the running histogram and the quantile sketch (double precision).
 * The C state keeps the address of its buffers, so the buffers are memory from calloc that the MATLAB
 * object frees with the command "release". The state is a row of 16 uint64 words that the object owns.
 * bufs is a row of 4 uint64 words: the address of the edges, of the counts (or pos), of neg, and the count length. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "mex.h"
#include "ricemath_descriptive_stats.h"

enum { STATE_WORDS = 16, BUF_WORDS = 4 };

static void rmq_fail(const char *text)
{
    mexErrMsgIdAndTxt("ricemath:stats:invalid_input", "%s", text);
}

static mxArray *rmq_detail(const RmStatsErrorDetail *d)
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

static void *rmq_keep(size_t count, size_t size)
{
    return calloc(count == 0U ? 1U : count, size);
}

static uint64_t rmq_word(const void *p)
{
    return (uint64_t)(uintptr_t)p;
}

static void *rmq_ptr(uint64_t w)
{
    return (void *)(uintptr_t)w;
}

typedef struct rmq_call {
    const char *cmd;
    uint64_t *state;
    const uint64_t *other;
    uint64_t *bufs;
    const double *a;
    size_t na;
    double value[2];
    size_t nvalue;
    double *counts;
} rmq_call;

static int32_t rmq_init(rmq_call *c, int sketch, RmStatsErrorDetail *d)
{
    const size_t len = sketch ? (size_t)c->a[2] : c->na - 1U;
    double *edges = NULL;
    uint64_t *first = rmq_keep(len, sizeof *first);
    uint64_t *second = NULL;
    int32_t code;
    if (first == NULL) {
        rmq_fail("out of memory");
    }
    if (sketch) {
        second = rmq_keep(len, sizeof *second);
        if (second == NULL) {
            rmq_fail("out of memory");
        }
        code = rm_stats_running_sketch_init((RmStatsSketch *)c->state, c->a[0], c->a[1], first, len, second, len, d);
    } else {
        edges = rmq_keep(c->na, sizeof *edges);
        if (edges == NULL) {
            rmq_fail("out of memory");
        }
        (void)memcpy(edges, c->a, c->na * sizeof *edges);
        code = rm_stats_running_histogram_init((RmStatsHistogram *)c->state, edges, c->na, first, len, d);
    }
    c->bufs[0] = rmq_word(edges);
    c->bufs[1] = rmq_word(first);
    c->bufs[2] = rmq_word(second);
    c->bufs[3] = (uint64_t)len;
    return code;
}

static void rmq_release(const uint64_t *bufs)
{
    for (size_t i = 0; i < 3U; i++) {
        if (bufs[i] != 0U) {
            free(rmq_ptr(bufs[i]));
        }
    }
}

static int32_t rmq_run(rmq_call *c, int sketch, RmStatsErrorDetail *d)
{
    RmStatsHistogram *h = (RmStatsHistogram *)c->state;
    RmStatsSketch *s = (RmStatsSketch *)c->state;
    size_t skipped = 0U;
    int32_t code = 0;
    const int skip = strcmp(c->cmd, "push_skipping") == 0;
    c->nvalue = 0U;
    if (strcmp(c->cmd, "push") == 0 || skip) {
        if (sketch) {
            code = skip ? rm_stats_running_sketch_push_array_skipping(s, c->a, c->na, &skipped, d)
                        : rm_stats_running_sketch_push_array(s, c->a, c->na, d);
        } else {
            code = skip ? rm_stats_running_histogram_push_array_skipping(h, c->a, c->na, &skipped, d)
                        : rm_stats_running_histogram_push_array(h, c->a, c->na, d);
        }
        c->value[0] = (double)skipped;
        c->nvalue = 1U;
    } else if (strcmp(c->cmd, "merge") == 0) {
        code = sketch ? rm_stats_running_sketch_merge(s, (const RmStatsSketch *)c->other, d)
                      : rm_stats_running_histogram_merge(h, (const RmStatsHistogram *)c->other, d);
    } else if (strcmp(c->cmd, "quantile") == 0 && c->na == 1U) {
        RmStatsInterval bin = {0.0, 0.0};
        RmStatsSketchQuantile got = {0.0, 0};
        code = sketch ? rm_stats_running_sketch_quantile(s, c->a[0], &got, d)
                      : rm_stats_running_histogram_quantile_bins(h, c->a[0], &bin, d);
        c->value[0] = sketch ? got.value : bin.lower;
        c->value[1] = sketch ? (double)got.bound_holds : bin.upper;
        c->nvalue = 2U;
    } else {
        rmq_fail("unknown command");
    }
    return code;
}

/* [state, value, err, bufs] = ricemath_quantiles_mex(command, state, other, bufs, a)
 * command: histogram_init, sketch_init, push, push_skipping, merge, quantile, counts, release. */
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char cmd[32];
    if (nrhs != 5 || nlhs != 4 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], cmd, sizeof cmd) != 0
        || !mxIsUint64(prhs[1]) || mxGetNumberOfElements(prhs[1]) != (size_t)STATE_WORDS || !mxIsUint64(prhs[2])
        || !mxIsUint64(prhs[3]) || mxGetNumberOfElements(prhs[3]) != (size_t)BUF_WORDS || !mxIsDouble(prhs[4])) {
        rmq_fail("usage: [state, value, err, bufs] = ricemath_quantiles_mex(command, state, other, bufs, a)");
        return;
    }
    plhs[0] = mxDuplicateArray(prhs[1]);
    plhs[3] = mxDuplicateArray(prhs[3]);
    plhs[1] = mxCreateDoubleMatrix(1, 0, mxREAL);
    plhs[2] = mxCreateDoubleMatrix(0, 0, mxREAL);
    uint64_t *bufs = (uint64_t *)mxGetData(plhs[3]);
    const int sketch = strncmp(cmd, "sketch", 6) == 0 || (bufs[2] != 0U);
    if (strcmp(cmd, "release") == 0) {
        rmq_release(bufs);
        (void)memset(bufs, 0, (size_t)BUF_WORDS * sizeof *bufs);
        return;
    }
    if (strcmp(cmd, "counts") == 0) {
        const size_t len = (size_t)bufs[3];
        const uint64_t *src = (const uint64_t *)rmq_ptr(bufs[1]);
        mxDestroyArray(plhs[1]);
        plhs[1] = mxCreateDoubleMatrix(1, (mwSize)len, mxREAL);
        for (size_t i = 0; src != NULL && i < len; i++) {
            mxGetPr(plhs[1])[i] = (double)src[i];
        }
        return;
    }
    const double empty = 0.0;
    rmq_call c = {cmd, (uint64_t *)mxGetData(plhs[0]), (const uint64_t *)mxGetData(prhs[2]), bufs,
                  mxGetNumberOfElements(prhs[4]) == 0U ? &empty : mxGetPr(prhs[4]), mxGetNumberOfElements(prhs[4]),
                  {0.0, 0.0}, 0U, NULL};
    RmStatsErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    int32_t code;
    if (strcmp(cmd, "histogram_init") == 0 || strcmp(cmd, "sketch_init") == 0) {
        if ((strcmp(cmd, "histogram_init") == 0 && c.na < 2U) || (cmd[0] == 's' && c.na != 3U)) {
            rmq_fail("a histogram needs at least 2 edges; a sketch needs relative error, minimum value and length");
            return;
        }
        code = rmq_init(&c, cmd[0] == 's', &d);
        if (code != 0) {
            rmq_release(bufs);
            (void)memset(bufs, 0, (size_t)BUF_WORDS * sizeof *bufs);
        }
    } else {
        if (strcmp(cmd, "merge") == 0 && mxGetNumberOfElements(prhs[2]) != (size_t)STATE_WORDS) {
            rmq_fail("merge needs the state of the other object");
            return;
        }
        code = rmq_run(&c, sketch, &d);
    }
    if (code != 0) {
        mxDestroyArray(plhs[2]);
        plhs[2] = rmq_detail(&d);
    } else if (c.nvalue > 0U) {
        mxDestroyArray(plhs[1]);
        plhs[1] = mxCreateDoubleMatrix(1, (mwSize)c.nvalue, mxREAL);
        (void)memcpy(mxGetPr(plhs[1]), c.value, c.nvalue * sizeof(double));
    }
}
