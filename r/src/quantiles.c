/* .Call wrapper over the running histogram and quantile sketch of the ricemath C library.
   The state lives in C memory behind an external pointer, because it keeps pointers to its buffers. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include "ricemath_descriptive_stats.h"

typedef struct rmq_handle {
    uint64_t words[16];
    int sketch;
    int single;
    size_t bins;
    void *edges;
    uint64_t *counts;
    uint64_t *neg;
} rmq_handle;

static void rmq_free(SEXP ptr)
{
    rmq_handle *h = (rmq_handle *)R_ExternalPtrAddr(ptr);
    if (h != NULL) {
        free(h->edges);
        free(h->counts);
        free(h->neg);
        free(h);
        R_ClearExternalPtr(ptr);
    }
}

static rmq_handle *rmq_get(SEXP ptr)
{
    if (TYPEOF(ptr) != EXTPTRSXP || R_ExternalPtrAddr(ptr) == NULL) {
        Rf_error("bad running state");
    }
    return (rmq_handle *)R_ExternalPtrAddr(ptr);
}

/* Result: list(value, kind, field, reason); kind 0 is success. */
static SEXP rmq_result(SEXP value, int32_t code, const RmStatsErrorDetail *d)
{
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 4));
    SET_VECTOR_ELT(out, 0, value);
    SET_VECTOR_ELT(out, 1, Rf_ScalarInteger(code == 0 ? 0 : rm_stats_error_kind(code)));
    SET_VECTOR_ELT(out, 2, Rf_mkString(code == 0 ? "" : d->field));
    SET_VECTOR_ELT(out, 3, Rf_mkString(code == 0 ? "" : d->reason));
    UNPROTECT(1);
    return out;
}

static void *rmq_numbers(SEXP a, int single, size_t *n)
{
    *n = (size_t)Rf_xlength(a);
    const double *src = REAL(a);
    void *p = R_alloc(*n + 1U, single ? sizeof(float) : sizeof(double));
    for (size_t i = 0; i < *n; i++) {
        if (single) {
            ((float *)p)[i] = (float)src[i];
        } else {
            ((double *)p)[i] = src[i];
        }
    }
    return p;
}

