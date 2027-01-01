#ifndef RICEMATH_UDF_SHAPES
#define RICEMATH_UDF_SHAPES
#define XY_PARAMS XLOPER12 *x, XLOPER12 *y
#define XYS_PARAMS XLOPER12 *x, XLOPER12 *y, XLOPER12 *s
#define XYA_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define XYAS_PARAMS XLOPER12 *x, XLOPER12 *y, double a, XLOPER12 *s
#define X_PARAMS XLOPER12 *x
#define X_TYPE "QQ$"
#define X_ARGS "data"
#define XB_PARAMS XLOPER12 *x, double a
#define XB_TYPE "QQB$"
#define XB_ARGS "data,code"
#define XP_PARAMS XLOPER12 *x, double p
#define XP_TYPE "QQB$"
#define XP_ARGS "data,proportion"
#define XPK_PARAMS XLOPER12 *x, double p, double a
#define XPK_TYPE "QQBB$"
#define XPK_ARGS "data,p,kind"
#define XS_PARAMS XLOPER12 *x, XLOPER12 *s
#define XS_TYPE "QQQ$"
#define XS_ARGS "data,scratch"
#define XYP_PARAMS XLOPER12 *x, XLOPER12 *y, double p
#define XYP_TYPE "QQQB$"
#define XYP_ARGS "data,weights,p"
#define SORT_PARAMS XLOPER12 *x
#define SORT_TYPE "QQ$"
#define SORT_ARGS "data"
#define RANK_PARAMS XLOPER12 *x, double a, XLOPER12 *s, XLOPER12 *o
#define RANK_TYPE "QQBQQ$"
#define RANK_ARGS "data,method,order,out"
#define T_PARAMS XLOPER12 *x
#define T_TYPE "QQ$"
#define T_ARGS "table"
#define TA_PARAMS XLOPER12 *x, double a
#define TA_TYPE "QQB$"
#define TA_ARGS "table,alternative"
#define TCA_PARAMS XLOPER12 *x, double p, double a
#define TCA_TYPE "QQBB$"
#define TCA_ARGS "table,confidence,alternative"
#define MW_PARAMS XLOPER12 *x, XLOPER12 *y, double a, double b, double c, XLOPER12 *s
#define MW_TYPE "QQQBBBQ$"
#define MW_ARGS "x,y,alternative,method,continuity,scratch"
#define WX_PARAMS XLOPER12 *x, double a, double b, double c, double d, XLOPER12 *s
#define WX_TYPE "QQBBBBQ$"
#define WX_ARGS "data,zero,alternative,method,continuity,scratch"
#define XL_PARAMS XLOPER12 *x, double a
#define XL_TYPE "QQB$"
#define XL_ARGS "data,max_lag"
#define XBA_PARAMS XLOPER12 *x, double a, double b
#define XBA_TYPE "QQBB$"
#define XBA_ARGS "data,bandwidth,at"
#define HC_PARAMS XLOPER12 *x, XLOPER12 *y
#define HC_TYPE "QQQ$"
#define HC_ARGS "data,edges"
#define HE_PARAMS XLOPER12 *x, double a, double b, double c
#define HE_TYPE "QQBBB$"
#define HE_ARGS "data,lo,hi,bins"
#define HW_PARAMS XLOPER12 *x, XLOPER12 *y, XLOPER12 *s
#define HW_TYPE "QQQQ$"
#define HW_ARGS "data,weights,edges"
#define LF_PARAMS XLOPER12 *x, XLOPER12 *y
#define LF_TYPE "QQQ$"
#define LF_ARGS "x,y"
#define LFW_PARAMS XLOPER12 *x, XLOPER12 *y, XLOPER12 *s
#define LFW_TYPE "QQQQ$"
#define LFW_ARGS "x,y,weights"
#define LB_PARAMS XLOPER12 *x, XLOPER12 *y, double a, double b
#define LB_TYPE "QQQBB$"
#define LB_ARGS "x,y,at,level"
#define TS_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define TS_TYPE "QQQB$"
#define TS_ARGS "x,y,level"
#define PF_PARAMS XLOPER12 *x, XLOPER12 *y, double a, double b
#define PF_TYPE "QQQBB$"
#define PF_ARGS "x,y,degree,center"
#define MF_PARAMS XLOPER12 *x, XLOPER12 *y
#define MF_TYPE "QQQ$"
#define MF_ARGS "design,y"
#define D1_PARAMS double a
#define D1_TYPE "QB$"
#define D1_ARGS "x"
#define KE_PARAMS double a, double b
#define KE_TYPE "QBB$"
#define KE_ARGS "n,d"
#define AS_PARAMS double a, double b
#define AS_TYPE "QBB$"
#define AS_ARGS "x,copies"
#define ASC_PARAMS double a, double b, double c
#define ASC_TYPE "QBBB$"
#define ASC_ARGS "x,copies,c"
#define CV_PARAMS XLOPER12 *x
#define CV_TYPE "QQ$"
#define CV_ARGS "cdf_values"
#define KS1_PARAMS XLOPER12 *x, double a
#define KS1_TYPE "QQB$"
#define KS1_ARGS "cdf_values,method"
#define KS2_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define KS2_TYPE "QQQB$"
#define KS2_ARGS "x,y,method"
#define KU2_PARAMS XLOPER12 *x, XLOPER12 *y
#define KU2_TYPE "QQQ$"
#define KU2_ARGS "x,y"
#define ADK_PARAMS XLOPER12 *x, XLOPER12 *y
#define ADK_TYPE "QQQ$"
#define ADK_ARGS "data,sizes"
#define KM_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define KM_TYPE "QQQB$"
#define KM_ARGS "values,detected,censoring"
#define KMM_PARAMS KM_PARAMS
#define KMM_TYPE KM_TYPE
#define KMM_ARGS KM_ARGS
#define KMA_PARAMS double a, XLOPER12 *x, XLOPER12 *y, double b
#define KMA_TYPE "QBQQB$"
#define KMA_ARGS "t,steps_values,steps_cdf,below_first"
#define KMQ_PARAMS KMA_PARAMS
#define KMQ_TYPE KMA_TYPE
#define KMQ_ARGS "p,steps_values,steps_cdf,below_first"
#define KMI_PARAMS double a, double b, double c, double d
#define KMI_TYPE "QBBBB$"
#define KMI_ARGS "cdf,variance,censoring,level"
#define LR_PARAMS XLOPER12 *x, XLOPER12 *xd, XLOPER12 *y, XLOPER12 *yd, double a, double b, double c
#define LR_TYPE "QQQQQBBB$"
#define LR_ARGS "x,x_detected,y,y_detected,censoring,weight,alternative"
#define GK_PARAMS XLOPER12 *x, XLOPER12 *xd, double a, XLOPER12 *y, XLOPER12 *yd, double b, double c
#define GK_TYPE "QQQBQQBB$"
#define GK_ARGS "x,x_detected,x_censoring,y,y_detected,y_censoring,alternative"
#define RM_PARAMS XLOPER12 *x, XLOPER12 *y, double a, double b
#define RM_TYPE "QQQBB$"
#define RM_ARGS "x,y,variances,confidence"
#define RS_PARAMS double m1, double s1, double n1, double m2, double s2, double n2, double a, double b
#define RS_TYPE "QBBBBBBBB$"
#define RS_ARGS "mean1,sd1,n1,mean2,sd2,n2,variances,confidence"
#define RP_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define RP_TYPE "QQQB$"
#define RP_ARGS "x,y,confidence"
#define HD_TYPE HC_TYPE
#define HD_ARGS HC_ARGS
#define HEC_TYPE HE_TYPE
#define HEC_ARGS HE_ARGS
#define HED_TYPE HE_TYPE
#define HED_ARGS HE_ARGS
#define HWD_TYPE HW_TYPE
#define HWD_ARGS HW_ARGS
#define LFO_TYPE LF_TYPE
#define LFO_ARGS LF_ARGS
#define XLV_TYPE XL_TYPE
#define XLV_ARGS XL_ARGS
#define AN_PARAMS XLOPER12 *x, XLOPER12 *y
#define AN_TYPE LF_TYPE
#define AN_ARGS "data,sizes"
#define ANS_PARAMS XLOPER12 *x, XLOPER12 *y, XLOPER12 *s
#define ANS_TYPE LFW_TYPE
#define ANS_ARGS "counts,means,sd"
#define BT_PARAMS XLOPER12 *x, XLOPER12 *y
#define BT_TYPE LF_TYPE
#define BT_ARGS "data,sizes"
#define BTS_PARAMS XLOPER12 *x, XLOPER12 *y
#define BTS_TYPE LF_TYPE
#define BTS_ARGS "counts,variances"
#define BF_PARAMS XLOPER12 *x, XLOPER12 *y
#define BF_TYPE LF_TYPE
#define BF_ARGS "data,sizes"
#define LV_PARAMS XLOPER12 *x, XLOPER12 *y, double a, double b
#define LV_TYPE LB_TYPE
#define LV_ARGS "data,sizes,centre,trim"
#define KW_PARAMS XLOPER12 *x, XLOPER12 *y
#define KW_TYPE LF_TYPE
#define KW_ARGS "data,sizes"
#define FT_PARAMS XLOPER12 *x, XLOPER12 *y
#define FT_TYPE LF_TYPE
#define FT_ARGS "x,y"
#define DESC_PARAMS XLOPER12 *x, double a
#define DESC_TYPE XB_TYPE
#define DESC_ARGS "data,confidence"
#define CMP_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define CMP_TYPE TS_TYPE
#define CMP_ARGS "x,y,confidence"
#define PAI_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define PAI_TYPE TS_TYPE
#define PAI_ARGS "x,y,confidence"
#define CG_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define CG_TYPE TS_TYPE
#define CG_ARGS "observed,expected,estimated_parameters"
#define GG_PARAMS XLOPER12 *x, XLOPER12 *y, double a
#define GG_TYPE TS_TYPE
#define GG_ARGS "observed,expected,estimated_parameters"
#define CU_PARAMS XLOPER12 *x
#define CU_TYPE X_TYPE
#define CU_ARGS "observed"
#define CI_PARAMS XLOPER12 *x, double a
#define CI_TYPE XB_TYPE
#define CI_ARGS "table,yates"
#define GI_PARAMS XLOPER12 *x
#define GI_TYPE X_TYPE
#define GI_ARGS "table"
#define CVS_PARAMS XLOPER12 *x
#define CVS_TYPE X_TYPE
#define CVS_ARGS "table"
#define EC_PARAMS XLOPER12 *x
#define EC_TYPE X_TYPE
#define EC_ARGS "table"
#define PHI_PARAMS XLOPER12 *x
#define PHI_TYPE X_TYPE
#define PHI_ARGS "table"
#define MC_PARAMS XLOPER12 *x, double a
#define MC_TYPE XB_TYPE
#define MC_ARGS "discordant,exact"
#define PA_PARAMS XLOPER12 *x, double a
#define PA_TYPE XB_TYPE
#define PA_ARGS "p,method"
#define REJ_PARAMS XLOPER12 *x, double a, double b
#define REJ_TYPE XBA_TYPE
#define REJ_ARGS "p,alpha,method"
#define T1_PARAMS XLOPER12 *x, double a, double b
#define T1_TYPE "QQBB$"
#define T1_ARGS "data,mu0,confidence"
#define T2_PARAMS RM_PARAMS
#define T2_TYPE RM_TYPE
#define T2_ARGS RM_ARGS
#define TP_PARAMS RP_PARAMS
#define TP_TYPE RP_TYPE
#define TP_ARGS RP_ARGS
#define T1S_PARAMS double m1, double s1, double n1, double a, double b
#define T1S_TYPE "QBBBBB$"
#define T1S_ARGS "mean,sd,n,mu0,confidence"
#define T2S_PARAMS RS_PARAMS
#define T2S_TYPE RS_TYPE
#define T2S_ARGS RS_ARGS
#define VER_PARAMS void
#define VER_TYPE "Q$"
#define VER_ARGS ""
#endif
/* C name, Excel id, argument shape, function help and output units. */
UDF(pearson_test, PEARSON_TEST, XYA, "Pearson correlation and its Student-t p-value for x and y. One row: statistic (unitless, -1 to 1), p_value (unitless). alternative: 0 two-sided, 1 less, 2 greater.")
UDF(spearman_test, SPEARMAN_TEST, XYAS, "Spearman rank correlation and its asymptotic p-value for x and y. One row: statistic (unitless, -1 to 1), p_value (unitless). alternative: 0 two-sided, 1 less, 2 greater; scratch: at least 3 times the length of x cells.")
UDF(pearson, PEARSON, XY, "Pearson correlation of x and y. Unitless, -1 to 1.")
UDF(spearman, SPEARMAN, XYS, "Spearman rank correlation of x and y. Unitless, -1 to 1. scratch: at least 3 times the length of x cells.")
UDF(kendall_tau_b, KENDALL_TAU_B, XY, "Unitless correlation.")
UDF(kendall_tau_b_merge, KENDALL_TAU_B_MERGE, XYS, "Unitless correlation; scratch needs 3n cells.")
UDF(fisher_exact, FISHER_EXACT, TA, "Unitless odds ratio and p-value.")
UDF(fisher_conditional_odds_ratio, FISHER_CONDITIONAL_ODDS_RATIO, T, "Unitless conditional odds ratio.")
UDF(fisher_odds_ratio_interval, FISHER_ODDS_RATIO_INTERVAL, TCA, "Unitless lower and upper odds ratio bounds.")
UDF(mann_whitney, MANN_WHITNEY, MW, "Unitless U statistic and p-value; method 0 exact, 1 asymptotic.")
UDF(mean, MEAN, X, "Mean in data units.")
UDF(variance, VARIANCE, XB, "Variance in squared data units; bias 0 biased, 1 corrected.")
UDF(skewness, SKEWNESS, XB, "Unitless skewness; bias 0 biased, 1 corrected.")
UDF(kurtosis, KURTOSIS, XB, "Unitless excess kurtosis; bias 0 biased, 1 corrected.")
UDF(weighted_mean, WEIGHTED_MEAN, XY, "Weighted mean in data units.")
UDF(weighted_variance, WEIGHTED_VARIANCE, XY, "Weighted variance in squared data units.")
UDF(weighted_variance_frequency, WEIGHTED_VARIANCE_FREQUENCY, XY, "Frequency variance in squared data units.")
UDF(weighted_variance_reliability, WEIGHTED_VARIANCE_RELIABILITY, XY, "Reliability variance in squared data units.")
UDF(sort_values, SORT_VALUES, SORT, "Sorted values in data units.")
UDF(median, MEDIAN, X, "Median in data units.")
UDF(rank, RANK, RANK, "Unitless ranks; method 0 average, 1 min, 2 max, 3 dense, 4 ordinal.")
UDF(trimmed_mean, TRIMMED_MEAN, XP, "Trimmed mean in data units; proportion in [0,0.5).")
UDF(winsorized_mean, WINSORIZED_MEAN, XP, "Winsorized mean in data units; proportion in [0,0.5).")
UDF(hodges_lehmann, HODGES_LEHMANN, XS, "Hodges-Lehmann location in data units; scratch n(n+1)/2.")
UDF(hodges_lehmann_shift, HODGES_LEHMANN_SHIFT, XYS, "Hodges-Lehmann shift in data units; scratch nx*ny.")
UDF(quantile, QUANTILE, XPK, "Quantile in data units; p in [0,1], kind 0 through 8.")
UDF(quantile_sorted, QUANTILE_SORTED, XPK, "Sorted quantile in data units; p in [0,1], kind 0 through 8.")
UDF(iqr, IQR, XB, "Interquartile range in data units; kind 0 through 8.")
UDF(weighted_quantile, WEIGHTED_QUANTILE, XYP, "Weighted quantile in data units; p in [0,1].")
UDF(weighted_quantile_sorted, WEIGHTED_QUANTILE_SORTED, XYP, "Sorted weighted quantile in data units; p in [0,1].")
UDF(weighted_median, WEIGHTED_MEDIAN, XY, "Weighted median in data units.")
UDF(mad, MAD, XS, "MAD in data units; scratch n.")
UDF(mad_normal, MAD_NORMAL, XS, "Normal MAD in data units; scratch n.")
UDF(sn, SN, XS, "Sn in data units; scratch 2n.")
UDF(qn, QN, XS, "Qn in data units; scratch n(n-1)/2.")
UDF(wilcoxon, WILCOXON, WX, "Unitless T+ statistic and p-value; zero 0 Wilcox, 1 Pratt, 2 Zsplit.")
UDF(autocorrelation_biased, AUTOCORRELATION_BIASED, XLV, "Biased autocorrelation for lags 0 to max_lag. One row of max_lag + 1 values, unitless.")
UDF(autocorrelation_unbiased, AUTOCORRELATION_UNBIASED, XLV, "Unbiased autocorrelation for lags 0 to max_lag. One row of max_lag + 1 values, unitless.")
UDF(autocovariance_biased, AUTOCOVARIANCE_BIASED, XLV, "Biased autocovariance for lags 0 to max_lag. One row of max_lag + 1 values in squared data units.")
UDF(autocovariance_unbiased, AUTOCOVARIANCE_UNBIASED, XLV, "Unbiased autocovariance for lags 0 to max_lag. One row of max_lag + 1 values in squared data units.")
UDF(ljung_box, LJUNG_BOX, XL, "Ljung-Box statistic for lags 1 to max_lag. Unitless.")
UDF(bandwidth_scott, BANDWIDTH_SCOTT, X, "Scott kernel bandwidth in data units.")
UDF(bandwidth_silverman, BANDWIDTH_SILVERMAN, X, "Silverman kernel bandwidth in data units.")
UDF(bin_width_sturges, BIN_WIDTH_STURGES, X, "Sturges bin width in data units.")
UDF(bin_width_scott, BIN_WIDTH_SCOTT, X, "Scott bin width in data units.")
UDF(bin_width_freedman_diaconis, BIN_WIDTH_FREEDMAN_DIACONIS, X, "Freedman-Diaconis bin width in data units.")
UDF(kde_gaussian, KDE_GAUSSIAN, XBA, "Gaussian kernel density at one point, in 1 per data unit; bandwidth in data units.")
UDF(kde_gaussian_cdf, KDE_GAUSSIAN_CDF, XBA, "Gaussian kernel cumulative distribution at one point, unitless; bandwidth in data units.")
UDF(histogram_counts, HISTOGRAM_COUNTS, HC, "Counts per bin for the edges. One row of edges - 1 whole numbers.")
UDF(histogram_density, HISTOGRAM_DENSITY, HD, "Density per bin for the edges, in 1 per data unit. One row of edges - 1 values.")
UDF(histogram_equal_counts, HISTOGRAM_EQUAL_COUNTS, HEC, "Counts for bins equal bins from lo to hi. One row of bins whole numbers.")
UDF(histogram_equal_density, HISTOGRAM_EQUAL_DENSITY, HED, "Density for bins equal bins from lo to hi, in 1 per data unit. One row of bins values.")
UDF(histogram_weighted, HISTOGRAM_WEIGHTED, HW, "Weight sum per bin for the edges, in weight units. One row of edges - 1 values.")
UDF(histogram_weighted_density, HISTOGRAM_WEIGHTED_DENSITY, HWD, "Weighted density per bin for the edges, in 1 per data unit. One row of edges - 1 values.")
UDF(linear_fit, LINEAR_FIT, LF, "Line fit of y on x. One row: slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df.")
UDF(linear_fit_weighted, LINEAR_FIT_WEIGHTED, LFW, "Weighted line fit of y on x. One row: slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df.")
UDF(linear_fit_origin, LINEAR_FIT_ORIGIN, LFO, "Line fit through the origin. One row: slope, slope_se, r_squared, residual_sd, t_slope, p_slope, df.")
UDF(linear_band, LINEAR_BAND, LB, "Fit at one x with limits in y units. One row: estimate, conf_lower, conf_upper, pred_lower, pred_upper. level in (0,1).")
UDF(theil_sen, THEIL_SEN, TS, "Theil-Sen line. One row: slope, intercept, slope_lower, slope_upper. level in (0,1).")
UDF(poly_fit, POLY_FIT, PF, "Polynomial fit in powers of x minus center. One row: degree + 1 coefficients, degree + 1 standard errors, r_squared, residual_sd, df.")
UDF(multi_fit, MULTI_FIT, MF, "Multiple linear fit; design has one column per term and one row per y. One row: coefficients, standard errors, r_squared, residual_sd, df.")
UDF(kolmogorov_sf, KOLMOGOROV_SF, D1, "Kolmogorov limit-law tail probability. Unitless.")
UDF(kuiper_sf, KUIPER_SF, D1, "Kuiper limit-law tail probability. Unitless.")
UDF(kolmogorov_exact_sf, KOLMOGOROV_EXACT_SF, KE, "Exact Kolmogorov tail probability of n values at distance d. Unitless.")
UDF(anderson_darling_sf, ANDERSON_DARLING_SF, AS, "Anderson-Darling limit-law tail probability. Unitless.")
UDF(anderson_darling_sf_at, ANDERSON_DARLING_SF_AT, ASC, "Anderson-Darling tail probability on contour position c. Unitless.")
UDF(ks_one_sample, KS_ONE_SAMPLE, KS1, "Kolmogorov-Smirnov one-sample test of model CDF values. One row: statistic, p_value, both unitless. method: 0 exact, 1 asymptotic.")
UDF(ks_two_sample, KS_TWO_SAMPLE, KS2, "Kolmogorov-Smirnov two-sample test. One row: statistic, p_value, both unitless. method: 0 exact, 1 asymptotic.")
UDF(kuiper_one_sample, KUIPER_ONE_SAMPLE, CV, "Kuiper one-sample test of model CDF values. One row: statistic, p_value, both unitless.")
UDF(kuiper_two_sample, KUIPER_TWO_SAMPLE, KU2, "Kuiper two-sample test. One row: statistic, p_value, both unitless.")
UDF(anderson_darling_one_sample, ANDERSON_DARLING_ONE_SAMPLE, CV, "Anderson-Darling one-sample test of model CDF values. One row: statistic, p_value, both unitless.")
UDF(anderson_darling_k_sample, ANDERSON_DARLING_K_SAMPLE, ADK, "Anderson-Darling k-sample test of pooled data cut by sizes. One row: statistic, mean, variance, p_value, all unitless.")
UDF(kaplan_meier, KAPLAN_MEIER, KM, "Product-limit estimate. First row: steps, below_first, its variance. Then one row per step: value (data unit), cdf, variance. censoring: 0 right, 1 left.")
UDF(kaplan_meier_at, KAPLAN_MEIER_AT, KMA, "Product-limit estimate at t. Unitless.")
UDF(kaplan_meier_quantile, KAPLAN_MEIER_QUANTILE, KMQ, "Quantile of the product-limit estimate, in data units.")
UDF(kaplan_meier_mean, KAPLAN_MEIER_MEAN, KMM, "Mean of the product-limit estimate. One row: mean (data unit), variance (squared data unit), restricted (0 or 1). censoring: 0 right, 1 left.")
UDF(kaplan_meier_interval, KAPLAN_MEIER_INTERVAL, KMI, "Confidence interval of a product-limit value. One row: low, high, unitless. censoring: 0 right, 1 left.")
UDF(logrank_test, LOGRANK_TEST, LR, "Two-sample test with limits. One row: score, variance, statistic, p_value. censoring: 0 right, 1 left; weight: 0 log-rank, 1 Gehan; alternative: 0 two-sided, 1 less, 2 greater.")
UDF(generalized_kendall, GENERALIZED_KENDALL, GK, "Generalized Kendall test with limits in both variables. One row: tau, score, variance, statistic, p_value. censoring: 0 right, 1 left; alternative: 0 two-sided, 1 less, 2 greater.")
UDF(ratio_of_means, RATIO_OF_MEANS, RM, "Limits of the ratio of two sample means (Fieller). One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is #N/A. variances: 0 pooled, 1 Welch.")
UDF(ratio_of_means_from_summary, RATIO_OF_MEANS_FROM_SUMMARY, RS, "Limits of the ratio of two sample means from means, standard deviations and counts. One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is #N/A.")
UDF(ratio_of_means_paired, RATIO_OF_MEANS_PAIRED, RP, "Limits of the ratio of the means of paired samples. One row: ratio, df, t_quantile, lower, upper, up_to, from, status. A limit that does not exist is #N/A.")

