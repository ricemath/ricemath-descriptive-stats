# The repository folder. The tests replay its fixtures.
repo_root <- function() {
  root <- Sys.getenv("RICEMATH_STATS_ROOT", "../../..")
  if (!file.exists(file.path(root, "tests/fixtures/values.tsv"))) {
    stop("set RICEMATH_STATS_ROOT to the repository folder")
  }
  root
}

read_tsv <- function(name) {
  utils::read.delim(file.path(repo_root(), "tests/fixtures", name), comment.char = "#",
                    colClasses = "character", quote = "", check.names = FALSE)
}
