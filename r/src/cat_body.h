/* One precision of the categorical and whole-task calls. categorical.c includes this file twice,
 * with T (the float type), N(name) (the C function) and CAT_CALL (the name of the function). */
static int32_t CAT_CALL(const char *f, const double *a, size_t na, const double *b, size_t nb,
                        const double *s, double *res, size_t *len, RmStatsErrorDetail *d) {
    uint64_t *u = (uint64_t *)R_alloc(na + 1U, sizeof(uint64_t));
    for (size_t i = 0; i < na; i++) u[i] = (uint64_t)a[i];
    T *x = (T *)R_alloc(na + 1U, sizeof(T));
    T *y = (T *)R_alloc(nb + 1U, sizeof(T));
    for (size_t i = 0; i < na; i++) x[i] = (T)a[i];
    for (size_t i = 0; i < nb; i++) y[i] = (T)b[i];
    const size_t rows = (size_t)s[0], cols = (size_t)s[1];
    int32_t code = 0;
#define CAT_IS(name) (strcmp(f, #name) == 0)
#define CAT_OUT(r) do { res[0] = (double)(r).statistic; res[1] = (double)(r).df; \
        res[2] = (double)(r).p_value; res[3] = (double)(r).min_expected; *len = 4U; return code; } while (0)
    if (CAT_IS(chi_square_gof)) { CATR r; code = N(chi_square_gof)(u, na, y, nb, (size_t)s[2], &r, d); CAT_OUT(r); }
    if (CAT_IS(g_test_gof)) { CATR r; code = N(g_test_gof)(u, na, y, nb, (size_t)s[2], &r, d); CAT_OUT(r); }
    if (CAT_IS(chi_square_gof_uniform)) { CATR r; code = N(chi_square_gof_uniform)(u, na, &r, d); CAT_OUT(r); }
    if (CAT_IS(chi_square_independence)) {
        CATR r; code = N(chi_square_independence)(u, rows, cols, (int32_t)s[2], &r, d); CAT_OUT(r);
    }
    if (CAT_IS(g_test_independence)) { CATR r; code = N(g_test_independence)(u, rows, cols, &r, d); CAT_OUT(r); }
    if (CAT_IS(expected_counts)) {
        T *o = (T *)R_alloc(na + 1U, sizeof(T));
        code = N(expected_counts)(u, rows, cols, o, na, d);
        for (size_t i = 0; i < na; i++) res[i] = (double)o[i];
        *len = na;
        return code;
    }
    if (CAT_IS(cramers_v)) { T v = 0; code = N(cramers_v)(u, rows, cols, &v, d); res[0] = (double)v; *len = 1U; return code; }
    if (CAT_IS(phi_coefficient)) {
        T v = 0;
        code = N(phi_coefficient)((uint64_t)s[0], (uint64_t)s[1], (uint64_t)s[2], (uint64_t)s[3], &v, d);
        res[0] = (double)v; *len = 1U; return code;
    }
    if (CAT_IS(mcnemar)) {
        TRES r; code = N(mcnemar)((uint64_t)s[0], (uint64_t)s[1], (int32_t)s[2], &r, d);
        res[0] = (double)r.statistic; res[1] = (double)r.p_value; *len = 2U; return code;
    }
    if (CAT_IS(p_adjust)) {
        T *o = (T *)R_alloc(na + 1U, sizeof(T));
        size_t *w = (size_t *)R_alloc(na + 1U, sizeof(size_t));
        code = N(p_adjust)(x, na, (int32_t)s[0], o, na, w, na, d);
        for (size_t i = 0; i < na; i++) res[i] = (double)o[i];
        *len = na;
        return code;
    }
    if (CAT_IS(reject)) {
        uint8_t *o = (uint8_t *)R_alloc(na + 1U, 1U);
        size_t *w = (size_t *)R_alloc(na + 1U, sizeof(size_t));
        size_t count = 0;
        code = N(reject)(x, na, (T)s[1], (int32_t)s[0], o, na, w, na, &count, d);
        for (size_t i = 0; i < na; i++) res[i] = (double)o[i];
        *len = na;
        return code;
    }
    if (CAT_IS(describe_sample)) {
        T *w = (T *)R_alloc(na + 1U, sizeof(T));
        SSUM r;
        code = N(describe_sample)(x, na, (T)s[0], w, na, &r, d);
        const double v[] = {(double)r.count, (double)r.mean, (double)r.variance, (double)r.std_dev,
            (double)r.std_error, (double)r.mean_low, (double)r.mean_high, (double)r.smallest,
            (double)r.q1, (double)r.median, (double)r.q3, (double)r.largest, (double)r.iqr,
            (double)r.skewness, (double)r.has_skewness, (double)r.kurtosis, (double)r.has_kurtosis};
        for (size_t i = 0; i < 17U; i++) res[i] = v[i];
        *len = 17U;
        return code;
    }
    if (CAT_IS(compare_two_groups)) {
        GCMP r;
        code = N(compare_two_groups)(x, na, y, nb, (T)s[0], &r, d);
        const double v[] = {(double)r.count_x, (double)r.count_y, (double)r.mean_x, (double)r.mean_y,
            (double)r.difference, (double)r.t, (double)r.df, (double)r.p_two_sided,
            (double)r.difference_low, (double)r.difference_high, (double)r.cohen_d,
            (double)r.hedges_g, (double)r.g_low, (double)r.g_high};
        for (size_t i = 0; i < 14U; i++) res[i] = v[i];
        *len = 14U;
        return code;
    }
    if (CAT_IS(compare_paired)) {
        PCMP r;
        code = N(compare_paired)(x, na, y, nb, (T)s[0], &r, d);
        const double v[] = {(double)r.count, (double)r.mean_difference, (double)r.sd_difference,
            (double)r.t, (double)r.df, (double)r.p_two_sided, (double)r.difference_low,
            (double)r.difference_high, (double)r.effect_dz, (double)r.dz_low, (double)r.dz_high};
        for (size_t i = 0; i < 11U; i++) res[i] = v[i];
        *len = 11U;
        return code;
    }
    *len = 0U;
    return -1;
}
