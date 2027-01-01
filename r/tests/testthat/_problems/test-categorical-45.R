# Extracted from test-categorical.R:45

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemath", path = "..")
attach(test_env, warn.conflicts = FALSE)

# prequel ----------------------------------------------------------------------
plain_rows <- function(pattern) {
  path <- file.path(repo_root(), "tests/data/plain_api.tsv")
  lines <- readLines(path)
  lines <- lines[grepl(pattern, lines) & !startsWith(lines, "#")]
  strsplit(lines, "\t", fixed = TRUE)
}
number <- "-?[0-9][0-9.]*(e-?[0-9]+)?"
lists <- function(text) {
  found <- regmatches(text, gregexpr("&\\[[^]]*\\]", text))[[1L]]
  lapply(found, function(x) as.double(regmatches(x, gregexpr(number, x))[[1L]]))
}
pairs <- function(text) {
  found <- regmatches(text, gregexpr(paste0("[a-z_0-9]+: ", number), text))[[1L]]
  parts <- strsplit(found, ": ", fixed = TRUE)
  values <- vapply(parts, function(p) as.double(p[2L]), 0)
  names(values) <- vapply(parts, function(p) p[1L], "")
  values
}
same <- function(got, want) expect_lte(abs(got - want), 1e-12 * max(abs(want), 1))
same_test <- function(got, want) {
  for (name in names(want)) same(got[[name]], want[[name]])
}
tail_numbers <- function(text) {
  rest <- sub("^[^(]*\\(", "", gsub("&\\[[^]]*\\]", "", text))
  as.double(regmatches(rest, gregexpr(number, rest))[[1L]])
}
table_of <- function(text) {
  cells <- lists(text)[[1L]]
  dims <- tail_numbers(text)
  matrix(cells, dims[1L], dims[2L], byrow = TRUE)
}

# test -------------------------------------------------------------------------
for (row in plain_rows("^chi_square_independence")) {
    got <- rm_chi_square_independence(table_of(row[1L]), yates = TRUE)
    same_test(got, pairs(row[2L]))
  }
for (row in plain_rows("^chi_square_gof\\(")) {
    l <- lists(row[1L])
    same_test(rm_chi_square_gof(l[[1L]], l[[2L]], 0), pairs(row[2L]))
  }
