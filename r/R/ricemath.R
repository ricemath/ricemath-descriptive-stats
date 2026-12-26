# Every function takes single = TRUE to compute in single precision.

.kinds <- c("invalid_input", "no_value", "null_pointer", "panic", "unknown_error")

.numbers <- function(value, name) {
  if (!is.numeric(value) && !is.logical(value)) {
    stop(sprintf("%s must be numeric", name), call. = FALSE)
  }
  as.double(value)
}

.one <- function(value, name) {
  value <- .numbers(value, name)
  if (length(value) != 1L) stop(sprintf("%s must be one number", name), call. = FALSE)
  value
}

# The position of a choice, counted from 0 as the C library counts.
.choice <- function(value, choices) match(match.arg(value, choices), choices) - 1L

.flag <- function(value) {
  if (!isTRUE(value) && !isFALSE(value)) stop("a flag must be TRUE or FALSE", call. = FALSE)
  as.integer(value)
}

# A quantile type from 1 to 9; other values reach the library, which rejects them.
.type <- function(type) {
  type <- .one(type, "type")
  if (is.finite(type) && type %in% 1:9) as.integer(type) - 1L else -1L
}

.table <- function(table) {
  if (!is.matrix(table) || !identical(dim(table), c(2L, 2L))) {
    stop("table must be a 2 by 2 matrix", call. = FALSE)
  }
  cells <- .numbers(t(table), "table")
  if (any(!is.finite(cells) | cells < 0 | cells != floor(cells) | cells > 2^53)) {
    stop("table must hold whole counts from 0 to 2^53", call. = FALSE)
  }
  cells
}

.run <- function(name, x = double(), y = double(), z = double(), scratch = 0, scalar = 0,
                 scalar2 = 0, opt = integer(), table = double(), single = FALSE, cap = 0) {
  out <- .Call(rm_call, name, .numbers(x, "x"), .numbers(y, "y"), .numbers(z, "z"),
               as.double(scratch), as.double(scalar), as.double(scalar2), as.integer(opt), table,
               .flag(single) == 1L, as.double(cap))
  if (out[[2L]] != 0L) {
    kind <- .kinds[min(out[[2L]], length(.kinds))]
    field <- out[[3L]]
    text <- paste0("rm_", name, ": ", kind, if (nzchar(field)) paste0(" (", field, ")"),
                   ": ", out[[4L]])
    stop(structure(
      class = c(paste0("ricemath_", kind), "ricemath_error", "error", "condition"),
      list(message = text, call = NULL, kind = kind, field = field, reason = out[[4L]])
    ))
  }
  out[[1L]]
}

.test <- function(value) list(statistic = value[1L], p_value = value[2L])

.sides <- c("two.sided", "less", "greater")
.methods <- c("exact", "asymptotic")

