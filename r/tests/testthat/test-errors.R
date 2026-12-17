# Rejected input gives an R error. The process goes on.
kind_of <- function(expr) tryCatch({
  expr
  "no error"
}, ricemath_error = function(e) paste(e$kind, e$field))

test_that("the library rejects input with a classed error", {
  expect_identical(kind_of(rm_mean(double())), "invalid_input data")
  expect_identical(kind_of(rm_mean(c(1, NA))), "invalid_input data")
  expect_identical(kind_of(rm_mean(Inf, single = TRUE)), "invalid_input data")
  expect_identical(kind_of(rm_quantile(1:3, 2)), "invalid_input p")
  expect_identical(kind_of(rm_quantile(1:3, 0.5, type = 10)), "invalid_input kind")
  expect_identical(kind_of(rm_pearson(c(1, 1), c(1, 2))), "no_value ")
  expect_error(rm_median(double()), class = "ricemath_invalid_input")
  expect_identical(rm_mean(c(1, 2, 3)), 2)
})

test_that("wrong argument types and tables are R errors", {
  expect_error(rm_mean("a"), "x must be numeric")
  expect_error(rm_rank(1:3, "none"))
  expect_error(rm_variance(1:3, unbiased = NA), "TRUE or FALSE")
  expect_error(rm_trimmed_mean(1:3, c(0.1, 0.2)), "one number")
  expect_error(rm_fisher_exact(1:4), "2 by 2")
  expect_error(rm_fisher_exact(matrix(c(-1, 1, 1, 1), 2)), "whole counts")
})
