# Functions without fixture rows: compare with the C library (tests/c_results.c).
x <- c(1, 4, 2, 8, 5, 7)
y <- c(2, 3, 1, 9, 7, 6)
w <- c(1, 2, 1, 3, 1, 2)
sorted <- c(1, 2, 4, 5, 7, 8)
table <- matrix(c(3, 1, 2, 4), 2, 2, byrow = TRUE)

calls <- list(
  pearson_test = function(s) rm_pearson_test(x, y, "less", single = s),
  spearman_test = function(s) rm_spearman_test(x, y, "greater", single = s),
  kendall_tau_b_merge = function(s) rm_kendall_tau_b_merge(x, y, single = s),
  fisher_conditional_odds_ratio = function(s) rm_fisher_conditional_odds_ratio(table, single = s),
  fisher_odds_ratio_interval = function(s) rm_fisher_odds_ratio_interval(table, 0.9, single = s),
  hodges_lehmann_shift = function(s) rm_hodges_lehmann_shift(x, y, single = s),
  weighted_variance_frequency = function(s) rm_weighted_variance_frequency(x, w, single = s),
  weighted_variance_reliability = function(s) rm_weighted_variance_reliability(x, w, single = s),
  weighted_quantile = function(s) rm_weighted_quantile(x, w, 0.3, single = s),
  weighted_quantile_sorted = function(s) rm_weighted_quantile_sorted(sorted, w, 0.7, single = s),
  weighted_median = function(s) rm_weighted_median(x, w, single = s)
)

test_that("results equal the C library results", {
  path <- Sys.getenv("RICEMATH_R_C_RESULTS")
  skip_if(path == "", "RICEMATH_R_C_RESULTS is not set")
  lines <- strsplit(readLines(path), "\t")
  expect_length(lines, 2 * length(calls))
  for (line in lines) {
    got <- unname(unlist(calls[[line[1]]](line[2] == "1")))
    expect_identical(got, as.double(line[-(1:2)]), label = paste(line[1], line[2]))
  }
  # The calls must leave their inputs as they were.
  expect_identical(x, c(1, 4, 2, 8, 5, 7))
})

# The number forms of this language come with their own task.
deferred_number_forms <- function(names, bound) {
  forms <- grepl("_(f32|ratio|i64)$", names)
  plain <- sub("_(f32|ratio|i64)$", "", names)
  forms & plain %in% names & paste0("rm_", plain) %in% bound &
    !paste0("rm_", names) %in% bound
}

test_that("number forms defer only when their plain C and R functions exist", {
  names <- c("mean", "mean_f32", "mean_ratio", "mean_i64", "missing_ratio", "mean_batch", "missing_f32")
  bound <- c("rm_mean", "rm_mean_f32")
  expect_identical(deferred_number_forms(names, bound),
                   c(FALSE, FALSE, TRUE, TRUE, FALSE, FALSE, FALSE))
  expect_identical(deferred_number_forms(names, "rm_mean"),
                   c(FALSE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE))
  expect_false(any(deferred_number_forms(names, character())))
  expect_false(any(deferred_number_forms("mean_ratio", bound)))
})

test_that("every function of the header has an R function", {
  header <- readLines(file.path(repo_root(), "capi/include/ricemath_descriptive_stats.h"))
  found <- regmatches(header, regexpr("rm_stats_[a-z0-9_]+\\(", header))
  names <- unique(sub("^rm_stats_(.*)\\($", "\\1", found))
  declared <- names
  bound <- getNamespaceExports("ricemath")
  names <- names[!deferred_number_forms(names, bound)]
  # The streaming functions are methods of the four constructors, which are exported.
  names <- names[!grepl("^(running_|exponential_moments_)", names)]
  # Count tests and p-value adjustments: the R binding is a later row.
  pending <- c(
    "chi_square_gof", "chi_square_gof_uniform", "chi_square_independence", "cramers_v",
    "expected_counts", "g_test_gof", "g_test_independence", "mcnemar", "p_adjust",
    "phi_coefficient", "reject",
    # It gives a record of several results; the single functions that it joins are in this language.
    "describe_sample", "compare_two_groups", "compare_paired"
  )
  names <- setdiff(names, c(pending, paste0(intersect(pending, declared), "_f32")))
  expect_gt(length(names), 30)
  expect_identical(setdiff(paste0("rm_", names), getNamespaceExports("ricemath")), character())
})

test_that("version and error kinds come from the library", {
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
  expect_identical(rm_error_kind(513L), 1L)
  expect_true(nzchar(rm_error_kind_name(1L)))
})