rm_pearson_test <- function(x, y, alternative = "two.sided", single = FALSE) {
  .test(.run("pearson_test", x, y, opt = .choice(alternative, .sides), single = single))
}
rm_spearman_test <- function(x, y, alternative = "two.sided", single = FALSE) {
  .test(.run("spearman_test", x, y, scratch = 3 * length(x),
             opt = .choice(alternative, .sides), single = single))
}
rm_pearson <- function(x, y, single = FALSE) .run("pearson", x, y, single = single)
rm_spearman <- function(x, y, single = FALSE) {
  .run("spearman", x, y, scratch = 3 * length(x), single = single)
}
rm_kendall_tau_b <- function(x, y, single = FALSE) .run("kendall_tau_b", x, y, single = single)
rm_kendall_tau_b_merge <- function(x, y, single = FALSE) {
  .run("kendall_tau_b_merge", x, y, scratch = 3 * length(x), single = single)
}
rm_fisher_exact <- function(table, alternative = "two.sided", single = FALSE) {
  .test(.run("fisher_exact", table = .table(table), opt = .choice(alternative, .sides),
             single = single))
}
rm_fisher_conditional_odds_ratio <- function(table, single = FALSE) {
  .run("fisher_conditional_odds_ratio", table = .table(table), single = single)
}
rm_fisher_odds_ratio_interval <- function(table, confidence = 0.95, alternative = "two.sided",
                                          single = FALSE) {
  value <- .run("fisher_odds_ratio_interval", table = .table(table),
                scalar = .one(confidence, "confidence"),
                opt = .choice(alternative, .sides), single = single)
  list(lower = value[1L], upper = value[2L])
}
rm_mann_whitney <- function(x, y, alternative = "two.sided", method = "exact",
                            correct = FALSE, single = FALSE) {
  m <- .choice(method, .methods)
  room <- length(x) + length(y) + if (m == 0L) floor(length(x) * length(y) / 2) + 1 else 0
  .test(.run("mann_whitney", x, y, scratch = room,
             opt = c(.choice(alternative, .sides), m, .flag(correct)), single = single))
}
rm_wilcoxon <- function(x, zero = "wilcox", alternative = "two.sided", method = "exact",
                        correct = FALSE, single = FALSE) {
  m <- .choice(method, .methods)
  n <- length(x)
  room <- n + if (m == 0L) floor(n * (n + 1) / 4) + 1 else 0
  .test(.run("wilcoxon", x, scratch = room,
             opt = c(.choice(zero, c("wilcox", "pratt", "zsplit")),
                     .choice(alternative, .sides), m, .flag(correct)), single = single))
}
rm_mean <- function(x, single = FALSE) .run("mean", x, single = single)
rm_variance <- function(x, unbiased = TRUE, single = FALSE) {
  .run("variance", x, opt = .flag(unbiased), single = single)
}
rm_skewness <- function(x, unbiased = TRUE, single = FALSE) {
  .run("skewness", x, opt = .flag(unbiased), single = single)
}
rm_kurtosis <- function(x, unbiased = TRUE, single = FALSE) {
  .run("kurtosis", x, opt = .flag(unbiased), single = single)
}
rm_weighted_mean <- function(x, weights, single = FALSE) {
  .run("weighted_mean", x, weights, single = single)
}
rm_weighted_variance <- function(x, weights, single = FALSE) {
  .run("weighted_variance", x, weights, single = single)
}
rm_weighted_variance_frequency <- function(x, weights, single = FALSE) {
  .run("weighted_variance_frequency", x, weights, single = single)
}
rm_weighted_variance_reliability <- function(x, weights, single = FALSE) {
  .run("weighted_variance_reliability", x, weights, single = single)
}
rm_sort_values <- function(x, single = FALSE) .run("sort_values", x, single = single)
rm_median <- function(x, single = FALSE) .run("median", x, single = single)
rm_rank <- function(x, ties = "average", single = FALSE) {
  .run("rank", x, opt = .choice(ties, c("average", "min", "max", "dense", "ordinal")),
       single = single)
}
rm_trimmed_mean <- function(x, proportion, single = FALSE) {
  .run("trimmed_mean", x, scalar = .one(proportion, "proportion"), single = single)
}
rm_winsorized_mean <- function(x, proportion, single = FALSE) {
  .run("winsorized_mean", x, scalar = .one(proportion, "proportion"), single = single)
}
rm_hodges_lehmann <- function(x, single = FALSE) {
  n <- length(x)
  .run("hodges_lehmann", x, scratch = n * (n + 1) / 2, single = single)
}
rm_hodges_lehmann_shift <- function(x, y, single = FALSE) {
  .run("hodges_lehmann_shift", x, y, scratch = length(x) * length(y), single = single)
}
rm_quantile <- function(x, p, type = 7, single = FALSE) {
  .run("quantile", x, scalar = .one(p, "p"), opt = .type(type), single = single)
}
rm_quantile_sorted <- function(sorted, p, type = 7, single = FALSE) {
  .run("quantile_sorted", sorted, scalar = .one(p, "p"), opt = .type(type), single = single)
}
rm_iqr <- function(x, type = 7, single = FALSE) {
  .run("iqr", x, opt = .type(type), single = single)
}
rm_weighted_quantile <- function(x, weights, p, single = FALSE) {
  .run("weighted_quantile", x, weights, scalar = .one(p, "p"), single = single)
}
rm_weighted_quantile_sorted <- function(sorted, weights, p, single = FALSE) {
  .run("weighted_quantile_sorted", sorted, weights, scalar = .one(p, "p"), single = single)
}
rm_weighted_median <- function(x, weights, single = FALSE) {
  .run("weighted_median", x, weights, single = single)
}
rm_mad <- function(x, single = FALSE) .run("mad", x, scratch = length(x), single = single)
rm_mad_normal <- function(x, single = FALSE) {
  .run("mad_normal", x, scratch = length(x), single = single)
}
rm_sn <- function(x, single = FALSE) .run("sn", x, scratch = 2 * length(x), single = single)
rm_qn <- function(x, single = FALSE) {
  n <- length(x)
  .run("qn", x, scratch = n * (n - 1) / 2, single = single)
}

