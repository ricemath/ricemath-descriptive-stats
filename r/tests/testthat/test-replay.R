# Replays every row of the value fixtures in both precisions.
sides <- c("two.sided", "less", "greater")
methods <- c("exact", "asymptotic")
pick <- function(all, code) all[code + 1L]

call_row <- function(f, x, y, a, single) {
  table <- function() matrix(a[1:4], 2, 2, byrow = TRUE)
  switch(f,
    pearson = rm_pearson(x, y, single = single),
    spearman = rm_spearman(x, y, single = single),
    kendall_tau_b = rm_kendall_tau_b(x, y, single = single),
    fisher_exact = rm_fisher_exact(table(), pick(sides, a[5]), single = single),
    mann_whitney = rm_mann_whitney(x, y, pick(sides, a[1]), pick(methods, a[2]),
                                   a[3] == 1, single = single),
    wilcoxon = rm_wilcoxon(x, pick(c("wilcox", "pratt", "zsplit"), a[1]), pick(sides, a[2]),
                           pick(methods, a[3]), a[4] == 1, single = single),
    mean = rm_mean(x, single = single),
    variance = rm_variance(x, a[1] == 1, single = single),
    skewness = rm_skewness(x, a[1] == 1, single = single),
    kurtosis = rm_kurtosis(x, a[1] == 1, single = single),
    weighted_mean = rm_weighted_mean(x, y, single = single),
    weighted_variance = rm_weighted_variance(x, y, single = single),
    sort_values = rm_sort_values(x, single = single),
    median = rm_median(x, single = single),
    rank = rm_rank(x, pick(c("average", "min", "max", "dense", "ordinal"), a[1]),
                   single = single),
    trimmed_mean = rm_trimmed_mean(x, a[1], single = single),
    winsorized_mean = rm_winsorized_mean(x, a[1], single = single),
    hodges_lehmann = rm_hodges_lehmann(x, single = single),
    quantile = rm_quantile(x, a[1], a[2], single = single),
    quantile_sorted = rm_quantile_sorted(x, a[1], a[2], single = single),
    iqr = rm_iqr(x, a[1], single = single),
    mad = rm_mad(x, single = single),
    mad_normal = rm_mad_normal(x, single = single),
    sn = rm_sn(x, single = single),
    qn = rm_qn(x, single = single),
    stop("no R call for ", f))
}

# The failure text of one row, or NULL.
check_row <- function(row, samples, single) {
  parts <- strsplit(row$variant, "/", fixed = TRUE)[[1]]
  field <- if (length(parts) > 1) parts[2] else "-"
  names <- setdiff(strsplit(parts[1], "+", fixed = TRUE)[[1]], "-")
  data <- lapply(1:2, function(i) {
    if (i > length(names) || names[i] == "empty") return(double())
    samples[[names[i]]]
  })
  a <- suppressWarnings(as.double(unlist(row[c("a1", "a2", "a3", "a4", "a5")])))
  out <- tryCatch(call_row(row[["function"]], data[[1]], data[[2]], a, single),
                  ricemath_error = function(e) e)
  at <- paste(row[["function"]], row$variant, paste(a, collapse = " "))
  if (row$error != "-") {
    want <- if (row$error == "NoValue") "no_value" else "invalid_input"
    name <- sub("^InvalidInput:?", "", row$error)
    ok <- inherits(out, "ricemath_error") && out$kind == want &&
      (want == "no_value" || out$field == name)
    return(if (!ok) paste(at, "expected", row$error))
  }
  if (inherits(out, "ricemath_error")) return(paste(at, conditionMessage(out)))
  y <- if (field == "-") out else if (is.list(out)) out[[field]] else out[as.integer(field) + 1L]
  o <- as.double(row$o)
  bound <- as.double(row$k) * (if (single) 2^-23 else 2^-52) * as.double(row$scale)
  if (!isTRUE(abs(y - o) <= bound)) return(sprintf("%s: got %.17g, want %.17g", at, y, o))
  if (row$x != "-") {
    x <- as.double(row$x)
    if (!isTRUE(abs(y - x) <= bound + abs(x - o))) return(sprintf("%s: reference %.17g", at, x))
  }
  NULL
}

replay <- function(file, single) {
  raw <- read_tsv("samples.tsv")
  samples <- split(as.double(raw$value), raw$sample)
  rows <- read_tsv(file)
  expect_gt(nrow(rows), 3000)
  failures <- unlist(lapply(seq_len(nrow(rows)), function(i) {
    check_row(as.list(rows[i, ]), samples, single)
  }))
  expect_identical(head(failures, 20), NULL)
}

test_that("double precision agrees with the fixtures", replay("values.tsv", FALSE))
test_that("single precision agrees with the fixtures", replay("values_f32.tsv", TRUE))
