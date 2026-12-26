# Replay of the common reference files through the t test, ANOVA and variance test functions.
rows_of <- function(path, skip = 0L) {
  lines <- readLines(file.path(repo_root(), path))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  lapply(strsplit(lines[seq_along(lines) > skip], "\t", fixed = TRUE), identity)
}
vec <- function(text) as.double(strsplit(text, ",", fixed = TRUE)[[1L]])
num <- function(text) if (identical(text, "-")) 0 else as.double(text)
near <- function(got, want, tol, scale = abs(want)) expect_lte(abs(got - want), tol * scale)
glist <- function(text) lapply(strsplit(text, ";", fixed = TRUE)[[1L]], vec)

test_that("t tests agree with the reference rows", {
  rows <- rows_of("tests/data/t_tests.tsv")
  expect_gte(length(rows), 200L)
  for (r in rows) {
    mu0 <- num(r[4L]); conf <- num(r[6L]); equal <- identical(r[5L], "pooled")
    if (r[1L] %in% c("cohen_d", "hedges_g")) {
      f <- if (r[1L] == "cohen_d") rm_cohen_d else rm_hedges_g
      near(f(vec(r[2L]), vec(r[3L])), num(r[7L]), 1e-12)
      next
    }
    got <- switch(r[1L],
      t_test_one_sample = rm_t_test_one_sample(vec(r[2L]), mu0, conf),
      t_test_paired = rm_t_test_paired(vec(r[2L]), vec(r[3L]), conf),
      t_test_two_sample = rm_t_test_two_sample(vec(r[2L]), vec(r[3L]), equal, conf),
      t_test_one_sample_from_summary = {
        s <- vec(r[2L]); rm_t_test_one_sample_from_summary(s[1L], s[2L], s[3L], mu0, conf)
      },
      {
        a <- vec(r[2L]); b <- vec(r[3L])
        rm_t_test_two_sample_from_summary(a[1L], a[2L], a[3L], b[1L], b[2L], b[3L], equal, conf)
      })
    w <- vapply(r[7:15], num, 1)
    scale <- abs(w[6L]) + (w[9L] - w[8L]) / 2
    near(unname(got$statistic), w[1L], 1e-12, max(abs(w[1L]), 1e-3))
    near(unname(got$parameter), w[2L], 1e-12)
    near(got$p.value, w[3L], 1e-10)
    near(unname(got$estimate), w[6L], 1e-10, scale)
    near(got$stderr, w[7L], 1e-10)
    near(got$conf.int[1L], w[8L], 1e-10, scale)
    near(got$conf.int[2L], w[9L], 1e-10, scale)
    expect_s3_class(got, "htest")
  }
})

test_that("ANOVA and Kruskal-Wallis agree with the reference rows", {
  for (r in rows_of("tests/fixtures/anova.tsv", 1L)) {
    w <- vapply(r[-(1:2)], num, 1)
    if (r[1L] == "anova_one_way_from_summary") {
      p <- glist(r[2L])
      got <- rm_anova_one_way_from_summary(p[[1L]], p[[2L]], p[[3L]])
      near(got$table[["ss_between"]], w[1L], 1e-11); near(unname(got$statistic), w[3L], 1e-11)
      near(got$p.value, w[4L], 1e-9)
    } else if (r[1L] == "kruskal_wallis") {
      got <- rm_kruskal_wallis(glist(r[2L]))
      expect_true(unname(got$statistic) == 0 || abs(unname(got$statistic) - w[1L]) <= 1e-11 * abs(w[1L]))
      near(got$tie.correction, w[2L], 1e-11)
      expect_lte(abs(got$p.value - w[3L]), 1e-9 * abs(w[3L]) + 1e-14)
    } else {
      got <- rm_anova_one_way(glist(r[2L]))
      near(got$table[["ss_between"]], w[1L], 1e-11); near(unname(got$statistic), w[3L], 1e-11)
      near(got$p.value, w[4L], 1e-9)
    }
  }
})

test_that("variance tests agree with the reference rows", {
  centres <- c(mean = "mean", median = "median", "trim:1/4" = "trimmed", "trim:1/10" = "trimmed")
  trims <- c(mean = 0, median = 0, "trim:1/4" = 0.25, "trim:1/10" = 0.1)
  for (r in rows_of("tests/fixtures/variance_tests.tsv", 1L)) {
    w <- vapply(r[-(1:3)], num, 1)
    g <- glist(r[3L])
    if (r[1L] == "ftest") {
      got <- rm_f_test_variances(g[[1L]], g[[2L]], "less")
      near(unname(got$statistic), w[1L], 1e-11); near(got$p.value, w[4L], 1e-9)
      near(rm_f_test_variances(g[[1L]], g[[2L]], "greater")$p.value, w[5L], 1e-9)
    } else if (r[1L] == "bartlett") {
      got <- rm_bartlett(g)
      near(unname(got$statistic), w[1L], 1e-11); near(got$p.value, w[4L], 1e-9)
    } else {
      got <- rm_levene(g, centres[[r[2L]]], trims[[r[2L]]])
      near(unname(got$statistic), w[1L], 1e-11); near(got$p.value, w[4L], 1e-9)
      if (centres[[r[2L]]] == "median") {
        expect_equal(rm_brown_forsythe(g)$statistic, got$statistic)
      }
    }
  }
})

test_that("invalid input gives a classed error", {
  expect_error(rm_t_test_one_sample(1), class = "ricemath_invalid_input")
  expect_error(rm_anova_one_way(list(c(1, 2))), class = "ricemath_invalid_input")
  expect_error(rm_bartlett(list(c(1, 2))), class = "ricemath_invalid_input")
})
