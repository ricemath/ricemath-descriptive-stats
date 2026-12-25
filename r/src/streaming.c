/* .Call wrapper over the running statistics of the ricemath C library. The state is a raw vector of 64 bytes. */
#include <stdint.h>
#include <string.h>
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include "ricemath_descriptive_stats.h"

#define mxCalloc(n, size) ((void *)R_alloc((n), (size)))
#define mxFree(p) ((void)(p))
enum { RMX_NONE, RMX_COUNT_RESULT, RMX_REAL };
#define RMX_COUNT RMX_COUNT_RESULT

typedef struct rmx_stream_entry {
    const char *name;
    int32_t (*fn)(void *, const void *, const double *, size_t, size_t, double *, uint64_t *, RmStatsErrorDetail *);
    int kind;
} rmx_stream_entry;

#include "streaming_table.h"

/* rm_stream(name, state, other, a, b): returns list(state, value, kind, field, reason). */
SEXP rm_stream(SEXP name, SEXP state, SEXP other, SEXP a, SEXP b)
{
    const char *f = CHAR(STRING_ELT(name, 0));
    const rmx_stream_entry *e = NULL;
    for (size_t i = 0; i < RMX_STREAM_COUNT; i++) {
        if (strcmp(rmx_stream_table[i].name, f) == 0) {
            e = &rmx_stream_table[i];
        }
    }
    if (e == NULL || Rf_xlength(state) != 64 || (Rf_xlength(other) != 0 && Rf_xlength(other) != 64)) {
        Rf_error("unknown streaming function or bad state");
    }
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 5));
    SEXP st = PROTECT(Rf_allocVector(RAWSXP, 64));
    (void)memcpy(RAW(st), RAW(state), 64);
    double value = 0.0;
    uint64_t count = 0U;
    RmStatsErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    const size_t na = (size_t)Rf_xlength(a);
    const size_t nb = (size_t)Rf_xlength(b);
    double *joined = (double *)R_alloc(na + nb + 1U, sizeof(double));
    (void)memcpy(joined, REAL(a), na * sizeof(double));
    (void)memcpy(joined + na, REAL(b), nb * sizeof(double));
    /* The R state is raw bytes: copy through aligned words. */
    uint64_t words[8];
    uint64_t other_words[8];
    (void)memcpy(words, RAW(st), 64);
    const int has_other = Rf_xlength(other) == 64;
    if (has_other) {
        (void)memcpy(other_words, RAW(other), 64);
    }
    const int32_t code = e->fn(words, has_other ? other_words : NULL, joined, na, nb, &value, &count, &d);
    (void)memcpy(RAW(st), words, 64);
    SET_VECTOR_ELT(out, 0, st);
    SET_VECTOR_ELT(out, 1, Rf_ScalarReal(e->kind == RMX_COUNT_RESULT ? (double)count : value));
    SET_VECTOR_ELT(out, 2, Rf_ScalarInteger(code == 0 ? 0 : rm_stats_error_kind(code)));
    SET_VECTOR_ELT(out, 3, Rf_mkString(code == 0 ? "" : d.field));
    SET_VECTOR_ELT(out, 4, Rf_mkString(code == 0 ? "" : d.reason));
    UNPROTECT(2);
    return out;
}
