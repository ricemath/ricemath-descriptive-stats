/* .Call wrapper over the count tests and p-value adjustments of the ricemath C library. */
#include <string.h>
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include "ricemath_descriptive_stats.h"

#define T double
#define N(name) rm_stats_##name
#define CAT RmStatsCategorical
#define RES RmStatsTestResult
#define COUNTS_FN counts_f64
#include "counts_body.h"
#undef T
#undef N
#undef CAT
#undef RES
#undef COUNTS_FN

#define T float
#define N(name) rm_stats_##name##_f32
#define CAT RmStatsCategoricalF32
#define RES RmStatsTestResultF32
#define COUNTS_FN counts_f32
#include "counts_body.h"

/* Returns list(values, kind, field, reason). The R code checks the argument types. */
SEXP rm_counts_call(SEXP name, SEXP counts, SEXP reals, SEXP codes, SEXP alpha, SEXP single) {
    size_t nu = (size_t)Rf_xlength(counts);
    uint64_t *u = (uint64_t *)R_alloc(nu + 4, sizeof(uint64_t));
    for (size_t i = 0; i < nu; i++) u[i] = (uint64_t)REAL(counts)[i];
    int32_t o[4] = {0, 0, 0, 0};
    for (R_xlen_t i = 0; i < Rf_xlength(codes) && i < 4; i++) o[i] = INTEGER(codes)[i];
    size_t nv = (size_t)Rf_xlength(reals);
    double *res = (double *)R_alloc(nv + nu + 16, sizeof(double));
    size_t len = 0;
    RmStatsErrorDetail d;
    memset(&d, 0, sizeof d);
    const char *f = CHAR(STRING_ELT(name, 0));
    double a = Rf_asReal(alpha);
    int32_t code = Rf_asLogical(single)
                       ? counts_f32(f, u, nu, REAL(reals), nv, o, a, res, &len, &d)
                       : counts_f64(f, u, nu, REAL(reals), nv, o, a, res, &len, &d);
    int32_t kind = code == -1 ? RM_STATS_OK : rm_stats_error_kind(code);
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