# A whole count for a size argument: not negative, at most 2^31 - 1.
.count <- function(value, name) {
  value <- .one(value, name)
  if (!is.finite(value) || value < 0 || value != floor(value) || value > 2147483647) {
    stop(sprintf("%s must be a whole number from 0 to 2147483647", name), call. = FALSE)
  }
  as.integer(value)
}

rm_fit_work_len <- function(n, p) {
  .run("fit_work_len", opt = c(.count(n, "n"), .count(p, "p")))
}
rm_theil_sen_work_len <- function(n) .run("theil_sen_work_len", opt = .count(n, "n"))

.line <- c("slope", "intercept", "slope_se", "intercept_se", "covariance", "r_squared",
           "residual_sd", "t_slope", "p_slope", "df")
rm_linear_fit <- function(x, y, single = FALSE) {
  as.list(setNames(.run("linear_fit", x, y, single = single), .line))
}
rm_linear_fit_weighted <- function(x, y, weights, single = FALSE) {
  as.list(setNames(.run("linear_fit_weighted", x, y, weights, single = single), .line))
}
rm_linear_fit_origin <- function(x, y, single = FALSE) {
  as.list(setNames(.run("linear_fit_origin", x, y, single = single),
                   c("slope", "slope_se", "r_squared", "residual_sd", "t_slope", "p_slope", "df")))
}
rm_linear_band <- function(x, y, at, level = 0.95, single = FALSE) {
  as.list(setNames(.run("linear_band", x, y, scalar = .one(at, "at"),
                        scalar2 = .one(level, "level"), single = single),
                   c("estimate", "conf_lower", "conf_upper", "pred_lower", "pred_upper")))
}
.fit_list <- function(value, m) {
  list(coef = value[seq_len(m)], se = value[m + seq_len(m)], r_squared = value[2L * m + 1L],
       residual_sd = value[2L * m + 2L], df = value[2L * m + 3L])
}
rm_poly_fit <- function(x, y, degree, center = 0, single = FALSE) {
  k <- .count(degree, "degree")
  m <- k + 1L
  value <- .run("poly_fit", x, y, scratch = rm_fit_work_len(length(x), m),
                scalar = .one(center, "center"), opt = k, single = single, cap = 2 * m + 3)
  .fit_list(value, m)
}
rm_multi_fit <- function(design, y, single = FALSE) {
  if (!is.matrix(design)) stop("design must be a matrix", call. = FALSE)
  m <- ncol(design)
  value <- .run("multi_fit", as.vector(t(design)), y,
                scratch = rm_fit_work_len(nrow(design), m), opt = m, single = single,
                cap = 2 * m + 3)
  .fit_list(value, m)
}
rm_theil_sen <- function(x, y, level = 0.95, single = FALSE) {
  as.list(setNames(.run("theil_sen", x, y, scratch = rm_theil_sen_work_len(length(x)),
                        scalar = .one(level, "level"), single = single),
                   c("slope", "intercept", "slope_lower", "slope_upper")))
}

