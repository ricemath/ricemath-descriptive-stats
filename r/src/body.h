/* One precision of the dispatcher. ricemath.c includes this file twice, with
 * T (the float type), N(name) (the C function), RES, IVL and DISPATCH. */
static int32_t DISPATCH(const char *f, const Args *a, double *res, size_t *res_len,
                        RmStatsErrorDetail *d) {
    T *x = (T *)R_alloc(a->nx + 1, sizeof(T));
    T *y = (T *)R_alloc(a->ny + 1, sizeof(T));
    T *s = (T *)R_alloc(a->ns + 1, sizeof(T));
    size_t nx = a->nx, ny = a->ny, ns = a->ns;
    for (size_t i = 0; i < nx; i++) x[i] = (T)a->x[i];
    for (size_t i = 0; i < ny; i++) y[i] = (T)a->y[i];
    const int32_t *o = a->opt;
    T p = (T)a->scalar, v = 0;
    RES t = {0, 0};
    IVL ci = {0, 0};
    int32_t code;
    *res_len = 1;

#define IS(name) (strcmp(f, #name) == 0)
#define VALUE(call) do { code = (call); res[0] = (double)v; return code; } while (0)
#define TEST(call) do { code = (call); res[0] = (double)t.statistic; res[1] = (double)t.p_value; \
                        *res_len = 2; return code; } while (0)
    if (IS(pearson_test)) TEST(N(pearson_test)(x, nx, y, ny, o[0], &t, d));
    if (IS(spearman_test)) TEST(N(spearman_test)(x, nx, y, ny, o[0], s, ns, &t, d));
    if (IS(pearson)) VALUE(N(pearson)(x, nx, y, ny, &v, d));
    if (IS(spearman)) VALUE(N(spearman)(x, nx, y, ny, s, ns, &v, d));
    if (IS(kendall_tau_b)) VALUE(N(kendall_tau_b)(x, nx, y, ny, &v, d));
    if (IS(kendall_tau_b_merge)) VALUE(N(kendall_tau_b_merge)(x, nx, y, ny, s, ns, &v, d));
    if (IS(fisher_exact)) TEST(N(fisher_exact)(a->table, o[0], &t, d));
    if (IS(fisher_conditional_odds_ratio)) VALUE(N(fisher_conditional_odds_ratio)(a->table, &v, d));
    if (IS(fisher_odds_ratio_interval)) {
        code = N(fisher_odds_ratio_interval)(a->table, p, o[0], &ci, d);
        res[0] = (double)ci.lower;
        res[1] = (double)ci.upper;
        *res_len = 2;
        return code;
    }
    if (IS(mann_whitney)) TEST(N(mann_whitney)(x, nx, y, ny, o[0], o[1], o[2], s, ns, &t, d));
    if (IS(wilcoxon)) TEST(N(wilcoxon)(x, nx, o[0], o[1], o[2], o[3], s, ns, &t, d));
    if (IS(mean)) VALUE(N(mean)(x, nx, &v, d));
    if (IS(variance)) VALUE(N(variance)(x, nx, o[0], &v, d));
    if (IS(skewness)) VALUE(N(skewness)(x, nx, o[0], &v, d));
    if (IS(kurtosis)) VALUE(N(kurtosis)(x, nx, o[0], &v, d));
    if (IS(weighted_mean)) VALUE(N(weighted_mean)(x, nx, y, ny, &v, d));
    if (IS(weighted_variance)) VALUE(N(weighted_variance)(x, nx, y, ny, &v, d));
    if (IS(weighted_variance_frequency)) VALUE(N(weighted_variance_frequency)(x, nx, y, ny, &v, d));
    if (IS(weighted_variance_reliability)) VALUE(N(weighted_variance_reliability)(x, nx, y, ny, &v, d));
    if (IS(sort_values)) {
        code = N(sort_values)(x, nx, d);
        for (size_t i = 0; i < nx; i++) res[i] = (double)x[i];
        *res_len = nx;
        return code;
    }
    if (IS(rank)) {
        size_t *order = (size_t *)R_alloc(nx + 1, sizeof(size_t));
        T *out = (T *)R_alloc(nx + 1, sizeof(T));
        for (size_t i = 0; i < nx; i++) out[i] = 0;
        code = N(rank)(x, nx, o[0], order, nx, nx, out, d);
        for (size_t i = 0; i < nx; i++) res[i] = (double)out[i];
        *res_len = nx;
        return code;
    }
    if (IS(median)) VALUE(N(median)(x, nx, &v, d));
    if (IS(trimmed_mean)) VALUE(N(trimmed_mean)(x, nx, p, &v, d));
    if (IS(winsorized_mean)) VALUE(N(winsorized_mean)(x, nx, p, &v, d));
    if (IS(hodges_lehmann)) VALUE(N(hodges_lehmann)(x, nx, s, ns, &v, d));
    if (IS(hodges_lehmann_shift)) VALUE(N(hodges_lehmann_shift)(x, nx, y, ny, s, ns, &v, d));
    if (IS(quantile)) VALUE(N(quantile)(x, nx, p, o[0], &v, d));
    if (IS(quantile_sorted)) VALUE(N(quantile_sorted)(x, nx, p, o[0], &v, d));
    if (IS(iqr)) VALUE(N(iqr)(x, nx, o[0], &v, d));
    if (IS(weighted_quantile)) VALUE(N(weighted_quantile)(x, nx, y, ny, p, &v, d));
    if (IS(weighted_quantile_sorted)) VALUE(N(weighted_quantile_sorted)(x, nx, y, ny, p, &v, d));
    if (IS(weighted_median)) VALUE(N(weighted_median)(x, nx, y, ny, &v, d));
    if (IS(mad)) VALUE(N(mad)(x, nx, s, ns, &v, d));
    if (IS(mad_normal)) VALUE(N(mad_normal)(x, nx, s, ns, &v, d));
    if (IS(sn)) VALUE(N(sn)(x, nx, s, ns, &v, d));
    if (IS(qn)) VALUE(N(qn)(x, nx, s, ns, &v, d));
#undef IS
#undef VALUE
#undef TEST
    Rf_error("unknown function %s", f);
    return 0;
}
