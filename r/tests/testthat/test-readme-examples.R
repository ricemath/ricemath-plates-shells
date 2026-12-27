# Runs the R examples of r/README.md in order in one new environment.
# Installation commands and blocks that only show a call are left out.
# Reason: the page must keep working; a missing page is a failure.

readme_examples <- function() {
  path <- testthat::test_path("..", "..", "README.md")
  if (!file.exists(path)) path <- file.path(Sys.getenv("R_PACKAGE_DIR", ""), "README.md")
  if (!file.exists(path)) stop("r/README.md is missing")
  lines <- readLines(path, warn = FALSE)
  starts <- grep("^```r$", lines)
  blocks <- character(0)
  for (s in starts) {
    end <- which(seq_along(lines) > s & grepl("^```\\s*$", lines))[1]
    if (is.na(end)) stop("unclosed r block in r/README.md at line ", s)
    code <- lines[(s + 1):(end - 1)]
    # Keep only blocks that load the package: full programs, not one-call shows.
    if (any(grepl("^library\\(ricemathplatesshells\\)", code))) {
      blocks <- c(blocks, paste(code, collapse = "\n"))
    }
  }
  blocks
}

test_that("the R page has runnable examples", {
  expect_gt(length(readme_examples()), 0)
})

test_that("every example of the R page runs in order in one new environment", {
  env <- new.env(parent = globalenv())
  for (code in readme_examples()) {
    expect_no_error(
      suppressMessages(eval(parse(text = code, keep.source = FALSE), envir = env))
    )
  }
})