rm_histogram_counts <- function(data, edges, single = FALSE) {
  value <- .run("histogram_counts", data, edges, single = single, cap = length(edges) + 1)
  list(counts = value[-length(value)], inside = value[length(value)])
}
rm_histogram_density <- function(data, edges, single = FALSE) {
  .run("histogram_density", data, edges, single = single, cap = length(edges) + 1)
}
rm_histogram_equal_counts <- function(data, lo, hi, bins, single = FALSE) {
  k <- .count(bins, "bins")
  value <- .run("histogram_equal_counts", data, scalar = .one(lo, "lo"),
                scalar2 = .one(hi, "hi"), opt = k, single = single, cap = k + 1)
  list(counts = value[-length(value)], inside = value[length(value)])
}
rm_histogram_equal_density <- function(data, lo, hi, bins, single = FALSE) {
  k <- .count(bins, "bins")
  .run("histogram_equal_density", data, scalar = .one(lo, "lo"), scalar2 = .one(hi, "hi"),
       opt = k, single = single, cap = k + 1)
}
rm_histogram_weighted <- function(data, weights, edges, single = FALSE) {
  value <- .run("histogram_weighted", data, weights, edges, single = single,
                cap = length(edges) + 1)
  list(sums = value[-length(value)], total = value[length(value)])
}
rm_histogram_weighted_density <- function(data, weights, edges, single = FALSE) {
  .run("histogram_weighted_density", data, weights, edges, single = single,
       cap = length(edges) + 1)
}
rm_bin_width_sturges <- function(data, single = FALSE) {
  .run("bin_width_sturges", data, single = single)
}
rm_bin_width_scott <- function(data, single = FALSE) .run("bin_width_scott", data, single = single)
rm_bin_width_freedman_diaconis <- function(data, single = FALSE) {
  .run("bin_width_freedman_diaconis", data, single = single)
}
rm_bandwidth_scott <- function(data, single = FALSE) .run("bandwidth_scott", data, single = single)
rm_bandwidth_silverman <- function(data, single = FALSE) {
  .run("bandwidth_silverman", data, single = single)
}
rm_kde_gaussian <- function(data, bandwidth, at, single = FALSE) {
  .run("kde_gaussian", data, scalar = .one(bandwidth, "bandwidth"), scalar2 = .one(at, "at"),
       single = single)
}
rm_kde_gaussian_cdf <- function(data, bandwidth, at, single = FALSE) {
  .run("kde_gaussian_cdf", data, scalar = .one(bandwidth, "bandwidth"),
       scalar2 = .one(at, "at"), single = single)
}
.lags <- function(name, data, max_lag, single) {
  k <- .count(max_lag, "max_lag")
  .run(name, data, opt = k, single = single, cap = k + 1)
}
rm_autocovariance_biased <- function(data, max_lag, single = FALSE) {
  .lags("autocovariance_biased", data, max_lag, single)
}
rm_autocovariance_unbiased <- function(data, max_lag, single = FALSE) {
  .lags("autocovariance_unbiased", data, max_lag, single)
}
rm_autocorrelation_biased <- function(data, max_lag, single = FALSE) {
  .lags("autocorrelation_biased", data, max_lag, single)
}
rm_autocorrelation_unbiased <- function(data, max_lag, single = FALSE) {
  .lags("autocorrelation_unbiased", data, max_lag, single)
}
rm_ljung_box <- function(data, max_lag, single = FALSE) {
  .run("ljung_box", data, opt = .count(max_lag, "max_lag"), single = single)
}

