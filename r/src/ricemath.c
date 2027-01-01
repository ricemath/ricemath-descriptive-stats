/* .Call wrappers over the ricemath C library. */
#include <string.h>
#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include "ricemath_descriptive_stats.h"

typedef struct {
    const double *x, *y, *z;
    size_t nx, ny, nz, ns;
    double scalar, scalar2;
    const int32_t *opt;
    const uint64_t *table;
} Args;

#define T double
#define N(name) rm_stats_##name
#define RES RmStatsTestResult
#define IVL RmStatsInterval
#define LFIT RmStatsLineFit
#define OFIT RmStatsOriginFit
#define BAND RmStatsBand
#define FSUM RmStatsFitSummary
#define TSEN RmStatsTheilSen
#define KMS RmStatsKaplanMeier
#define KMM RmStatsKaplanMeierMean
#define LRK RmStatsLogrank
#define GKT RmStatsCensoredKendall
#define ADK RmStatsAdK
#define RAT RmStatsRatio
#define DISPATCH dispatch_f64
#define TTR RmStatsTTestResult
#define ANV RmStatsAnovaResult
#define KWR RmStatsKruskalWallisResult
#define FTR RmStatsFTestResult
#define LVR RmStatsLeveneResult
#define BTR RmStatsBartlettResult
#include "body.h"
#undef T
#undef N
#undef RES
#undef IVL
#undef LFIT
#undef OFIT
#undef BAND
#undef FSUM
#undef TSEN
#undef TTR
#undef ANV
#undef KWR
#undef FTR
#undef LVR
#undef BTR
#undef KMS
#undef KMM
#undef LRK
#undef GKT
#undef ADK
#undef RAT
#undef DISPATCH

#define T float
#define N(name) rm_stats_##name##_f32
#define RES RmStatsTestResultF32
#define IVL RmStatsIntervalF32
#define LFIT RmStatsLineFitF32
#define OFIT RmStatsOriginFitF32
#define BAND RmStatsBandF32
#define FSUM RmStatsFitSummaryF32
#define TSEN RmStatsTheilSenF32
#define KMS RmStatsKaplanMeierF32
#define KMM RmStatsKaplanMeierMeanF32
#define LRK RmStatsLogrankF32
#define GKT RmStatsCensoredKendallF32
#define ADK RmStatsAdKF32
#define RAT RmStatsRatioF32
#define DISPATCH dispatch_f32
#define TTR RmStatsTTestResultF32
#define ANV RmStatsAnovaResultF32
#define KWR RmStatsKruskalWallisResultF32
#define FTR RmStatsFTestResultF32
#define LVR RmStatsLeveneResultF32
#define BTR RmStatsBartlettResultF32
#include "body.h"

/* Returns list(values, kind, field, reason). The R code checks the argument types. */
static SEXP rm_call(SEXP name, SEXP x, SEXP y, SEXP z, SEXP scratch, SEXP scalar,
                    SEXP scalar2, SEXP opt, SEXP table, SEXP single, SEXP cap) {
    uint64_t cells[4] = {0, 0, 0, 0};
    for (R_xlen_t i = 0; i < Rf_xlength(table) && i < 4; i++) cells[i] = (uint64_t)REAL(table)[i];
    int32_t codes[4] = {0, 0, 0, 0};
    for (R_xlen_t i = 0; i < Rf_xlength(opt) && i < 4; i++) codes[i] = INTEGER(opt)[i];
    Args a = {REAL(x), REAL(y), REAL(z), (size_t)Rf_xlength(x), (size_t)Rf_xlength(y),
              (size_t)Rf_xlength(z), (size_t)Rf_asReal(scratch), Rf_asReal(scalar),
              Rf_asReal(scalar2), codes, cells};
    const char *f = CHAR(STRING_ELT(name, 0));
    size_t room = (size_t)Rf_asReal(cap) + a.nx + 16;
    double *res = (double *)R_alloc(room, sizeof(double));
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

SEXP rm_stream(SEXP name, SEXP state, SEXP other, SEXP a, SEXP b);
SEXP rm_quant(SEXP op, SEXP handle, SEXP other, SEXP a, SEXP b, SEXP single);
SEXP rm_cat(SEXP name, SEXP a, SEXP b, SEXP s, SEXP single);

static const R_CallMethodDef methods[] = {
    {"rm_stream", (DL_FUNC)&rm_stream, 5},
    {"rm_quant", (DL_FUNC)&rm_quant, 6},
    {"rm_cat", (DL_FUNC)&rm_cat, 5},
    {"rm_call", (DL_FUNC)&rm_call, 11},
    {"rm_version_call", (DL_FUNC)&rm_version_call, 0},
    {"rm_kind_call", (DL_FUNC)&rm_kind_call, 1},
    {"rm_kind_name_call", (DL_FUNC)&rm_kind_name_call, 1},
    {NULL, NULL, 0}};

void R_init_ricemath(DllInfo *info) {
    R_registerRoutines(info, NULL, methods, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
