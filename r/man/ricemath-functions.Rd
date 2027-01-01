\name{ricemath-functions}
\alias{rm_t_test_one_sample}
\alias{rm_t_test_two_sample}
\alias{rm_t_test_paired}
\alias{rm_t_test_one_sample_from_summary}
\alias{rm_t_test_two_sample_from_summary}
\alias{rm_cohen_d}
\alias{rm_hedges_g}
\alias{rm_anova_one_way}
\alias{rm_anova_one_way_from_summary}
\alias{rm_kruskal_wallis}
\alias{rm_f_test_variances}
\alias{rm_levene}
\alias{rm_brown_forsythe}
\alias{rm_bartlett}
\alias{rm_bartlett_from_summary}
\alias{rm_chi_square_gof}
\alias{rm_chi_square_gof_uniform}
\alias{rm_chi_square_independence}
\alias{rm_g_test_gof}
\alias{rm_g_test_independence}
\alias{rm_expected_counts}
\alias{rm_cramers_v}
\alias{rm_phi_coefficient}
\alias{rm_mcnemar}
\alias{rm_p_adjust}
\alias{rm_reject}
\alias{rm_describe_sample}
\alias{rm_compare_two_groups}
\alias{rm_compare_paired}
\alias{rm_pearson_test}
\alias{rm_spearman_test}
\alias{rm_pearson}
\alias{rm_spearman}
\alias{rm_kendall_tau_b}
\alias{rm_kendall_tau_b_merge}
\alias{rm_fisher_exact}
\alias{rm_fisher_conditional_odds_ratio}
\alias{rm_fisher_odds_ratio_interval}
\alias{rm_mann_whitney}
\alias{rm_wilcoxon}
\alias{rm_mean}
\alias{rm_variance}
\alias{rm_skewness}
\alias{rm_kurtosis}
\alias{rm_weighted_mean}
\alias{rm_weighted_variance}
\alias{rm_weighted_variance_frequency}
\alias{rm_weighted_variance_reliability}
\alias{rm_sort_values}
\alias{rm_median}
\alias{rm_rank}
\alias{rm_trimmed_mean}
\alias{rm_winsorized_mean}
\alias{rm_hodges_lehmann}
\alias{rm_hodges_lehmann_shift}
\alias{rm_quantile}
\alias{rm_quantile_sorted}
\alias{rm_iqr}
\alias{rm_weighted_quantile}
\alias{rm_weighted_quantile_sorted}
\alias{rm_weighted_median}
\alias{rm_mad}
\alias{rm_mad_normal}
\alias{rm_sn}
\alias{rm_qn}
\alias{rm_version}
\alias{rm_error_kind}
\alias{rm_error_kind_name}
\title{Descriptive Statistics, Rank Tests and Robust Estimates}
\description{
Calculations of the ricemath C library. Invalid input raises an error of class
\code{ricemath_error}.
}
\usage{
rm_sort_values(x, single = FALSE)
rm_median(x, single = FALSE)
rm_rank(x, ties = "average", single = FALSE)
rm_quantile(x, p, type = 7, single = FALSE)
rm_quantile_sorted(sorted, p, type = 7, single = FALSE)
rm_iqr(x, type = 7, single = FALSE)
rm_weighted_quantile(x, weights, p, single = FALSE)
rm_weighted_quantile_sorted(sorted, weights, p, single = FALSE)
rm_weighted_median(x, weights, single = FALSE)
rm_mean(x, single = FALSE)
rm_variance(x, unbiased = TRUE, single = FALSE)
rm_skewness(x, unbiased = TRUE, single = FALSE)
rm_kurtosis(x, unbiased = TRUE, single = FALSE)
rm_weighted_mean(x, weights, single = FALSE)
rm_weighted_variance(x, weights, single = FALSE)
rm_weighted_variance_frequency(x, weights, single = FALSE)
rm_weighted_variance_reliability(x, weights, single = FALSE)
rm_trimmed_mean(x, proportion, single = FALSE)
rm_winsorized_mean(x, proportion, single = FALSE)
rm_hodges_lehmann(x, single = FALSE)
rm_hodges_lehmann_shift(x, y, single = FALSE)
rm_mad(x, single = FALSE)
rm_mad_normal(x, single = FALSE)
rm_sn(x, single = FALSE)
rm_qn(x, single = FALSE)
rm_mann_whitney(x, y, alternative = "two.sided", method = "exact", correct = FALSE, single = FALSE)
rm_wilcoxon(x, zero = "wilcox", alternative = "two.sided", method = "exact", correct = FALSE, single = FALSE)
rm_chi_square_gof(observed, expected, estimated_parameters = 0, single = FALSE)
rm_chi_square_gof_uniform(observed, single = FALSE)
rm_chi_square_independence(table, yates = TRUE, single = FALSE)
rm_g_test_gof(observed, expected, estimated_parameters = 0, single = FALSE)
rm_g_test_independence(table, single = FALSE)
rm_expected_counts(table, single = FALSE)
rm_cramers_v(table, single = FALSE)
rm_phi_coefficient(a, b, c, d, single = FALSE)
rm_mcnemar(b, c, exact = TRUE, single = FALSE)
rm_p_adjust(p, method = "holm", single = FALSE)
rm_reject(p, alpha = 0.05, method = "holm", single = FALSE)
rm_describe_sample(x, confidence = 0.95, single = FALSE)
rm_compare_two_groups(x, y, confidence = 0.95, single = FALSE)
rm_compare_paired(before, after, confidence = 0.95, single = FALSE)
rm_fisher_exact(table, alternative = "two.sided", single = FALSE)
rm_fisher_conditional_odds_ratio(table, single = FALSE)
rm_fisher_odds_ratio_interval(table, confidence = 0.95, alternative = "two.sided", single = FALSE)
rm_pearson(x, y, single = FALSE)
rm_spearman(x, y, single = FALSE)
rm_kendall_tau_b(x, y, single = FALSE)
rm_kendall_tau_b_merge(x, y, single = FALSE)
rm_pearson_test(x, y, alternative = "two.sided", single = FALSE)
rm_spearman_test(x, y, alternative = "two.sided", single = FALSE)
rm_t_test_one_sample(x, mu = 0, conf.level = 0.95, alternative = "two.sided", single = FALSE)
rm_t_test_two_sample(x, y, var.equal = FALSE, conf.level = 0.95, alternative = "two.sided", single = FALSE)
rm_t_test_paired(x, y, conf.level = 0.95, alternative = "two.sided", single = FALSE)
rm_t_test_one_sample_from_summary(mean, sd, n, mu = 0, conf.level = 0.95, alternative = "two.sided", single = FALSE)
rm_t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, var.equal = FALSE, conf.level = 0.95, alternative = "two.sided", single = FALSE)
rm_cohen_d(x, y, single = FALSE)
rm_hedges_g(x, y, single = FALSE)
rm_anova_one_way(groups, single = FALSE)
rm_anova_one_way_from_summary(n, mean, sd, single = FALSE)
rm_kruskal_wallis(groups, single = FALSE)
rm_f_test_variances(x, y, alternative = "two.sided", single = FALSE)
rm_levene(groups, center = "median", trim = 0.1, single = FALSE)
rm_brown_forsythe(groups, single = FALSE)
rm_bartlett(groups, single = FALSE)
rm_bartlett_from_summary(n, variance, single = FALSE)
rm_version()
rm_error_kind(code)
rm_error_kind_name(code)
}
\arguments{
\item{x, y}{Numeric vectors of finite values.}
\item{sorted}{Numeric vector in ascending order.}
\item{weights}{One non-negative weight for each value.}
\item{table}{A 2 by 2 matrix of whole counts.}
\item{alternative}{"two.sided", "less" or "greater".}
\item{method}{"exact" or "asymptotic".}
\item{correct}{Use the continuity correction.}
\item{zero}{"wilcox", "pratt" or "zsplit".}
\item{ties}{"average", "min", "max", "dense" or "ordinal".}
\item{unbiased}{Use the sample correction.}
\item{p}{A fraction from 0 to 1.}
\item{type}{A quantile rule from 1 to 9.}
\item{proportion}{The fraction cut or replaced at each end.}
\item{confidence}{A fraction between 0 and 1.}
\item{groups}{A list of numeric vectors, one per group.}
\item{mu}{The mean that the null hypothesis states.}
\item{conf.level}{The level of the interval, a fraction between 0 and 1.}
\item{var.equal}{TRUE for the pooled test, FALSE for the Welch test.}
\item{mean}{The mean of the sample.}
\item{sd}{The standard deviation of the sample.}
\item{n}{The count of the sample, or counts of the groups.}
\item{mean1}{Mean of group 1.}
\item{sd1}{Standard deviation of group 1.}
\item{n1}{Count of group 1.}
\item{mean2}{Mean of group 2.}
\item{sd2}{Standard deviation of group 2.}
\item{n2}{Count of group 2.}
\item{center}{"mean", "median" or "trimmed".}
\item{trim}{The fraction cut at each end when center is "trimmed".}
\item{variance}{The variance of each group.}
\item{single}{Compute in single precision.}
\item{code}{A return code of the C library.}
}
\value{A number, a numeric vector, or a list for tests and intervals.}
