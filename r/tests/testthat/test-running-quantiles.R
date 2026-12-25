# Running histogram and quantile sketch over the C library: oracle is the exact quantile and the
# direct bin count of the same values.
quant_data <- function(n) {
  s <- 12345
  out <- numeric(n)
  for (i in seq_len(n)) {
    s <- (s * 69069 + 1) %% 4294967296
    out[i] <- -400 + 999 * ((s + 0.5) / 4294967296) + 1
  }
  out
}
quant_exact <- function(xs, q) {
  sorted <- sort(xs)
  sorted[min(max(ceiling(q * length(xs)), 1), length(xs))]
}
quant_edges <- -400 + 10 * (0:100)
alpha <- 0.01
probs <- c(0.01, 0.5, 0.95, 0.99)

test_that("each language replays the oracle rows", {
  xs <- quant_data(5000)
  sk <- rm_quantile_sketch(alpha, 1e-3, 2000)$push_array(xs)
  for (q in probs) {
    got <- sk$quantile(q)
    want <- quant_exact(xs, q)
    expect_true(got[["bound_holds"]])
    expect_lte(abs(got[["value"]] - want), alpha * abs(want) * (1 + 1e-9))
  }
  h <- rm_running_histogram(quant_edges)$push_array(xs)
  inside <- xs[xs >= quant_edges[1L] & xs < quant_edges[101L]]
  want <- as.double(table(factor(findInterval(inside, quant_edges), levels = 1:100)))
  expect_identical(h$counts(), want)
  b <- h$quantile_bins(0.5)
  expect_lte(b[["lower"]], quant_exact(xs, 0.5))
  expect_gte(b[["upper"]], quant_exact(xs, 0.5))
})

test_that("merge is equal to one pass", {
  xs <- quant_data(3000)
  whole <- rm_quantile_sketch(alpha, 1e-3, 2000)$push_array(xs)
  a <- rm_quantile_sketch(alpha, 1e-3, 2000)$push_array(xs[1:1111])
  a$merge(rm_quantile_sketch(alpha, 1e-3, 2000)$push_array(xs[1112:3000]))
  for (q in seq(0, 1, 0.05)) expect_identical(a$quantile(q), whole$quantile(q))
  hw <- rm_running_histogram(quant_edges)$push_array(xs)
  ha <- rm_running_histogram(quant_edges)$push_array(xs[1:1111])
  ha$merge(rm_running_histogram(quant_edges)$push_array(xs[1112:3000]))
  expect_identical(ha$counts(), hw$counts())
})

test_that("skip forms ignore missing values", {
  xs <- quant_data(1000)
  dirty <- c(xs[1:500], NA, Inf, -Inf, NaN, xs[501:1000])
  sk <- rm_quantile_sketch(alpha, 1e-3, 2000)
  expect_identical(sk$push_array_skipping(dirty), 4)
  clean <- rm_quantile_sketch(alpha, 1e-3, 2000)$push_array(xs)
  for (q in probs) expect_identical(sk$quantile(q), clean$quantile(q))
  h <- rm_running_histogram(quant_edges)
  expect_identical(h$push_array_skipping(dirty), 4)
  expect_identical(h$counts(), rm_running_histogram(quant_edges)$push_array(xs)$counts())
})

test_that("empty and invalid input agree with the C interface", {
  h <- rm_running_histogram(quant_edges)
  expect_identical(h$push_array(numeric(0)), h)
  expect_identical(h$push_array_skipping(numeric(0)), 0)
  expect_error(h$push_array(c(1, NA)), class = "ricemath_invalid_input")
  expect_error(h$quantile_bins(0.5), class = "ricemath_error")
  expect_error(h$quantile_bins(2), class = "ricemath_error")
  expect_error(rm_running_histogram(c(3, 2, 1)), class = "ricemath_invalid_input")
  expect_error(rm_quantile_sketch(2, 1e-3, 100), class = "ricemath_invalid_input")
  expect_error(rm_quantile_sketch(alpha, 1e-3, 0), class = "ricemath_invalid_input")
  expect_error(h$merge(rm_running_histogram(c(0, 1, 2))), class = "ricemath_error")
  sk <- rm_quantile_sketch(alpha, 1e-3, 2000, single = TRUE)$push_array(c(1, 2, 3))
  expect_lte(abs(sk$quantile(0.5)[["value"]] - 2), 0.05)
})
