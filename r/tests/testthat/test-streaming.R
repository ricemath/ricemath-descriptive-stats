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
      m2 <- as.double(row[6L])
      if (n > 1) {
        v <- m2 / (n - 1)
        near(m$variance(), v, 1e-12)
        near(m$standard_deviation(), sqrt(v), 1e-12)
        near(m$standard_error(), sqrt(v / n), 1e-12)
      } else {
        expect_error(m$variance(), class = "ricemath_invalid_input")
        expect_error(m$standard_deviation(), class = "ricemath_invalid_input")
        expect_error(m$standard_error(), class = "ricemath_invalid_input")
      }
      if (m2 > 0) {
        # Use the oracle central sums; offset data need the ratio tolerance of the Rust replay.
        tol <- if (abs(xs[1L]) > 1e8) 1e-9 else 1e-12
        g1 <- (as.double(row[7L]) / n) / (m2 / n)^(3 / 2)
        g2 <- (as.double(row[8L]) / n) / (m2 / n)^2 - 3
        near(m$skewness(FALSE), g1, tol, 1)
        near(m$kurtosis(FALSE), g2, tol, 1)
        if (n > 2) {
          near(m$skewness(), sqrt(n * (n - 1)) / (n - 2) * g1, tol, 1)
        } else {
          expect_error(m$skewness(), class = "ricemath_invalid_input")
        }
        if (n > 3) {
          near(m$kurtosis(), (n - 1) / ((n - 2) * (n - 3)) *
                 ((n + 1) * g2 + 6), tol, 1)
        } else {
          expect_error(m$kurtosis(), class = "ricemath_invalid_input")
        }
      } else {
        expect_error(m$skewness(FALSE), class = "ricemath_no_value")
        expect_error(m$kurtosis(FALSE), class = "ricemath_no_value")
      }
    }
  }
})

test_that("weighted, covariance and exponential agree with the exact rows", {
  for (row in stream_rows("weighted")) {
    xs <- stream_list(row[3L])
    ws <- stream_list(row[4L])
    one <- rm_running_weighted()
    expect_identical(one$count(), 0)
    for (i in seq_along(xs)) one$push(xs[i], ws[i])
    k <- length(xs) %/% 2L
    a <- seq_len(k)
    b <- seq_len(length(xs) - k) + k
    left <- rm_running_weighted()$push_array(xs[a], ws[a])
    right <- rm_running_weighted()$push_array(xs[b], ws[b])
    saved <- right$state()
    left$merge(right)
    expect_identical(right$state(), saved)
    for (w in list(one, left)) {
      expect_equal(w$count(), sum(ws > 0))
      near(w$sum_of_weights(), as.double(row[5L]), 1e-13)
      near(w$mean(), as.double(row[6L]), 1e-13)
      near(w$variance(), as.double(row[7L]) / as.double(row[5L]), 1e-12)
    }
  }
  for (row in stream_rows("cov")) {
    xs <- stream_list(row[3L])
    ys <- stream_list(row[4L])
    one <- rm_running_covariance()
    for (i in seq_along(xs)) one$push(xs[i], ys[i])
    k <- length(xs) %/% 2L
    a <- seq_len(k)
    b <- seq_len(length(xs) - k) + k
    left <- rm_running_covariance()$push_array(xs[a], ys[a])
    right <- rm_running_covariance()$push_array(xs[b], ys[b])
    saved <- right$state()
    left$merge(right)
    expect_identical(right$state(), saved)
    for (c1 in list(one, left)) {
      near(c1$slope(), as.double(row[9L]) / as.double(row[7L]), 1e-12, 1)
    }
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