# Sample tests and data with limits. A flag is TRUE (measured) or FALSE (limit), or 1 or 0.
.sides_of_limit <- c("right", "left")
.count1 <- function(value, name) {
  value <- .one(value, name)
  if (!is.finite(value) || value < 0 || value != floor(value)) {
    stop(sprintf("%s must be a whole number from 0", name), call. = FALSE)
  }
  as.integer(value)
}
.same <- function(values, flags, name) {
  if (length(values) != length(flags)) {
    stop(sprintf("%s must have one flag per value", name), call. = FALSE)
  }
  .numbers(flags, name)
}
rm_kolmogorov_sf <- function(x, single = FALSE) {
  .run("kolmogorov_sf", scalar = .one(x, "x"), single = single)
}
rm_kuiper_sf <- function(x, single = FALSE) {
  .run("kuiper_sf", scalar = .one(x, "x"), single = single)
}
rm_ks_one_sample_work_len <- function(n) {
  as.numeric(.run("ks_one_sample_work_len", opt = .count1(n, "n")))
}
.exact_room <- rm_ks_one_sample_work_len
rm_kolmogorov_exact_sf <- function(n, d, single = FALSE) {
  .run("kolmogorov_exact_sf", scratch = .exact_room(n), scalar = .one(d, "d"),
       opt = .count1(n, "n"), single = single)
}
rm_anderson_darling_sf <- function(x, copies = 1, single = FALSE) {
  .run("anderson_darling_sf", scalar = .one(x, "x"), opt = .count1(copies, "copies"),
       single = single)
}
rm_anderson_darling_sf_at <- function(x, copies, c, single = FALSE) {
  .run("anderson_darling_sf_at", scalar = .one(x, "x"), scalar2 = .one(c, "c"),
       opt = .count1(copies, "copies"), single = single)
}
rm_kuiper_one_sample <- function(cdf_values, single = FALSE) {
  .test(.run("kuiper_one_sample", cdf_values, single = single))
}
rm_anderson_darling_one_sample <- function(cdf_values, single = FALSE) {
  .test(.run("anderson_darling_one_sample", cdf_values, single = single))
}
rm_ks_one_sample <- function(cdf_values, method = "exact", single = FALSE) {
  m <- .choice(method, .methods)
  .test(.run("ks_one_sample", cdf_values, scratch = .exact_room(length(cdf_values)),
             opt = m, single = single))
}
rm_ks_two_sample <- function(x, y, method = "exact", single = FALSE) {
  .test(.run("ks_two_sample", x, y, scratch = length(x) + 2 * length(y) + 1,
             opt = .choice(method, .methods), single = single))
}
rm_kuiper_two_sample <- function(x, y, single = FALSE) {
  .test(.run("kuiper_two_sample", x, y, scratch = length(x) + length(y), single = single))
}
rm_anderson_darling_k_sample <- function(data, sizes, single = FALSE) {
  value <- .run("anderson_darling_k_sample", data, z = sizes, scratch = 2 * length(data),
                single = single)
  list(statistic = value[1L], mean = value[2L], variance = value[3L], p_value = value[4L])
}
rm_kaplan_meier <- function(values, detected, censoring = "right", single = FALSE) {
  value <- .run("kaplan_meier", values, z = .same(values, detected, "detected"),
                opt = .choice(censoring, .sides_of_limit), cap = 2 * length(values) + 8,
                single = single)
  k <- as.integer(value[1L])
  at <- function(part) value[3L + part * k + seq_len(k)]
  list(values = at(0L), cdf = at(1L), variance = at(2L), below_first = value[2L],
       below_first_variance = value[3L])
}
rm_kaplan_meier_at <- function(t, steps_values, steps_cdf, below_first = 0, single = FALSE) {
  .run("kaplan_meier_at", steps_values, steps_cdf, scalar = .one(t, "t"),
       scalar2 = .one(below_first, "below_first"), single = single)
}
rm_kaplan_meier_quantile <- function(p, steps_values, steps_cdf, below_first = 0,
                                     single = FALSE) {
  .run("kaplan_meier_quantile", steps_values, steps_cdf, scalar = .one(p, "p"),
       scalar2 = .one(below_first, "below_first"), single = single)
}
rm_kaplan_meier_mean <- function(values, detected, censoring = "right", single = FALSE) {
  value <- .run("kaplan_meier_mean", values, z = .same(values, detected, "detected"),
                opt = .choice(censoring, .sides_of_limit), single = single)
  list(mean = value[1L], variance = value[2L], restricted = value[3L] != 0)
}
rm_kaplan_meier_interval <- function(cdf, variance, censoring = "right", level = 0.95,
                                     single = FALSE) {
  value <- .run("kaplan_meier_interval", scalar = .one(cdf, "cdf"),
                scalar2 = .one(variance, "variance"), z = .one(level, "level"),
                opt = .choice(censoring, .sides_of_limit), single = single)
  list(lower = value[1L], upper = value[2L])
}
rm_logrank_test <- function(x, x_detected, y, y_detected, censoring = "right",
                            weight = "logrank", alternative = "two.sided", single = FALSE) {
  flags <- c(.same(x, x_detected, "x_detected"), .same(y, y_detected, "y_detected"))
  value <- .run("logrank_test", x, y, z = flags,
                opt = c(.choice(censoring, .sides_of_limit), .choice(weight, c("logrank", "gehan")),
                        .choice(alternative, .sides)), single = single)
  list(score = value[1L], variance = value[2L], statistic = value[3L], p_value = value[4L])
}
rm_generalized_kendall <- function(x, x_detected, x_censoring, y, y_detected, y_censoring,
                                   alternative = "two.sided", single = FALSE) {
  flags <- c(.same(x, x_detected, "x_detected"), .same(y, y_detected, "y_detected"))
  value <- .run("generalized_kendall", x, y, z = flags,
                opt = c(.choice(x_censoring, .sides_of_limit), .choice(y_censoring, .sides_of_limit),
                        .choice(alternative, .sides)), single = single)
  list(tau = value[1L], score = value[2L], variance = value[3L], statistic = value[4L],
       p_value = value[5L])
}

