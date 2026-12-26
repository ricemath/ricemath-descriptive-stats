/* One precision of the dispatcher. ricemath.c includes this file twice, with
 * T (the float type), N(name) (the C function), RES, IVL and DISPATCH. */
static int32_t DISPATCH(const char *f, const Args *a, double *res, size_t *res_len,
                        RmStatsErrorDetail *d) {
    T *x = (T *)R_alloc(a->nx + 1, sizeof(T));
    T *y = (T *)R_alloc(a->ny + 1, sizeof(T));
    T *s = (T *)R_alloc(a->ns + 1, sizeof(T));
    T *z = (T *)R_alloc(a->nz + 1, sizeof(T));
    size_t nx = a->nx, ny = a->ny, ns = a->ns, nz = a->nz;
    for (size_t i = 0; i < nz; i++) z[i] = (T)a->z[i];
    for (size_t i = 0; i < nx; i++) x[i] = (T)a->x[i];
    for (size_t i = 0; i < ny; i++) y[i] = (T)a->y[i];
    const int32_t *o = a->opt;
    T p = (T)a->scalar, p2 = (T)a->scalar2, v = 0;
    size_t k0 = (size_t)o[0], k1 = (size_t)o[1];
    RES t = {0, 0};
    IVL ci = {0, 0};
    int32_t code;
    *res_len = 1;

#define IS(name) (strcmp(f, #name) == 0)
#define VALUE(call) do { code = (call); res[0] = (double)v; return code; } while (0)
#define TEST(call) do { code = (call); res[0] = (double)t.statistic; res[1] = (double)t.p_value; \
                        *res_len = 2; return code; } while (0)
    {
        size_t *sz = (size_t *)R_alloc(nz + 1, sizeof(size_t));
        for (size_t i = 0; i < nz; i++) sz[i] = (size_t)a->z[i];
        size_t *ord = (size_t *)R_alloc(nx + 1, sizeof(size_t));
        T *wk = (T *)R_alloc(2 * nx + 1, sizeof(T));
#define TT(call) do { TTR r; code = (call); res[0] = (double)r.statistic; res[1] = (double)r.df; \
        res[2] = (double)r.p_two_sided; res[3] = (double)r.p_less; res[4] = (double)r.p_greater; \
        res[5] = (double)r.estimate; res[6] = (double)r.standard_error; res[7] = (double)r.ci_low; \
        res[8] = (double)r.ci_high; *res_len = 9; return code; } while (0)
        if (IS(t_test_one_sample)) TT(N(t_test_one_sample)(x, nx, p, p2, &r, d));
        if (IS(t_test_two_sample)) TT(N(t_test_two_sample)(x, nx, y, ny, o[0], p2, &r, d));
        if (IS(t_test_paired)) TT(N(t_test_paired)(x, nx, y, ny, p2, &r, d));
        if (IS(t_test_one_sample_from_summary) && nx >= 3)
            TT(N(t_test_one_sample_from_summary)(x[0], x[1], (size_t)a->x[2], p, p2, &r, d));
        if (IS(t_test_two_sample_from_summary) && nx >= 6)
            TT(N(t_test_two_sample_from_summary)(x[0], x[1], (size_t)a->x[2], x[3], x[4], (size_t)a->x[5], o[0], p2, &r, d));
        if (IS(cohen_d)) VALUE(N(cohen_d)(x, nx, y, ny, &v, d));
        if (IS(hedges_g)) VALUE(N(hedges_g)(x, nx, y, ny, &v, d));