/* rm_quant(op, handle, other, a, b, single): op is one of new_hist, new_sketch, push, skip, merge, quantile, counts. */
SEXP rm_quant(SEXP op, SEXP handle, SEXP other, SEXP a, SEXP b, SEXP single_flag)
{
    const char *f = CHAR(STRING_ELT(op, 0));
    const int single = Rf_asInteger(single_flag) == 1;
    RmStatsErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    int32_t code = 0;
    if (strcmp(f, "new_hist") == 0 || strcmp(f, "new_sketch") == 0) {
        const int sketch = f[4] == 's';
        rmq_handle *h = (rmq_handle *)calloc(1U, sizeof *h);
        if (h == NULL) {
            Rf_error("out of memory");
        }
        h->sketch = sketch;
        h->single = single;
        size_t na = 0U;
        void *src = rmq_numbers(a, single, &na);
        size_t len = sketch ? (size_t)Rf_asReal(b) : (na == 0U ? 0U : na - 1U);
        if (sketch && !(Rf_asReal(b) >= 1.0 && Rf_asReal(b) < 1e8)) {
            len = 0U;
        }
        h->bins = len;
        h->counts = (uint64_t *)calloc(len + 1U, sizeof(uint64_t));
        h->neg = (uint64_t *)calloc(len + 1U, sizeof(uint64_t));
        h->edges = malloc((na + 1U) * (single ? sizeof(float) : sizeof(double)));
        if (h->counts == NULL || h->neg == NULL || h->edges == NULL) {
            free(h->edges); free(h->counts); free(h->neg); free(h);
            Rf_error("out of memory");
        }
        (void)memcpy(h->edges, src, na * (single ? sizeof(float) : sizeof(double)));
        if (sketch) {
            const double rel = REAL(a)[0];
            const double mn = REAL(a)[1];
            code = single
                ? rm_stats_running_sketch_init_f32((RmStatsSketchF32 *)h->words, (float)rel, (float)mn, h->counts, len, h->neg, len, &d)
                : rm_stats_running_sketch_init((RmStatsSketch *)h->words, rel, mn, h->counts, len, h->neg, len, &d);
        } else {
            code = single
                ? rm_stats_running_histogram_init_f32((RmStatsHistogramF32 *)h->words, (const float *)h->edges, na, h->counts, len, &d)
                : rm_stats_running_histogram_init((RmStatsHistogram *)h->words, (const double *)h->edges, na, h->counts, len, &d);
        }
        if (code != 0) {
            free(h->edges); free(h->counts); free(h->neg); free(h);
            return rmq_result(R_NilValue, code, &d);
        }
        SEXP ptr = PROTECT(R_MakeExternalPtr(h, R_NilValue, R_NilValue));
        R_RegisterCFinalizerEx(ptr, rmq_free, TRUE);
        SEXP out = rmq_result(ptr, 0, &d);
        UNPROTECT(1);
        return out;
    }
    rmq_handle *h = rmq_get(handle);
    if (h->single != single) {
        Rf_error("precision does not match the state");
    }
    size_t n = 0U;
    if (strcmp(f, "push") == 0 || strcmp(f, "skip") == 0) {
        void *p = rmq_numbers(a, single, &n);
        size_t skipped = 0U;
        const int skip = f[0] == 's';
        if (h->sketch) {
            code = single
                ? (skip ? rm_stats_running_sketch_push_array_skipping_f32((RmStatsSketchF32 *)h->words, (const float *)p, n, &skipped, &d)
                        : rm_stats_running_sketch_push_array_f32((RmStatsSketchF32 *)h->words, (const float *)p, n, &d))
                : (skip ? rm_stats_running_sketch_push_array_skipping((RmStatsSketch *)h->words, (const double *)p, n, &skipped, &d)
                        : rm_stats_running_sketch_push_array((RmStatsSketch *)h->words, (const double *)p, n, &d));
        } else {
            code = single
                ? (skip ? rm_stats_running_histogram_push_array_skipping_f32((RmStatsHistogramF32 *)h->words, (const float *)p, n, &skipped, &d)
                        : rm_stats_running_histogram_push_array_f32((RmStatsHistogramF32 *)h->words, (const float *)p, n, &d))
                : (skip ? rm_stats_running_histogram_push_array_skipping((RmStatsHistogram *)h->words, (const double *)p, n, &skipped, &d)
                        : rm_stats_running_histogram_push_array((RmStatsHistogram *)h->words, (const double *)p, n, &d));
        }
        return rmq_result(Rf_ScalarReal((double)skipped), code, &d);
    }
    if (strcmp(f, "merge") == 0) {
        rmq_handle *o = rmq_get(other);
        if (o->sketch != h->sketch || o->single != h->single) {
            Rf_error("the two states are of different kinds");
        }
        if (h->sketch) {
            code = single ? rm_stats_running_sketch_merge_f32((RmStatsSketchF32 *)h->words, (const RmStatsSketchF32 *)o->words, &d)
                          : rm_stats_running_sketch_merge((RmStatsSketch *)h->words, (const RmStatsSketch *)o->words, &d);
        } else {
            code = single ? rm_stats_running_histogram_merge_f32((RmStatsHistogramF32 *)h->words, (const RmStatsHistogramF32 *)o->words, &d)
                          : rm_stats_running_histogram_merge((RmStatsHistogram *)h->words, (const RmStatsHistogram *)o->words, &d);
        }
        return rmq_result(R_NilValue, code, &d);
    }
    if (strcmp(f, "quantile") == 0) {
        SEXP v = PROTECT(Rf_allocVector(REALSXP, 2));
        const double q = Rf_asReal(a);
        if (h->sketch && single) {
            RmStatsSketchQuantileF32 r = {0.0F, 0};
            code = rm_stats_running_sketch_quantile_f32((const RmStatsSketchF32 *)h->words, (float)q, &r, &d);
            REAL(v)[0] = (double)r.value; REAL(v)[1] = (double)r.bound_holds;
        } else if (h->sketch) {
            RmStatsSketchQuantile r = {0.0, 0};
            code = rm_stats_running_sketch_quantile((const RmStatsSketch *)h->words, q, &r, &d);
            REAL(v)[0] = r.value; REAL(v)[1] = (double)r.bound_holds;
        } else if (single) {
            RmStatsIntervalF32 r = {0.0F, 0.0F};
            code = rm_stats_running_histogram_quantile_bins_f32((const RmStatsHistogramF32 *)h->words, (float)q, &r, &d);
            REAL(v)[0] = (double)r.lower; REAL(v)[1] = (double)r.upper;
        } else {
            RmStatsInterval r = {0.0, 0.0};
            code = rm_stats_running_histogram_quantile_bins((const RmStatsHistogram *)h->words, q, &r, &d);
            REAL(v)[0] = r.lower; REAL(v)[1] = r.upper;
        }
        SEXP out = rmq_result(v, code, &d);
        UNPROTECT(1);
        return out;
    }
    if (strcmp(f, "counts") == 0) {
        SEXP v = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)h->bins));
        for (size_t i = 0; i < h->bins; i++) {
            REAL(v)[i] = (double)h->counts[i];
        }
        SEXP out = rmq_result(v, 0, &d);
        UNPROTECT(1);
        return out;
    }
    Rf_error("unknown running function");
}
