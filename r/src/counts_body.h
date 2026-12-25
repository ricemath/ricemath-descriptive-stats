/* One precision of the count tests. counts.c includes this file twice, with T (the float type),
 * N(name) (the C function), CAT, RES and COUNTS_FN. */
static int32_t COUNTS_FN(const char *f, const uint64_t *u, size_t nu, const double *v, size_t nv,
                         const int32_t *o, double alpha, double *res, size_t *res_len,
                         RmStatsErrorDetail *d) {
    T *e = (T *)R_alloc(nv + 1, sizeof(T));
    T *out = (T *)R_alloc(nv + nu + 1, sizeof(T));
    size_t *work = (size_t *)R_alloc(nv + 1, sizeof(size_t));
    uint8_t *flags = (uint8_t *)R_alloc(nv + 1, sizeof(uint8_t));
    for (size_t i = 0; i < nv; i++) e[i] = (T)v[i];
    for (size_t i = 0; i < nv + nu + 1; i++) out[i] = 0;
    for (size_t i = 0; i < nv + 1; i++) { work[i] = 0; flags[i] = 0; }
    CAT c = {0, 0, 0, 0};
    RES t = {0, 0};
    T one = 0;
    size_t rows = (size_t)o[0], cols = (size_t)o[1], count = 0;
    int32_t code;
    *res_len = 4;
#define IS(name) (strcmp(f, #name) == 0)
#define CAT_DONE(call) do { code = (call); res[0] = (double)c.statistic; res[1] = (double)c.df; \
                            res[2] = (double)c.p_value; res[3] = (double)c.min_expected; \
                            return code; } while (0)
    if (IS(chi_square_gof)) CAT_DONE(N(chi_square_gof)(u, nu, e, nv, (size_t)o[0], &c, d));
    if (IS(g_test_gof)) CAT_DONE(N(g_test_gof)(u, nu, e, nv, (size_t)o[0], &c, d));
    if (IS(chi_square_gof_uniform)) CAT_DONE(N(chi_square_gof_uniform)(u, nu, &c, d));
    if (IS(chi_square_independence)) CAT_DONE(N(chi_square_independence)(u, rows, cols, o[2], &c, d));
    if (IS(g_test_independence)) CAT_DONE(N(g_test_independence)(u, rows, cols, &c, d));
    if (IS(cramers_v)) {
        code = N(cramers_v)(u, rows, cols, &one, d);
        res[0] = (double)one;
        *res_len = 1;
        return code;
    }
    if (IS(phi_coefficient)) {
        code = N(phi_coefficient)(u[0], u[1], u[2], u[3], &one, d);
        res[0] = (double)one;
        *res_len = 1;
        return code;
    }
    if (IS(mcnemar)) {
        code = N(mcnemar)(u[0], u[1], o[0], &t, d);
        res[0] = (double)t.statistic;
        res[1] = (double)t.p_value;
        *res_len = 2;
        return code;
    }
    if (IS(expected_counts)) {
        code = N(expected_counts)(u, rows, cols, out, rows * cols, d);
        for (size_t i = 0; i < rows * cols; i++) res[i] = (double)out[i];
        *res_len = rows * cols;
        return code;
    }
    if (IS(p_adjust)) {
        code = N(p_adjust)(e, nv, o[0], out, nv, work, nv, d);
        for (size_t i = 0; i < nv; i++) res[i] = (double)out[i];
        *res_len = nv;
        return code;
    }
    if (IS(reject)) {
        code = N(reject)(e, nv, (T)alpha, o[0], flags, nv, work, nv, &count, d);
        res[0] = (double)count;
        for (size_t i = 0; i < nv; i++) res[i + 1] = (double)flags[i];
        *res_len = nv + 1;
        return code;
    }
#undef IS
#undef CAT_DONE
    *res_len = 0;
    return -1;
}