rm_version <- function() .Call(rm_version_call)
rm_error_kind <- function(code) .Call(rm_kind_call, as.integer(code))
rm_error_kind_name <- function(code) .Call(rm_kind_name_call, as.integer(code))

# t tests, analysis of variance and tests of equal variances.
# Each returns a list of class "htest": statistic, parameter, p.value, conf.int, estimate.

.alts <- c("two.sided", "less", "greater")

.groups <- function(groups) {
  if (!is.list(groups) || length(groups) < 1L) stop("groups must be a list of numeric vectors", call. = FALSE)
  list(values = unlist(lapply(groups, .numbers, "groups"), use.names = FALSE),
       sizes = vapply(groups, length, 1))
}

.htest <- function(statistic, parameter, p.value, method, data.name, conf.int = NULL,
                   estimate = NULL, extra = list()) {
  out <- list(statistic = statistic, parameter = parameter, p.value = p.value)
  if (!is.null(conf.int)) out$conf.int <- conf.int
  if (!is.null(estimate)) out$estimate <- estimate
  out$method <- method
  out$data.name <- data.name
  out <- c(out, extra)
  class(out) <- "htest"
  out
}

.ttest <- function(v, alternative, conf.level, estimate_name, method, data.name) {
  p <- c(v[3L], v[4L], v[5L])[.choice(alternative, .alts) + 1L]
  ci <- c(v[8L], v[9L])
  attr(ci, "conf.level") <- conf.level
  .htest(c(t = v[1L]), c(df = v[2L]), p, method, data.name, ci, setNames(v[6L], estimate_name),
         list(stderr = v[7L], alternative = alternative))
}

