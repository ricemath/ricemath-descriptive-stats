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

.run <- function(name, x = double(), y = double(), scratch = 0, scalar = 0,
                 opt = integer(), table = double(), single = FALSE) {
  out <- .Call(rm_call, name, .numbers(x, "x"), .numbers(y, "y"), as.double(scratch),
               as.double(scalar), as.integer(opt), table, .flag(single) == 1L)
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
# Scratch room for the scale estimates; the largest need of the four.
.scale <- function(name, x, single) .run(name, x, scratch = 4 * length(x), single = single)
rm_mad <- function(x, single = FALSE) .scale("mad", x, single)
rm_mad_normal <- function(x, single = FALSE) .scale("mad_normal", x, single)
rm_sn <- function(x, single = FALSE) .scale("sn", x, single)
rm_qn <- function(x, single = FALSE) .scale("qn", x, single)

rm_version <- function() .Call(rm_version_call)
rm_error_kind <- function(code) .Call(rm_kind_call, as.integer(code))
rm_error_kind_name <- function(code) .Call(rm_kind_name_call, as.integer(code))
