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
