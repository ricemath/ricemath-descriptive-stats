/* .Call wrappers over the ricemath C library. */
#include <string.h>
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_descriptive_stats.h"

typedef struct {
    const double *x, *y;
    size_t nx, ny, ns;
    double scalar;
    const int32_t *opt;
    const uint64_t *table;
} Args;

#define T double
#define N(name) rm_stats_##name
#define RES RmStatsTestResult
#define IVL RmStatsInterval
#define DISPATCH dispatch_f64
#include "body.h"
#undef T
#undef N
#undef RES
#undef IVL
#undef DISPATCH

#define T float
#define N(name) rm_stats_##name##_f32
#define RES RmStatsTestResultF32
#define IVL RmStatsIntervalF32
#define DISPATCH dispatch_f32
#include "body.h"

/* Returns list(values, kind, field, reason). The R code checks the argument types. */
static SEXP rm_call(SEXP name, SEXP x, SEXP y, SEXP scratch, SEXP scalar, SEXP opt,
                    SEXP table, SEXP single) {
    uint64_t cells[4] = {0, 0, 0, 0};
    for (R_xlen_t i = 0; i < Rf_xlength(table) && i < 4; i++) cells[i] = (uint64_t)REAL(table)[i];
    int32_t codes[4] = {0, 0, 0, 0};
    for (R_xlen_t i = 0; i < Rf_xlength(opt) && i < 4; i++) codes[i] = INTEGER(opt)[i];
    Args a = {REAL(x), REAL(y), (size_t)Rf_xlength(x), (size_t)Rf_xlength(y),
              (size_t)Rf_asReal(scratch), Rf_asReal(scalar), codes, cells};
    const char *f = CHAR(STRING_ELT(name, 0));
    double *res = (double *)R_alloc(a.nx + 2, sizeof(double));
    size_t len = 0;
    RmStatsErrorDetail d;
    memset(&d, 0, sizeof d);
    int32_t code = Rf_asLogical(single) ? dispatch_f32(f, &a, res, &len, &d)
                                        : dispatch_f64(f, &a, res, &len, &d);
    int32_t kind = rm_stats_error_kind(code);
    if (kind != RM_STATS_OK) len = 0;

    SEXP out = PROTECT(Rf_allocVector(VECSXP, 4));
    SEXP values = Rf_allocVector(REALSXP, (R_xlen_t)len);
    SET_VECTOR_ELT(out, 0, values);
    for (size_t i = 0; i < len; i++) REAL(values)[i] = res[i];
    SET_VECTOR_ELT(out, 1, Rf_ScalarInteger(kind));
    SET_VECTOR_ELT(out, 2, Rf_mkString(d.field));
    SET_VECTOR_ELT(out, 3, Rf_mkString(d.reason));
    UNPROTECT(1);
    return out;
}

static SEXP rm_version_call(void) { return Rf_mkString(rm_stats_version()); }

static SEXP rm_kind_call(SEXP code) {
    return Rf_ScalarInteger(rm_stats_error_kind(Rf_asInteger(code)));
}

static SEXP rm_kind_name_call(SEXP code) {
    return Rf_mkString(rm_stats_error_kind_name(Rf_asInteger(code)));
}

static const R_CallMethodDef methods[] = {
    {"rm_call", (DL_FUNC)&rm_call, 8},
    {"rm_version_call", (DL_FUNC)&rm_version_call, 0},
    {"rm_kind_call", (DL_FUNC)&rm_kind_call, 1},
    {"rm_kind_name_call", (DL_FUNC)&rm_kind_name_call, 1},
    {NULL, NULL, 0}};

void R_init_ricemath(DllInfo *info) {
    R_registerRoutines(info, NULL, methods, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