rm_t_test_one_sample <- function(x, mu = 0, conf.level = 0.95, alternative = "two.sided",
                                 single = FALSE) {
  v <- .run("t_test_one_sample", x, scalar = mu, scalar2 = conf.level, single = single)
  .ttest(v, alternative, conf.level, "mean of x", "One Sample t-test", deparse1(substitute(x)))
}

rm_t_test_two_sample <- function(x, y, var.equal = FALSE, conf.level = 0.95,
                                 alternative = "two.sided", single = FALSE) {
  v <- .run("t_test_two_sample", x, y, scalar2 = conf.level, opt = if (isTRUE(var.equal)) 0L else 1L,
            single = single)
  .ttest(v, alternative, conf.level, "difference in means",
         if (isTRUE(var.equal)) "Two Sample t-test" else "Welch Two Sample t-test",
         paste(deparse1(substitute(x)), "and", deparse1(substitute(y))))
}

rm_t_test_paired <- function(x, y, conf.level = 0.95, alternative = "two.sided", single = FALSE) {
  v <- .run("t_test_paired", x, y, scalar2 = conf.level, single = single)
  .ttest(v, alternative, conf.level, "mean difference", "Paired t-test",
         paste(deparse1(substitute(x)), "and", deparse1(substitute(y))))
}

rm_t_test_one_sample_from_summary <- function(mean, sd, n, mu = 0, conf.level = 0.95,
                                              alternative = "two.sided", single = FALSE) {
  v <- .run("t_test_one_sample_from_summary", c(.one(mean, "mean"), .one(sd, "sd"), .one(n, "n")),
            scalar = mu, scalar2 = conf.level, single = single)
  .ttest(v, alternative, conf.level, "mean of x", "One Sample t-test from summary numbers",
         "summary numbers")
}

rm_t_test_two_sample_from_summary <- function(mean1, sd1, n1, mean2, sd2, n2, var.equal = FALSE,
                                              conf.level = 0.95, alternative = "two.sided",
                                              single = FALSE) {
  s <- c(.one(mean1, "mean1"), .one(sd1, "sd1"), .one(n1, "n1"),
         .one(mean2, "mean2"), .one(sd2, "sd2"), .one(n2, "n2"))
  v <- .run("t_test_two_sample_from_summary", s, scalar2 = conf.level,
            opt = if (isTRUE(var.equal)) 0L else 1L, single = single)
  .ttest(v, alternative, conf.level, "difference in means",
         if (isTRUE(var.equal)) "Two Sample t-test from summary numbers" else "Welch Two Sample t-test from summary numbers",
         "summary numbers")
}

rm_cohen_d <- function(x, y, single = FALSE) .run("cohen_d", x, y, single = single)

rm_hedges_g <- function(x, y, single = FALSE) .run("hedges_g", x, y, single = single)

.anova <- function(v, method, data.name) {
  .htest(c(F = v[8L]), c("num df" = v[4L], "denom df" = v[5L]), v[9L], method, data.name,
         extra = list(table = c(ss_between = v[1L], ss_within = v[2L], ss_total = v[3L],
                                ms_between = v[6L], ms_within = v[7L], eta_squared = v[10L],
                                omega_squared = v[11L])))
}

rm_anova_one_way <- function(groups, single = FALSE) {
  g <- .groups(groups)
  .anova(.run("anova_one_way", g$values, z = g$sizes, single = single), "One-way analysis of variance",
         deparse1(substitute(groups)))
}

rm_anova_one_way_from_summary <- function(n, mean, sd, single = FALSE) {
  .anova(.run("anova_one_way_from_summary", .numbers(mean, "mean"), .numbers(sd, "sd"),
              z = .numbers(n, "n"), single = single),
         "One-way analysis of variance from summary numbers", "summary numbers")
}

