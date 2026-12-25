# Replay of tests/data/streaming.tsv through the running statistics objects.
stream_rows <- function(kind) {
  lines <- readLines(file.path(repo_root(), "tests/data/streaming.tsv"))
  lines <- lines[startsWith(lines, paste0(kind, "\t"))]
  strsplit(lines, "\t", fixed = TRUE)
}
stream_list <- function(text) as.double(strsplit(text, ",", fixed = TRUE)[[1L]])
near <- function(got, want, tol, floor = 0) {
  expect_lte(abs(got - want), tol * max(abs(want), floor))
}

test_that("moments agree with the exact rows, pushed one by one and merged", {
  for (row in stream_rows("moments")) {
    xs <- stream_list(row[3L])
    n <- as.double(row[4L])
    one <- rm_running_moments()
    for (x in xs) one$push(x)
    half <- length(xs) %/% 2L
    left <- rm_running_moments()$push_array(xs[seq_len(half)])
    right <- rm_running_moments()$push_array(xs[seq_len(length(xs) - half) + half])
    left$merge(right)
    for (m in list(one, left)) {
      expect_identical(m$count(), n)
      near(m$mean(), as.double(row[5L]), 1e-12)
      near(m$variance_population(), as.double(row[6L]) / n, 1e-12)
      expect_identical(m$min(), as.double(row[9L]))
      expect_identical(m$max(), as.double(row[10L]))
    }
  }
})

test_that("weighted, covariance and exponential agree with the exact rows", {
  for (row in stream_rows("weighted")) {
    w <- rm_running_weighted()$push_array(stream_list(row[3L]), stream_list(row[4L]))
    near(w$sum_of_weights(), as.double(row[5L]), 1e-13)
    near(w$mean(), as.double(row[6L]), 1e-13)
  }
  for (row in stream_rows("cov")) {
    c1 <- rm_running_covariance()$push_array(stream_list(row[3L]), stream_list(row[4L]))
    near(c1$slope(), as.double(row[9L]) / as.double(row[7L]), 1e-12, 1)
  }
  for (row in stream_rows("ewm")) {
    e <- rm_exponential_moments(as.double(row[3L]))$push_array(stream_list(row[4L]))
    near(e$mean(), as.double(row[5L]), 1e-13, 1)
  }
  expect_equal(rm_running_moments(single = TRUE)$push_array(c(1, 2, 3, 4))$mean(), 2.5)
})

test_that("invalid input is a classed R error", {
  m <- rm_running_moments()
  expect_error(m$push(NaN), class = "ricemath_invalid_input")
  expect_error(m$mean(), class = "ricemath_invalid_input")
  expect_error(rm_exponential_moments(0), class = "ricemath_invalid_input")
})
