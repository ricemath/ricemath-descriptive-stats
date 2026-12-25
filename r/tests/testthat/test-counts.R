# Replay of tests/fixtures/categorical.tsv and p_adjust_cases.tsv with the tolerances of the Rust tests.
fixture_lines <- function(name) {
  lines <- readLines(file.path(repo_root(), "tests/fixtures", name))
  lines[!startsWith(lines, "#")]
}
rows_of <- function(name, kind) {
  parts <- strsplit(fixture_lines(name), "\t", fixed = TRUE)
  Filter(function(r) r[1L] == kind, parts)
}
nums <- function(text, sep = ",") as.numeric(strsplit(text, sep, fixed = TRUE)[[1L]])
tab <- function(v) matrix(v[-(1:2)], nrow = v[1L], ncol = v[2L], byrow = TRUE)
stat_ok <- function(got, want) abs(got - want) <= 1e-12 * abs(want) + 1e-300
p_ok <- function(got, want) abs(got - want) <= 1e-10 * abs(want) + 1e-300

test_that("tables match the reference rows", {
  for (r in rows_of("categorical.tsv", "indep")) {
    v <- nums(r[2L])
    got <- rm_chi_square_independence(tab(v[-length(v)]), yates = v[length(v)] == 1)
    expect_true(stat_ok(got$statistic, as.numeric(r[3L])), info = r[2L])
    expect_true(p_ok(got$p_value, as.numeric(r[5L])), info = r[2L])
  }
  for (r in rows_of("categorical.tsv", "gindep")) {
    got <- rm_g_test_independence(tab(nums(r[2L])))
    expect_true(stat_ok(got$statistic, as.numeric(r[3L])), info = r[2L])
    expect_true(p_ok(got$p_value, as.numeric(r[5L])), info = r[2L])
  }
  for (r in rows_of("categorical.tsv", "cramer")) {
    expect_true(stat_ok(rm_cramers_v(tab(nums(r[2L]))), as.numeric(r[3L])), info = r[2L])
  }
  for (r in rows_of("categorical.tsv", "phi")) {
    v <- nums(r[2L])
    expect_true(stat_ok(rm_phi_coefficient(v[1L], v[2L], v[3L], v[4L]), as.numeric(r[3L])),
                info = r[2L])
  }
})

test_that("goodness of fit and McNemar match the reference rows", {
  for (kind in c("gof", "ggof")) {
    f <- if (kind == "gof") rm_chi_square_gof else rm_g_test_gof
    for (r in rows_of("categorical.tsv", kind)) {
      parts <- strsplit(r[2L], ";", fixed = TRUE)[[1L]]
      got <- f(nums(parts[2L]), nums(parts[3L]), as.numeric(parts[1L]))
      expect_true(stat_ok(got$statistic, as.numeric(r[3L])), info = r[2L])
      expect_true(p_ok(got$p_value, as.numeric(r[5L])), info = r[2L])
    }
  }
  for (r in rows_of("categorical.tsv", "mcnemar")) {
    v <- nums(r[2L])
    got <- rm_mcnemar(v[1L], v[2L], exact = v[3L] == 1)
    expect_true(stat_ok(got$statistic, as.numeric(r[3L])), info = r[2L])
    expect_true(p_ok(got$p_value, as.numeric(r[5L])), info = r[2L])
  }
})

test_that("adjusted p-values and rejection sets match the reference", {
  lines <- strsplit(fixture_lines("p_adjust_cases.tsv"), "\t", fixed = TRUE)
  lists <- list()
  checked <- 0L
  for (f in lines) {
    if (f[1L] == "P") {
      lists[[length(lists) + 1L]] <- nums(f[3L], " ")
    } else if (f[1L] == "R" && as.integer(f[2L]) < 40L) {
      p <- lists[[as.integer(f[2L]) + 1L]]
      method <- gsub("_", "-", f[3L], fixed = TRUE)
      want <- strsplit(f[5L], "")[[1L]] == "1"
      expect_identical(rm_reject(p, as.numeric(f[4L]), toupper(method))$flags, want)
      expect_identical(rm_p_adjust(p, method) <= as.numeric(f[4L]), want)
      checked <- checked + 1L
    } else if (f[1L] == "H") {
      got <- rm_p_adjust(c(0.01, 0.04, 0.03, 0.005), gsub("_", "-", f[2L], fixed = TRUE))
      expect_equal(got, nums(f[3L], " "), tolerance = 1e-12)
    }
  }
  expect_gt(checked, 100L)
})

test_that("plain calls give the documented values in both precisions", {
  expect_equal(rm_chi_square_gof_uniform(c(10, 20, 30))$statistic, 10)
  expect_equal(rm_chi_square_gof_uniform(c(10, 20, 30), single = TRUE)$statistic, 10, tolerance = 1e-5)
  expect_equal(rm_expected_counts(matrix(c(10, 20, 30, 40), 2, byrow = TRUE)),
               matrix(c(12, 18, 28, 42), 2, byrow = TRUE))
  expect_equal(rm_p_adjust(c(0.01, 0.04, 0.03, 0.005), "holm"), c(0.03, 0.06, 0.06, 0.02))
  expect_equal(rm_p_adjust(c(0.01, 0.04, 0.03, 0.005), "BH"), rm_p_adjust(c(0.01, 0.04, 0.03, 0.005), "bh"))
})

test_that("invalid input stops with a package error", {
  expect_error(rm_chi_square_independence(matrix(5, 1, 1)), class = "ricemath_invalid_input")
  expect_error(rm_p_adjust(c(0.5, 1.5), "holm"), class = "ricemath_invalid_input")
  expect_error(rm_p_adjust(0.5, "nope"), "method must be one of")
  expect_error(rm_mcnemar(-1, 2), "whole counts")
})

test_that("the page example shows the output", {
  page <- paste(readLines(file.path(repo_root(), "r/README.md")), collapse = "\n")
  shown <- paste(utils::capture.output(print(rm_p_adjust(c(0.01, 0.04, 0.03, 0.005), "holm"))),
                 collapse = "\n")
  expect_identical(shown, "[1] 0.03 0.06 0.06 0.02")
  expect_true(grepl(shown, page, fixed = TRUE))
})
