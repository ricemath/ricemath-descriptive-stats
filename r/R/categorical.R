# Tests of counts, p-value adjustment and the one-record summaries of samples and groups.
# Every function takes single = TRUE to compute in single precision.

.cat_run <- function(name, a = double(), b = double(), s = double(), single = FALSE) {
  out <- .Call(rm_cat, name, .numbers(a, "a"), .numbers(b, "b"), as.double(s), .flag(single) == 1L)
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

# Counts of a table in row-major order, with its size.
.counts <- function(table) {
  if (!is.matrix(table)) stop("table must be a matrix", call. = FALSE)
  list(cells = .numbers(t(table), "table"), dims = dim(table))
}

.categorical <- function(value) {
  list(statistic = value[[1L]], df = value[[2L]], p_value = value[[3L]], min_expected = value[[4L]])
}

.adjust_methods <- c("bonferroni", "sidak", "holm", "holm-sidak", "hochberg", "bh", "by")

rm_chi_square_gof <- function(observed, expected, estimated_parameters = 0, single = FALSE) {
  .categorical(.cat_run("chi_square_gof", observed, expected,
                        s = c(0, 0, .one(estimated_parameters, "estimated_parameters")), single))
}
rm_chi_square_gof_uniform <- function(observed, single = FALSE) {
  .categorical(.cat_run("chi_square_gof_uniform", observed, single = single))
}
rm_chi_square_independence <- function(table, yates = TRUE, single = FALSE) {
  m <- .counts(table)
  .categorical(.cat_run("chi_square_independence", m$cells,
                        s = c(m$dims, .flag(yates)), single = single))
}
rm_g_test_gof <- function(observed, expected, estimated_parameters = 0, single = FALSE) {
  .categorical(.cat_run("g_test_gof", observed, expected,
                        s = c(0, 0, .one(estimated_parameters, "estimated_parameters")), single))
}
rm_g_test_independence <- function(table, single = FALSE) {
  m <- .counts(table)
  .categorical(.cat_run("g_test_independence", m$cells, s = m$dims, single = single))
}
rm_expected_counts <- function(table, single = FALSE) {
  m <- .counts(table)
  matrix(.cat_run("expected_counts", m$cells, s = m$dims, single = single),
         m$dims[1L], m$dims[2L], byrow = TRUE)
}
rm_cramers_v <- function(table, single = FALSE) {
  m <- .counts(table)
  .cat_run("cramers_v", m$cells, s = m$dims, single = single)
}
rm_phi_coefficient <- function(a, b, c, d, single = FALSE) {
  .cat_run("phi_coefficient",
           s = c(.one(a, "a"), .one(b, "b"), .one(c, "c"), .one(d, "d")), single = single)
}
rm_mcnemar <- function(b, c, exact = TRUE, single = FALSE) {
  .test(.cat_run("mcnemar", s = c(.one(b, "b"), .one(c, "c"), .flag(exact)), single = single))
}
rm_p_adjust <- function(p, method = "holm", single = FALSE) {
  .cat_run("p_adjust", p, s = .choice(method, .adjust_methods), single = single)
}
rm_reject <- function(p, alpha = 0.05, method = "holm", single = FALSE) {
  .cat_run("reject", p, s = c(.choice(method, .adjust_methods), .one(alpha, "alpha")),
           single = single) == 1
}
rm_describe_sample <- function(x, confidence = 0.95, single = FALSE) {
  v <- .cat_run("describe_sample", x, s = .one(confidence, "confidence"), single = single)
  list(count = v[[1L]], mean = v[[2L]], variance = v[[3L]], std_dev = v[[4L]],
       std_error = v[[5L]], mean_low = v[[6L]], mean_high = v[[7L]], smallest = v[[8L]],
       q1 = v[[9L]], median = v[[10L]], q3 = v[[11L]], largest = v[[12L]], iqr = v[[13L]],
       skewness = v[[14L]], has_skewness = v[[15L]] == 1, kurtosis = v[[16L]],
       has_kurtosis = v[[17L]] == 1)
}
rm_compare_two_groups <- function(x, y, confidence = 0.95, single = FALSE) {
  v <- .cat_run("compare_two_groups", x, y, s = .one(confidence, "confidence"), single = single)
  list(count_x = v[[1L]], count_y = v[[2L]], mean_x = v[[3L]], mean_y = v[[4L]],
       difference = v[[5L]], t = v[[6L]], df = v[[7L]], p_two_sided = v[[8L]],
       difference_low = v[[9L]], difference_high = v[[10L]], cohen_d = v[[11L]],
       hedges_g = v[[12L]], g_low = v[[13L]], g_high = v[[14L]])
}
rm_compare_paired <- function(before, after, confidence = 0.95, single = FALSE) {
  v <- .cat_run("compare_paired", before, after, s = .one(confidence, "confidence"),
                single = single)
  list(count = v[[1L]], mean_difference = v[[2L]], sd_difference = v[[3L]], t = v[[4L]],
       df = v[[5L]], p_two_sided = v[[6L]], difference_low = v[[7L]],
       difference_high = v[[8L]], effect_dz = v[[9L]], dz_low = v[[10L]], dz_high = v[[11L]])
}