rm_kruskal_wallis <- function(groups, single = FALSE) {
  g <- .groups(groups)
  v <- .run("kruskal_wallis", g$values, z = g$sizes, single = single)
  .htest(c("Kruskal-Wallis chi-squared" = v[1L]), c(df = v[2L]), v[3L],
         "Kruskal-Wallis rank sum test", deparse1(substitute(groups)),
         extra = list(tie.correction = v[4L]))
}

rm_f_test_variances <- function(x, y, alternative = "two.sided", single = FALSE) {
  v <- .run("f_test_variances", x, y, single = single)
  p <- c(v[6L], v[4L], v[5L])[.choice(alternative, .alts) + 1L]
  .htest(c(F = v[1L]), c("num df" = v[2L], "denom df" = v[3L]), p, "F test to compare two variances",
         paste(deparse1(substitute(x)), "and", deparse1(substitute(y))),
         extra = list(alternative = alternative))
}

.levene <- function(v, method, data.name) {
  .htest(c(W = v[1L]), c("num df" = v[2L], "denom df" = v[3L]), v[4L], method, data.name)
}

rm_levene <- function(groups, center = "median", trim = 0.1, single = FALSE) {
  g <- .groups(groups)
  centre <- .choice(center, c("mean", "median", "trimmed"))
  .levene(.run("levene", g$values, z = g$sizes, scalar = trim, opt = centre, single = single),
          paste("Levene's test (centre:", center, ")"), deparse1(substitute(groups)))
}

rm_brown_forsythe <- function(groups, single = FALSE) {
  g <- .groups(groups)
  .levene(.run("brown_forsythe", g$values, z = g$sizes, single = single),
          "Brown-Forsythe test", deparse1(substitute(groups)))
}

rm_bartlett <- function(groups, single = FALSE) {
  g <- .groups(groups)
  v <- .run("bartlett", g$values, z = g$sizes, single = single)
  .htest(c("Bartlett's K-squared" = v[1L]), c(df = v[2L]), v[3L], "Bartlett test of homogeneity of variances",
         deparse1(substitute(groups)))
}

rm_bartlett_from_summary <- function(n, variance, single = FALSE) {
  v <- .run("bartlett_from_summary", .numbers(variance, "variance"), z = .numbers(n, "n"), single = single)
  .htest(c("Bartlett's K-squared" = v[1L]), c(df = v[2L]), v[3L], "Bartlett test of homogeneity of variances",
         "summary numbers")
}

# The limits of the ratio of two means. A limit that does not exist is NA, not a number.
.ratio <- function(value) {
  kinds <- c("bounded", "outside", "at_most", "at_least", "unlimited")
  limit <- function(i) if (is.nan(value[i])) NA_real_ else value[i]
  list(ratio = value[1L], df = value[2L], t_quantile = value[3L], lower = limit(4L),
       upper = limit(5L), up_to = limit(6L), from = limit(7L), kind = kinds[value[8L] + 1L])
}
.variances <- c("pooled", "welch")
rm_ratio_of_means <- function(x, y, variances = "pooled", confidence = 0.95, single = FALSE) {
  .ratio(.run("ratio_of_means", x, y, scalar = .one(confidence, "confidence"),
              opt = .choice(variances, .variances), single = single))
}
rm_ratio_of_means_from_summary <- function(mean1, sd1, n1, mean2, sd2, n2, variances = "pooled",
                                           confidence = 0.95, single = FALSE) {
  .ratio(.run("ratio_of_means_from_summary", c(.one(mean1, "mean1"), .one(sd1, "sd1")),
              c(.one(mean2, "mean2"), .one(sd2, "sd2")), z = c(.one(n1, "n1"), .one(n2, "n2")),
              scalar = .one(confidence, "confidence"), opt = .choice(variances, .variances),
              single = single))
}
rm_ratio_of_means_paired <- function(x, y, confidence = 0.95, single = FALSE) {
  .ratio(.run("ratio_of_means_paired", x, y, scalar = .one(confidence, "confidence"),
              single = single))
}