#define AN(call) do { ANV r; code = (call); res[0] = (double)r.ss_between; res[1] = (double)r.ss_within; \
        res[2] = (double)r.ss_total; res[3] = (double)r.df_between; res[4] = (double)r.df_within; \
        res[5] = (double)r.ms_between; res[6] = (double)r.ms_within; res[7] = (double)r.f; \
        res[8] = (double)r.p_value; res[9] = (double)r.eta_squared; res[10] = (double)r.omega_squared; \
        *res_len = 11; return code; } while (0)
        if (IS(anova_one_way)) AN(N(anova_one_way)(x, nx, sz, nz, &r, d));
        if (IS(anova_one_way_from_summary)) AN(N(anova_one_way_from_summary)(sz, x, y, nz, &r, d));
        if (IS(kruskal_wallis)) {
            KWR r;
            code = N(kruskal_wallis)(x, nx, sz, nz, wk, 2 * nx, ord, nx, &r, d);
            res[0] = (double)r.h; res[1] = (double)r.df; res[2] = (double)r.p_value;
            res[3] = (double)r.tie_correction; *res_len = 4;
            return code;
        }
        if (IS(f_test_variances)) {
            FTR r;
            code = N(f_test_variances)(x, nx, y, ny, &r, d);
            res[0] = (double)r.statistic; res[1] = (double)r.df1; res[2] = (double)r.df2;
            res[3] = (double)r.p_less; res[4] = (double)r.p_greater; res[5] = (double)r.p_two_sided;
            *res_len = 6;
            return code;
        }
        if (IS(levene) || IS(brown_forsythe)) {
            LVR r;
            code = IS(levene) ? N(levene)(x, nx, sz, nz, o[0], p, wk, nx, &r, d)
                              : N(brown_forsythe)(x, nx, sz, nz, wk, nx, &r, d);
            res[0] = (double)r.statistic; res[1] = (double)r.df1; res[2] = (double)r.df2;
            res[3] = (double)r.p; *res_len = 4;
            return code;
        }
        if (IS(bartlett) || IS(bartlett_from_summary)) {
            BTR r;
            code = IS(bartlett) ? N(bartlett)(x, nx, sz, nz, &r, d)
                                : N(bartlett_from_summary)(sz, x, nz, &r, d);
            res[0] = (double)r.statistic; res[1] = (double)r.df; res[2] = (double)r.p; *res_len = 3;
            return code;
        }
    }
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
    if (IS(histogram_counts) || IS(histogram_density) || IS(histogram_equal_counts) ||
        IS(histogram_equal_density)) {
        int equal = IS(histogram_equal_counts) || IS(histogram_equal_density);
        int dens = IS(histogram_density) || IS(histogram_equal_density);
        size_t nb = equal ? k0 : (ny > 0 ? ny - 1 : 0);
        size_t *c = (size_t *)R_alloc(nb + 1, sizeof(size_t));
        T *dn = (T *)R_alloc(nb + 1, sizeof(T));
        size_t inside = 0;
        if (dens) {
            code = equal ? N(histogram_equal_density)(x, nx, p, p2, nb, c, nb, dn, nb, d)
                         : N(histogram_density)(x, nx, y, ny, c, nb, dn, nb, d);
            for (size_t i = 0; i < nb; i++) res[i] = (double)dn[i];
            *res_len = nb;
        } else {
            code = equal ? N(histogram_equal_counts)(x, nx, p, p2, nb, c, nb, &inside, d)
                         : N(histogram_counts)(x, nx, y, ny, c, nb, &inside, d);
            for (size_t i = 0; i < nb; i++) res[i] = (double)c[i];
            res[nb] = (double)inside;
            *res_len = nb + 1;
        }
        return code;
    }
    if (IS(histogram_weighted) || IS(histogram_weighted_density)) {
        size_t nb = nz > 0 ? nz - 1 : 0;
        T *sm = (T *)R_alloc(nb + 1, sizeof(T));
        if (IS(histogram_weighted)) {
            code = N(histogram_weighted)(x, nx, y, ny, z, nz, sm, nb, &v, d);
            res[nb] = (double)v;
            *res_len = nb + 1;
        } else {
            code = N(histogram_weighted_density)(x, nx, y, ny, z, nz, sm, nb, d);
            *res_len = nb;
        }
        for (size_t i = 0; i < nb; i++) res[i] = (double)sm[i];
        return code;
    }
    if (IS(bin_width_sturges)) VALUE(N(bin_width_sturges)(x, nx, &v, d));
    if (IS(bin_width_scott)) VALUE(N(bin_width_scott)(x, nx, &v, d));
    if (IS(bin_width_freedman_diaconis)) VALUE(N(bin_width_freedman_diaconis)(x, nx, &v, d));
    if (IS(bandwidth_scott)) VALUE(N(bandwidth_scott)(x, nx, &v, d));
    if (IS(bandwidth_silverman)) VALUE(N(bandwidth_silverman)(x, nx, &v, d));
    if (IS(kde_gaussian)) VALUE(N(kde_gaussian)(x, nx, p, p2, &v, d));
    if (IS(kde_gaussian_cdf)) VALUE(N(kde_gaussian_cdf)(x, nx, p, p2, &v, d));
    if (IS(ljung_box)) VALUE(N(ljung_box)(x, nx, k0, &v, d));
#define AUTO(name) \
    if (IS(name)) { \
        T *out = (T *)R_alloc(k0 + 2, sizeof(T)); \
        code = N(name)(x, nx, k0, out, k0 + 1, d); \
        for (size_t i = 0; i <= k0; i++) res[i] = (double)out[i]; \
        *res_len = k0 + 1; \
        return code; \
    }
    AUTO(autocovariance_biased)
    AUTO(autocovariance_unbiased)
    AUTO(autocorrelation_biased)
    AUTO(autocorrelation_unbiased)