UDF(anova_one_way, ANOVA_ONE_WAY, AN, "One-way ANOVA; concatenated groups and their sizes.")
UDF(anova_one_way_from_summary, ANOVA_ONE_WAY_FROM_SUMMARY, ANS, "ANOVA from equal-length counts, means and sample standard deviations.")
UDF(bartlett, BARTLETT, BT, "Bartlett test of equal variances.")
UDF(bartlett_from_summary, BARTLETT_FROM_SUMMARY, BTS, "Bartlett test from equal-length counts and sample variances.")
UDF(brown_forsythe, BROWN_FORSYTHE, BF, "Brown-Forsythe test of equal variances.")
UDF(levene, LEVENE, LV, "Levene test; centre 0 mean, 1 median, 2 trimmed; trim proportion.")
UDF(kruskal_wallis, KRUSKAL_WALLIS, KW, "Kruskal-Wallis test of concatenated groups.")
UDF(f_test_variances, F_TEST_VARIANCES, FT, "F test of two sample variances.")
UDF(cohen_d, COHEN_D, XY, "Unitless standardized difference of two sample means.")
UDF(hedges_g, HEDGES_G, XY, "Unitless standardized difference of two sample means.")
UDF(describe_sample, DESCRIBE_SAMPLE, DESC, "Sample description; confidence strictly between zero and one.")
UDF(compare_two_groups, COMPARE_TWO_GROUPS, CMP, "Sample comparison; confidence strictly between zero and one.")
UDF(compare_paired, COMPARE_PAIRED, PAI, "Sample comparison; confidence strictly between zero and one.")
UDF(chi_square_gof, CHI_SQUARE_GOF, CG, "Goodness of fit; nonnegative integer observed counts, expected counts and fitted parameter count.")
UDF(g_test_gof, G_TEST_GOF, GG, "Goodness of fit; nonnegative integer observed counts, expected counts and fitted parameter count.")
UDF(chi_square_gof_uniform, CHI_SQUARE_GOF_UNIFORM, CU, "Chi-square fit to equal expected counts.")
UDF(chi_square_independence, CHI_SQUARE_INDEPENDENCE, CI, "Chi-square independence; rectangular count range; yates 0 or 1.")
UDF(g_test_independence, G_TEST_INDEPENDENCE, GI, "G test of independence of a rectangular count range.")
UDF(cramers_v, CRAMERS_V, CVS, "Unitless association of a rectangular count range.")
UDF(expected_counts, EXPECTED_COUNTS, EC, "Expected counts, flattened row by row.")
UDF(phi_coefficient, PHI_COEFFICIENT, PHI, "Phi coefficient; four counts in row order.")
UDF(mcnemar, MCNEMAR, MC, "McNemar test; two discordant counts; exact 0 or 1.")
UDF(p_adjust, P_ADJUST, PA, "Adjusted p-values; method 0 Bonferroni, 1 Sidak, 2 Holm, 3 Holm-Sidak, 4 Hochberg, 5 BH, 6 BY.")
UDF(reject, REJECT, REJ, "Rejection flags 0 or 1 in input order followed by the rejection count; alpha in [0,1], adjustment method 0 to 6.")
UDF(t_test_one_sample, T_TEST_ONE_SAMPLE, T1, "One-sample t test against mu0; confidence in (0,1). One row in TTestResult field order.")
UDF(t_test_one_sample_from_summary, T_TEST_ONE_SAMPLE_FROM_SUMMARY, T1S, "One-sample t test from mean, sample sd and count; confidence in (0,1). One row in TTestResult field order.")
UDF(t_test_two_sample, T_TEST_TWO_SAMPLE, T2, "Two-sample t test; variances 0 pooled, 1 Welch; confidence in (0,1). One row in TTestResult field order.")
UDF(t_test_two_sample_from_summary, T_TEST_TWO_SAMPLE_FROM_SUMMARY, T2S, "Two-sample t test from means, sample sds and counts; variances 0 pooled, 1 Welch; confidence in (0,1). One row in TTestResult field order.")
UDF(t_test_paired, T_TEST_PAIRED, TP, "Paired t test of x minus y; confidence in (0,1). One row in TTestResult field order.")
UDF(version, VERSION, VER, "C library version as text.")
