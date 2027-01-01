/* .Call wrapper over the counts tests and the one-record functions of the ricemath C library. */
#include <stdint.h>
#include <string.h>
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include "ricemath_descriptive_stats.h"

#define T double
#define N(name) rm_stats_##name
#define CATR RmStatsCategorical
#define TRES RmStatsTestResult
#define SSUM RmStatsSampleSummary
#define GCMP RmStatsGroupComparison
#define PCMP RmStatsPairedComparison
#define CAT_CALL cat_f64
#include "cat_body.h"
#undef T
#undef N
#undef CATR
#undef TRES
#undef SSUM
#undef GCMP
#undef PCMP
#undef CAT_CALL
#undef CAT_IS
#undef CAT_OUT

#define T float
#define N(name) rm_stats_##name##_f32
#define CATR RmStatsCategoricalF32
#define TRES RmStatsTestResultF32
#define SSUM RmStatsSampleSummaryF32
#define GCMP RmStatsGroupComparisonF32
#define PCMP RmStatsPairedComparisonF32
#define CAT_CALL cat_f32
#include "cat_body.h"

/* rm_cat(name, a, b, s, single): returns list(values, kind, field, reason). */
SEXP rm_cat(SEXP name, SEXP a, SEXP b, SEXP s, SEXP single)
{
    double sv[4] = {0.0, 0.0, 0.0, 0.0};
    for (R_xlen_t i = 0; i < Rf_xlength(s) && i < 4; i++) {
        sv[i] = REAL(s)[i];
    }
    const size_t na = (size_t)Rf_xlength(a);
    const size_t nb = (size_t)Rf_xlength(b);
    double *res = (double *)R_alloc(na + 32U, sizeof(double));
    size_t len = 0U;
    RmStatsErrorDetail d;
    (void)memset(&d, 0, sizeof d);
    const char *f = CHAR(STRING_ELT(name, 0));
    const int32_t code = Rf_asLogical(single) ? cat_f32(f, REAL(a), na, REAL(b), nb, sv, res, &len, &d)
                                              : cat_f64(f, REAL(a), na, REAL(b), nb, sv, res, &len, &d);
    if (code == -1) {
        Rf_error("unknown function");
    }
    const int32_t kind = rm_stats_error_kind(code);
    if (kind != RM_STATS_OK) {
        len = 0U;
    }
    SEXP out = PROTECT(Rf_allocVector(VECSXP, 4));
    SEXP values = Rf_allocVector(REALSXP, (R_xlen_t)len);
    SET_VECTOR_ELT(out, 0, values);
    for (size_t i = 0; i < len; i++) {
        REAL(values)[i] = res[i];
    }
    SET_VECTOR_ELT(out, 1, Rf_ScalarInteger(kind));
    SET_VECTOR_ELT(out, 2, Rf_mkString(d.field));
    SET_VECTOR_ELT(out, 3, Rf_mkString(d.reason));
    UNPROTECT(1);
    return out;
}
