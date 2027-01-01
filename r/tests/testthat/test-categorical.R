# Replay of tests/data/plain_api.tsv through the counts tests and the one-record functions.
plain_rows <- function(pattern) {
  path <- file.path(repo_root(), "tests/data/plain_api.tsv")
  lines <- readLines(path)
  lines <- lines[grepl(pattern, lines) & !startsWith(lines, "#")]
  strsplit(lines, "\t", fixed = TRUE)
}
number <- "-?[0-9][0-9.]*(e-?[0-9]+)?"
# The numbers of every `&[...]` list of a call text.
lists <- function(text) {
  text <- gsub("_f(32|64)", "", text)
  found <- regmatches(text, gregexpr("&\\[[^]]*\\]", text))[[1L]]
  lapply(found, function(x) as.double(regmatches(x, gregexpr(number, x))[[1L]]))
}
# The value of each `name: number` pair of a result text.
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
# The last arguments of a call, after the lists, as numbers.
tail_numbers <- function(text) {
  rest <- sub("^[^(]*\\(", "", gsub("&\\[[^]]*\\]", "", text))
  as.double(regmatches(rest, gregexpr(number, rest))[[1L]])
}
# The cells of a table in a call text, for example `&[12, 7, 9, 15], 2, 2`.
table_of <- function(text) {
  found <- lists(text)
  cells <- found[[length(found)]]
  dims <- tail_numbers(text)
  matrix(cells, dims[1L], dims[2L], byrow = TRUE)
}

test_that("the counts tests agree with the rows", {
  for (row in plain_rows("^chi_square_independence")) {
    got <- rm_chi_square_independence(table_of(row[1L]), yates = TRUE)
    same_test(got, pairs(row[2L]))
  }
  for (row in plain_rows("^chi_square_gof\\(")) {
    l <- lists(row[1L])
    same_test(rm_chi_square_gof(l[[1L]], l[[2L]], 0), pairs(row[2L]))
  }
  for (row in plain_rows("^chi_square_gof_uniform")) {
    same_test(rm_chi_square_gof_uniform(lists(row[1L])[[1L]]), pairs(row[2L]))
  }
  for (row in plain_rows("^g_test_gof")) {
    l <- lists(row[1L])
    same_test(rm_g_test_gof(l[[1L]], l[[2L]], 0), pairs(row[2L]))
  }
  for (row in plain_rows("^g_test_independence")) {
    same_test(rm_g_test_independence(table_of(row[1L])), pairs(row[2L]))
  }
  for (row in plain_rows("^cramers_v")) {
    same(rm_cramers_v(table_of(row[1L])), as.double(regmatches(row[2L], regexpr(number, row[2L]))))
  }
  for (row in plain_rows("^phi_coefficient")) {
    a <- tail_numbers(sub("::<f64>", "", row[1L]))
    same(rm_phi_coefficient(a[1L], a[2L], a[3L], a[4L]),
         as.double(regmatches(row[2L], regexpr(number, row[2L]))))
  }
  for (row in plain_rows("expected_counts")) {
    want <- as.double(regmatches(row[2L], gregexpr(number, row[2L]))[[1L]])
    got <- as.double(t(rm_expected_counts(table_of(row[1L]))))
    for (i in seq_along(got)) same(got[i], want[i])
  }
  for (row in plain_rows("^mcnemar")) {
    a <- tail_numbers(sub("::<f64>", "", row[1L]))
    same_test(rm_mcnemar(a[1L], a[2L], exact = TRUE), pairs(row[2L]))
  }
})

test_that("p-value adjustment and rejection agree with the rows", {
  for (row in plain_rows("p_adjust\\(")) {
    want <- as.double(regmatches(row[2L], gregexpr(number, row[2L]))[[1L]])
    got <- rm_p_adjust(lists(row[1L])[[2L]], "holm")
    for (i in seq_along(got)) same(got[i], want[i])
  }
  for (row in plain_rows("reject\\(")) {
    p <- lists(row[1L])[[2L]]
    expect_identical(rm_reject(p, 0.05, "bh"), c(TRUE, TRUE, FALSE))
  }
})

test_that("the one-record functions agree with the rows", {
  for (row in plain_rows("^describe_sample")) {
    l <- lists(row[1L])
    same_test(rm_describe_sample(l[[1L]], 0.93), pairs(row[2L]))
  }
  for (row in plain_rows("^compare_two_groups")) {
    l <- lists(row[1L])
    same_test(rm_compare_two_groups(l[[1L]], l[[2L]], 0.93), pairs(row[2L]))
  }
  for (row in plain_rows("^compare_paired")) {
    l <- lists(row[1L])
    same_test(rm_compare_paired(l[[1L]], l[[2L]], 0.93), pairs(row[2L]))
  }
})

test_that("a wrong input is an error of the library", {
  expect_error(rm_chi_square_gof_uniform(c(5)), class = "ricemath_error")
  expect_error(rm_p_adjust(c(0.5, 2)), class = "ricemath_error")
})
