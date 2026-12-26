# Replay of tests/data/ratio.tsv: the kind and the limits of the ratio of two sample means.
numbers <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1L]])

test_that("the ratio of means agrees with the oracle rows", {
  rows <- utils::read.delim(file.path(repo_root(), "tests/data/ratio.tsv"), comment.char = "#",
                            header = FALSE, colClasses = "character", quote = "")
  expect_gt(nrow(rows), 100L)
  for (i in seq_len(nrow(rows))) {
    f <- unlist(rows[i, ], use.names = FALSE)
    variances <- if (f[4L] == "welch") "welch" else "pooled"
    confidence <- as.numeric(f[5L])
    got <- if (f[1L] == "ratio_of_means_from_summary") {
      a <- numbers(f[2L])
      b <- numbers(f[3L])
      rm_ratio_of_means_from_summary(a[1L], a[2L], a[3L], b[1L], b[2L], b[3L], variances, confidence)
    } else if (f[1L] == "ratio_of_means_paired") {
      rm_ratio_of_means_paired(numbers(f[2L]), numbers(f[3L]), confidence)
    } else {
      rm_ratio_of_means(numbers(f[2L]), numbers(f[3L]), variances, confidence)
    }
    expect_identical(got$kind, f[6L])
    if (f[6L] == "unlimited") {
      expect_true(all(is.na(c(got$lower, got$upper, got$up_to, got$from))))
      next
    }
    first <- as.numeric(f[10L])
    second <- as.numeric(f[11L])
    scale <- max(abs(first), abs(second), abs(as.numeric(f[7L])))
    pair <- if (f[6L] == "bounded") c(got$lower, got$upper) else c(got$up_to, got$from)
    absent <- if (f[6L] == "bounded") c(got$up_to, got$from) else c(got$lower, got$upper)
    expect_true(all(is.na(absent)))
    expect_lte(abs(pair[1L] - first), 1e-9 * scale)
    expect_lte(abs(pair[2L] - second), 1e-9 * scale)
  }
})

test_that("a limit that does not exist is NA and not a number", {
  got <- rm_ratio_of_means_paired(c(0.1, -0.2, 0.15, -0.1), c(0.2, 0.1, -0.3, 0.05))
  expect_true(is.na(got$lower) && is.na(got$upper))
  expect_identical(typeof(got$lower), "double")
})
