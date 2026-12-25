\name{ricemath-functions}
\alias{rm_pearson_test}
\alias{rm_spearman_test}
\alias{rm_pearson}
\alias{rm_spearman}
\alias{rm_kendall_tau_b}
\alias{rm_kendall_tau_b_merge}
\alias{rm_fisher_exact}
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
rm_chi_square_gof(observed, expected, estimated_parameters = 0, single = FALSE)
rm_chi_square_gof_uniform(observed, single = FALSE)
rm_chi_square_independence(table, yates = FALSE, single = FALSE)
rm_g_test_gof(observed, expected, estimated_parameters = 0, single = FALSE)
rm_g_test_independence(table, single = FALSE)
rm_expected_counts(table, single = FALSE)
rm_cramers_v(table, single = FALSE)
rm_phi_coefficient(a, b, c, d, single = FALSE)
rm_mcnemar(b, c, exact = FALSE, single = FALSE)
rm_p_adjust(p, method = "holm", single = FALSE)
rm_reject(p, alpha = 0.05, method = "holm", single = FALSE)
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
rm_fisher_exact(table, alternative = "two.sided", single = FALSE)
rm_fisher_conditional_odds_ratio(table, single = FALSE)
rm_fisher_odds_ratio_interval(table, confidence = 0.95, alternative = "two.sided", single = FALSE)
rm_pearson(x, y, single = FALSE)
rm_spearman(x, y, single = FALSE)
rm_kendall_tau_b(x, y, single = FALSE)
rm_kendall_tau_b_merge(x, y, single = FALSE)
rm_pearson_test(x, y, alternative = "two.sided", single = FALSE)
rm_spearman_test(x, y, alternative = "two.sided", single = FALSE)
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
\item{method}{"exact" or "asymptotic"; for rm_p_adjust and rm_reject one of "bonferroni", "sidak", "holm", "holm-sidak", "hochberg", "bh", "by" (capitals work, so "BH" and "BY" too).}
\item{correct}{Use the continuity correction.}
\item{zero}{"wilcox", "pratt" or "zsplit".}
\item{ties}{"average", "min", "max", "dense" or "ordinal".}
\item{unbiased}{Use the sample correction.}
\item{p}{A fraction from 0 to 1.}
\item{type}{A quantile rule from 1 to 9.}
\item{proportion}{The fraction cut or replaced at each end.}
\item{confidence}{A fraction between 0 and 1.}
\item{observed}{A vector of counts.}
\item{expected}{A vector of expected counts, as long as observed.}
\item{estimated_parameters}{The number of parameters estimated from the data.}
\item{table}{A matrix of whole counts (any size for the count tests; 2 by 2 for rm_fisher_exact).}
\item{yates}{Apply the Yates correction.}
\item{a, b, c, d}{Whole counts of a 2 by 2 table, in row order (rm_mcnemar takes b and c).}
\item{exact}{Use the exact binomial form.}
\item{alpha}{The level for rm_reject, above 0 and below 1.}
\item{single}{Compute in single precision.}
\item{code}{A return code of the C library.}
}
\value{A number, a numeric vector, or a list for tests and intervals.}
