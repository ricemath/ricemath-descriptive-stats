# Replays tests/fixtures/ecdf_tests.tsv and censored.tsv with the tolerances of the Rust tests.
frac <- function(text) {
  part <- as.numeric(strsplit(text, "/", fixed = TRUE)[[1L]])
  if (length(part) == 2L) part[1L] / part[2L] else part
}
close <- function(got, want, tol) {
  expect_true(abs(got - want) <= tol * (1 + abs(want)), info = paste(got, want))
}
data_of <- function(text) {
  pairs <- strsplit(strsplit(text, ",", fixed = TRUE)[[1L]], ":", fixed = TRUE)
  list(values = sapply(pairs, function(p) as.numeric(p[1L])),
       flags = sapply(pairs, function(p) as.numeric(p[2L])))
}
side <- function(name) if (startsWith(name, "left")) "left" else "right"

test_that("exact law and limit law agree with the reference rows", {
  rows <- read_tsv("ecdf_tests.tsv")
  for (i in which(rows$kind == "ks_volume")) {
    close(1 - rm_kolmogorov_exact_sf(as.integer(rows$param[i]), frac(rows$x[i])),
          as.numeric(rows$value[i]), 1e-12)
  }
  for (i in which(rows$kind == "ad_sf")) {
    x <- as.numeric(rows$x[i])
    close(rm_anderson_darling_sf(x, as.integer(rows$param[i])), as.numeric(rows$value[i]), 1e-8)
    close(rm_anderson_darling_sf_at(x, as.integer(rows$param[i]), 0.5),
          as.numeric(rows$value[i]), 1e-8)
  }
})

test_that("data with limits agree with the reference rows", {
  rows <- read_tsv("censored.tsv")
  for (i in which(rows$kind == "iv")) {
    parts <- strsplit(rows$options[i], "|", fixed = TRUE)[[1L]]
    got <- rm_kaplan_meier_interval(as.numeric(rows$data1[i]), as.numeric(rows$data2[i]),
                                    side(parts[1L]), as.numeric(parts[2L]))
    close(if (rows$field[i] == "low") got$lower else got$upper, as.numeric(rows$value[i]), 1e-12)
  }
  km <- rows[rows$kind == "km", ]
  for (key in unique(paste(km$case, km$options))) {
    g <- km[paste(km$case, km$options) == key, ]
    want <- function(name) as.numeric(g$value[g$field == name])
    d <- data_of(g$data1[1L])
    fit <- rm_kaplan_meier(d$values, d$flags, side(g$options[1L]))
    for (k in seq_along(fit$values)) {
      close(fit$values[k], want(sprintf("value[%d]", k - 1L)), 1e-13)
      close(fit$cdf[k], want(sprintf("cdf[%d]", k - 1L)), 1e-13)
      close(fit$variance[k], want(sprintf("var[%d]", k - 1L)), 1e-13)
    }
    close(fit$below_first, want("below"), 1e-13)
    m <- rm_kaplan_meier_mean(d$values, d$flags, side(g$options[1L]))
    close(m$mean, want("mean"), 1e-13)
    close(m$variance, want("mean_var"), 1e-13)
  }
  lr <- rows[rows$kind == "lr", ]
  for (key in unique(paste(lr$case, lr$options))) {
    g <- lr[paste(lr$case, lr$options) == key, ]
    want <- function(name) as.numeric(g$value[g$field == name])
    x <- data_of(g$data1[1L])
    y <- data_of(g$data2[1L])
    weight <- if (endsWith(g$options[1L], "gehan")) "gehan" else "logrank"
    got <- rm_logrank_test(x$values, x$flags, y$values, y$flags, side(g$options[1L]), weight)
    close(got$score, want("score"), 1e-13)
    close(got$variance, want("variance"), 1e-13)
    close(got$statistic, want("statistic"), 1e-13)
    close(got$p_value, want("p_two"), 1e-12)
  }
  gk <- rows[rows$kind == "gk", ]
  for (key in unique(gk$case)) {
    g <- gk[gk$case == key, ]
    want <- function(name) as.numeric(g$value[g$field == name])
    x <- data_of(g$data1[1L])
    y <- data_of(g$data2[1L])
    parts <- strsplit(g$options[1L], "|", fixed = TRUE)[[1L]]
    got <- rm_generalized_kendall(x$values, x$flags, parts[1L], y$values, y$flags, parts[2L])
    close(got$tau, want("tau"), 1e-13)
    close(got$score, want("score"), 1e-13)
    close(got$variance, want("variance"), 1e-13)
    close(got$p_value, want("p_two"), 1e-12)
  }
})

test_that("each sample test runs in both precisions", {
  a <- c(1, 2, 2.5)
  b <- c(3, 4, 0.5, 2.2)
  cdf <- c(0.1, 0.4, 0.8, 0.95)
  expect_true(rm_ks_two_sample(a, b, "asymptotic")$p_value > 0)
  expect_true(rm_ks_two_sample(a, b, "exact", single = TRUE)$p_value > 0)
  expect_true(rm_kuiper_two_sample(a, b)$statistic > 0)
  expect_true(rm_kuiper_one_sample(cdf)$statistic > 0)
  expect_true(rm_anderson_darling_one_sample(cdf)$p_value > 0)
  expect_true(rm_ks_one_sample(cdf)$statistic > 0)
  expect_true(rm_anderson_darling_k_sample(c(1, 2, 3.5, 4, 5, 0.2, 6), c(3, 4))$variance > 0)
  expect_true(rm_kolmogorov_sf(1) > 0)
  expect_true(rm_kuiper_sf(1, single = TRUE) > 0)
  expect_equal(rm_kaplan_meier_at(1.5, c(1, 2), c(0.2, 0.5), 0), 0.2)
  expect_true(rm_kaplan_meier_quantile(0.3, c(1, 2), c(0.2, 0.5), 0) > 0)
})

test_that("an invalid input gives an error", {
  expect_error(rm_kolmogorov_sf(-1), class = "ricemath_invalid_input")
  expect_error(rm_ks_two_sample(numeric(), c(1, 2)), class = "ricemath_invalid_input")
  expect_error(rm_logrank_test(c(1, 2), c(1, 2), c(3, 4), c(1, 1)), NA)
  expect_error(rm_logrank_test(c(1, 2), c(2, 1), c(3, 4), c(1, 1)), class = "ricemath_invalid_input")
  expect_error(rm_kaplan_meier(c(1, 2), 1), "one flag")
})