#undef AUTO
    if (IS(linear_fit) || IS(linear_fit_weighted)) {
        LFIT r;
        memset(&r, 0, sizeof r);
        code = IS(linear_fit) ? N(linear_fit)(x, nx, y, ny, &r, d)
                              : N(linear_fit_weighted)(x, nx, y, ny, z, nz, &r, d);
        res[0] = (double)r.slope; res[1] = (double)r.intercept; res[2] = (double)r.slope_se;
        res[3] = (double)r.intercept_se; res[4] = (double)r.covariance;
        res[5] = (double)r.r_squared; res[6] = (double)r.residual_sd; res[7] = (double)r.t_slope;
        res[8] = (double)r.p_slope; res[9] = (double)r.df;
        *res_len = 10;
        return code;
    }
    if (IS(linear_fit_origin)) {
        OFIT r;
        memset(&r, 0, sizeof r);
        code = N(linear_fit_origin)(x, nx, y, ny, &r, d);
        res[0] = (double)r.slope; res[1] = (double)r.slope_se; res[2] = (double)r.r_squared;
        res[3] = (double)r.residual_sd; res[4] = (double)r.t_slope; res[5] = (double)r.p_slope;
        res[6] = (double)r.df;
        *res_len = 7;
        return code;
    }
    if (IS(linear_band)) {
        BAND r;
        memset(&r, 0, sizeof r);
        code = N(linear_band)(x, nx, y, ny, p, p2, &r, d);
        res[0] = (double)r.estimate; res[1] = (double)r.conf_lower; res[2] = (double)r.conf_upper;
        res[3] = (double)r.pred_lower; res[4] = (double)r.pred_upper;
        *res_len = 5;
        return code;
    }
    if (IS(poly_fit) || IS(multi_fit)) {
        size_t m = IS(poly_fit) ? k0 + 1 : k0;
        T *coef = (T *)R_alloc(m + 1, sizeof(T));
        T *se = (T *)R_alloc(m + 1, sizeof(T));
        FSUM r;
        memset(&r, 0, sizeof r);
        code = IS(poly_fit) ? N(poly_fit)(x, nx, y, ny, k0, p, s, ns, coef, m, se, m, &r, d)
                            : N(multi_fit)(x, nx, k0, y, ny, s, ns, coef, m, se, m, &r, d);
        for (size_t i = 0; i < m; i++) { res[i] = (double)coef[i]; res[m + i] = (double)se[i]; }
        res[2 * m] = (double)r.r_squared; res[2 * m + 1] = (double)r.residual_sd;
        res[2 * m + 2] = (double)r.df;
        *res_len = 2 * m + 3;
        return code;
    }
    if (IS(theil_sen)) {
        TSEN r;
        memset(&r, 0, sizeof r);
        code = N(theil_sen)(x, nx, y, ny, p, s, ns, &r, d);
        res[0] = (double)r.slope; res[1] = (double)r.intercept;
        res[2] = (double)r.slope_lower; res[3] = (double)r.slope_upper;
        *res_len = 4;
        return code;
    }
    /* Sample tests and data with limits. A flag or size sequence travels in z (as doubles). */
    if (IS(kolmogorov_sf)) VALUE(N(kolmogorov_sf)(p, &v, d));
    if (IS(kuiper_sf)) VALUE(N(kuiper_sf)(p, &v, d));
    if (IS(kolmogorov_exact_sf)) VALUE(N(kolmogorov_exact_sf)(k0, p, s, ns, &v, d));
    if (IS(anderson_darling_sf)) VALUE(N(anderson_darling_sf)(p, k0, &v, d));
    if (IS(anderson_darling_sf_at)) VALUE(N(anderson_darling_sf_at)(p, k0, p2, &v, d));
    if (IS(ks_one_sample_work_len)) { res[0] = (double)rm_stats_ks_one_sample_work_len(k0); return 0; }
    if (IS(kuiper_one_sample)) TEST(N(kuiper_one_sample)(x, nx, &t, d));
    if (IS(anderson_darling_one_sample)) TEST(N(anderson_darling_one_sample)(x, nx, &t, d));
    if (IS(ks_one_sample)) TEST(N(ks_one_sample)(x, nx, o[0], s, ns, &t, d));
    if (IS(ks_two_sample)) TEST(N(ks_two_sample)(x, nx, y, ny, o[0], s, ns, &t, d));
    if (IS(kuiper_two_sample)) TEST(N(kuiper_two_sample)(x, nx, y, ny, s, ns, &t, d));
    if (IS(anderson_darling_k_sample)) {
        size_t *sizes = (size_t *)R_alloc(nz + 1, sizeof(size_t));
        ADK r;
        memset(&r, 0, sizeof r);
        for (size_t i = 0; i < nz; i++) sizes[i] = (size_t)a->z[i];
        code = N(anderson_darling_k_sample)(x, nx, sizes, nz, s, ns, &r, d);
        res[0] = (double)r.statistic; res[1] = (double)r.mean; res[2] = (double)r.variance;
        res[3] = (double)r.p_value;
        *res_len = 4;
        return code;
    }
    if (IS(kaplan_meier) || IS(kaplan_meier_mean) || IS(logrank_test) ||
        IS(generalized_kendall)) {
        uint8_t *fl = (uint8_t *)R_alloc(nz + 1, 1);
        for (size_t i = 0; i < nz; i++) fl[i] = a->z[i] == 0 ? 0 : (a->z[i] == 1 ? 1 : 2);
        size_t *order = (size_t *)R_alloc(nx + ny + 1, sizeof(size_t));
        if (IS(kaplan_meier)) {
            T *ov = (T *)R_alloc(nx + 1, sizeof(T));
            T *oc = (T *)R_alloc(nx + 1, sizeof(T));
            T *ovar = (T *)R_alloc(nx + 1, sizeof(T));
            KMS r;
            memset(&r, 0, sizeof r);
            code = N(kaplan_meier)(x, nx, fl, o[0], order, nx, ov, oc, ovar, nx, &r, d);
            res[0] = (double)r.steps; res[1] = (double)r.below_first;
            res[2] = (double)r.below_first_variance;
            for (size_t i = 0; i < r.steps && i < nx; i++) {
                res[3 + i] = (double)ov[i];
                res[3 + r.steps + i] = (double)oc[i];
                res[3 + 2 * r.steps + i] = (double)ovar[i];
            }
            *res_len = 3 + 3 * r.steps;
            return code;
        }
        if (IS(kaplan_meier_mean)) {
            KMM r;
            memset(&r, 0, sizeof r);
            code = N(kaplan_meier_mean)(x, nx, fl, o[0], order, nx, &r, d);
            res[0] = (double)r.mean; res[1] = (double)r.variance; res[2] = (double)r.restricted;
            *res_len = 3;
            return code;
        }
        if (IS(logrank_test)) {
            LRK r;
            memset(&r, 0, sizeof r);
            code = N(logrank_test)(x, nx, fl, y, ny, fl + nx, o[0], o[1], o[2], order, nx + ny,
                                   &r, d);
            res[0] = (double)r.score; res[1] = (double)r.variance; res[2] = (double)r.statistic;
            res[3] = (double)r.p_value;
            *res_len = 4;
            return code;
        }
        GKT r;
        memset(&r, 0, sizeof r);
        code = N(generalized_kendall)(x, nx, fl, o[0], y, ny, fl + nx, o[1], o[2], &r, d);
        res[0] = (double)r.tau; res[1] = (double)r.score; res[2] = (double)r.variance;
        res[3] = (double)r.statistic; res[4] = (double)r.p_value;
        *res_len = 5;
        return code;
    }
    if (IS(ratio_of_means) || IS(ratio_of_means_from_summary) || IS(ratio_of_means_paired)) {
        /* opt = variances, scalar = confidence; the summary form reads (mean, sd) in x and y and the counts in z. */
        RAT rr;
        memset(&rr, 0, sizeof rr);
        if (IS(ratio_of_means)) {
            code = N(ratio_of_means)(x, nx, y, ny, o[0], p, &rr, d);
        } else if (IS(ratio_of_means_paired)) {
            code = N(ratio_of_means_paired)(x, nx, y, ny, p, &rr, d);
        } else {
            code = N(ratio_of_means_from_summary)(x[0], x[1], (size_t)a->z[0], y[0], y[1],
                                                  (size_t)a->z[1], o[0], p, &rr, d);
        }
        res[0] = (double)rr.ratio; res[1] = (double)rr.df; res[2] = (double)rr.t_quantile;
        res[3] = (double)rr.lower; res[4] = (double)rr.upper; res[5] = (double)rr.up_to;
        res[6] = (double)rr.from; res[7] = (double)rr.kind;
        *res_len = 8;
        return code;
    }
    if (IS(kaplan_meier_at)) VALUE(N(kaplan_meier_at)(p, x, y, nx, p2, &v, d));
    if (IS(kaplan_meier_quantile)) VALUE(N(kaplan_meier_quantile)(p, x, y, nx, p2, &v, d));
    if (IS(kaplan_meier_interval)) {
        /* scalar = cdf, scalar2 = variance, opt = censoring and nothing else; level in z[0]. */
        code = N(kaplan_meier_interval)(p, p2, o[0], nz ? z[0] : 0, &ci, d);
        res[0] = (double)ci.lower;
        res[1] = (double)ci.upper;
        *res_len = 2;
        return code;
    }
    if (IS(fit_work_len)) { res[0] = (double)rm_stats_fit_work_len(k0, k1); return 0; }
    if (IS(theil_sen_work_len)) { res[0] = (double)rm_stats_theil_sen_work_len(k0); return 0; }
#undef IS
#undef VALUE
#undef TEST
    Rf_error("unknown function %s", f);
    return 0;
}
