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

rm_version <- function() .Call(rm_version_call)
rm_error_kind <- function(code) .Call(rm_kind_call, as.integer(code))
rm_error_kind_name <- function(code) .Call(rm_kind_name_call, as.integer(code))

# Count tests and p-value adjustments. A table is a matrix of whole counts; C gets it row by row.
.adjust_methods <- c("bonferroni", "sidak", "holm", "holm-sidak", "hochberg", "bh", "by")

.method <- function(method) {
  if (!is.character(method) || length(method) != 1L || is.na(method)) {
    stop("method must be one name", call. = FALSE)
  }
  code <- match(gsub("_", "-", tolower(method), fixed = TRUE), .adjust_methods)
  if (is.na(code)) {
    stop(sprintf("method must be one of: %s", paste(.adjust_methods, collapse = ", ")), call. = FALSE)
  }
  code - 1L
}

.counts <- function(value, name) {
  value <- .numbers(value, name)
  if (any(!is.finite(value) | value < 0 | value != floor(value) | value > 2^53)) {
    stop(sprintf("%s must hold whole counts from 0 to 2^53", name), call. = FALSE)
  }
  value
}

.matrix <- function(table) {
  if (!is.matrix(table)) stop("table must be a matrix", call. = FALSE)
  list(cells = .counts(t(table), "table"), dim = dim(table))
}

.counts_run <- function(name, counts = double(), reals = double(), codes = integer(), alpha = 0,
                        single = FALSE) {
  out <- .Call(rm_counts_call, name, counts, as.double(reals), as.integer(codes),
               as.double(alpha), .flag(single) == 1L)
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

.categorical <- function(v) {
  list(statistic = v[1L], df = v[2L], p_value = v[3L], min_expected = v[4L])
}

rm_chi_square_gof <- function(observed, expected, estimated_parameters = 0, single = FALSE) {
  .categorical(.counts_run("chi_square_gof", .counts(observed, "observed"),
                           .numbers(expected, "expected"), .counts(estimated_parameters, "estimated_parameters"),
                           single = single))
}

rm_chi_square_gof_uniform <- function(observed, single = FALSE) {
  .categorical(.counts_run("chi_square_gof_uniform", .counts(observed, "observed"), single = single))
}

rm_chi_square_independence <- function(table, yates = FALSE, single = FALSE) {
  m <- .matrix(table)
  .categorical(.counts_run("chi_square_independence", m$cells, codes = c(m$dim, .flag(yates)),
                           single = single))
}

rm_g_test_gof <- function(observed, expected, estimated_parameters = 0, single = FALSE) {
  .categorical(.counts_run("g_test_gof", .counts(observed, "observed"),
                           .numbers(expected, "expected"), .counts(estimated_parameters, "estimated_parameters"),
                           single = single))
}

rm_g_test_independence <- function(table, single = FALSE) {
  m <- .matrix(table)
  .categorical(.counts_run("g_test_independence", m$cells, codes = m$dim, single = single))
}

rm_expected_counts <- function(table, single = FALSE) {
  m <- .matrix(table)
  matrix(.counts_run("expected_counts", m$cells, codes = m$dim, single = single),
         nrow = m$dim[1L], byrow = TRUE)
}

rm_cramers_v <- function(table, single = FALSE) {
  m <- .matrix(table)
  .counts_run("cramers_v", m$cells, codes = m$dim, single = single)
}

rm_phi_coefficient <- function(a, b, c, d, single = FALSE) {
  .counts_run("phi_coefficient", .counts(c(a, b, c, d), "counts"), single = single)
}

rm_mcnemar <- function(b, c, exact = FALSE, single = FALSE) {
  .test(.counts_run("mcnemar", .counts(c(b, c), "counts"), codes = .flag(exact), single = single))
}

rm_p_adjust <- function(p, method = "holm", single = FALSE) {
  .counts_run("p_adjust", reals = .numbers(p, "p"), codes = .method(method), single = single)
}

rm_reject <- function(p, alpha = 0.05, method = "holm", single = FALSE) {
  v <- .counts_run("reject", reals = .numbers(p, "p"), codes = .method(method),
                   alpha = .one(alpha, "alpha"), single = single)
  list(count = v[1L], flags = v[-1L] == 1)
}
