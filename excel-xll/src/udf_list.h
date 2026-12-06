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
#define XYM_PARAMS XY_PARAMS
#define XYM_TYPE XY_TYPE
#define XYM_ARGS XY_ARGS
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
UDF(weighted_median, WEIGHTED_MEDIAN, XYM, "Weighted median in data units.")
UDF(mad, MAD, XS, "MAD in data units; scratch n.")
UDF(mad_normal, MAD_NORMAL, XS, "Normal MAD in data units; scratch n.")
UDF(sn, SN, XS, "Sn in data units; scratch 2n.")
UDF(qn, QN, XS, "Qn in data units; scratch n(n-1)/2.")
UDF(wilcoxon, WILCOXON, WX, "Unitless T+ statistic and p-value; zero 0 Wilcox, 1 Pratt, 2 Zsplit.")
