# Independent expansion tables are read in place, never copied into the package.
expansion_root <- normalizePath(file.path("..", "..", ".."))
expansion_data <- file.path(expansion_root, "tests", "data")

expansion_replay <- function(table) {
  rows <- readLines(file.path(expansion_data, paste0(table, ".tsv")))
  rows <- strsplit(rows[!grepl("^(#|function)", rows)], "\t", fixed = TRUE)
  edges <- c(ss = 0, clamped = 1, guided = 2, free = 3)
  bad <- 0L
  for (f in rows) {
    a <- as.numeric(strsplit(f[4], ",", fixed = TRUE)[[1]])
    p <- plate(a[1], a[2], a[3])
    if (table == "annular_edges") {
      e <- unname(edges[strsplit(f[2], ",", fixed = TRUE)[[1]]])
      args <- list(p, e, a[4], a[5], a[6])
      if (f[1] == "annular_ring") args <- c(args, list(a[7]))
      args <- c(args, list(a[8]))
      name <- f[1]
      index <- as.integer(f[5]) + 1L
      expected <- as.numeric(f[7])
      bound <- as.numeric(f[9]) * 2^-52 * as.numeric(f[8])
    } else {
      edges["free"] <- 2
      e <- unname(edges[f[2:3]])
      q <- if (f[1] == "hydrostatic") a[6:7] else a[6]
      args <- list(p, e, a[4:5], q)
      if (f[1] == "point") args <- c(args, list(a[7:8]))
      args <- c(args, list(as.numeric(f[5:6]), as.integer(f[7])))
      name <- paste0("levy_edges_", f[1])
      index <- as.integer(f[8]) + 1L
      expected <- as.numeric(f[9])
      bound <- 1e-10 * as.numeric(f[10])
    }
    got <- do.call(getExportedValue("ricemathplatesshells", name), args)[index]
    if (!is.finite(got) || abs(got - expected) > bound) bad <- bad + 1L
  }
  expect_gt(length(rows), 100)
  expect_equal(bad, 0L)
}

test_that("Given independent plate rows, calls satisfy the Rust reference bounds", {
  skip_if_not(dir.exists(expansion_data))
  expansion_replay("annular_edges")
  expansion_replay("levy_edges")
})

test_that("Given each load, invalid inputs raise a structured native error", {
  p <- plate(12, 1, 0.3)
  expect_error(annular_uniform_edges(p, c(1,3), -1, .2, 1, .5), class = "ricemath_error")
  expect_error(annular_ring(p, c(1,3), 1, .2, 1, 2, .5), class = "ricemath_error")
  expect_error(levy_edges_uniform(p, c(1,2), c(2,3), 1, c(1,0), 0), class = "ricemath_error")
  expect_error(levy_edges_hydrostatic(p, c(1,2), c(2,3), c(1,2), c(1,0), 0), class = "ricemath_error")
  expect_error(levy_edges_point(p, c(1,2), c(2,3), 1, c(3,0), c(1,0), 1), class = "ricemath_error")
})

test_that("Given the R page calls, their printed outputs match the page", {
  skip_if_not(dir.exists(expansion_data))
  page <- paste(readLines(file.path(expansion_root, "r", "README.md")), collapse = "\n")
  lines <- strsplit(page, "\n", fixed = TRUE)[[1]]
  examples <- grep('^Example: `', lines, value = TRUE)
  expect_length(examples, 5)
  for (line in examples) {
    call <- sub('^Example: `([^`]+)`.*$', '\\1', line)
    output <- sub('.* prints `([^`]+)`.*$', '\\1', line)
    got <- eval(parse(text = call))
    expect_identical(sprintf("%.10f", got), output)
  }
})

test_that("Given malformed pairs and whole-number inputs, calls reject them", {
  p <- plate(12, 1, .3)
  expect_error(annular_uniform_edges(p, 1, 1, .2, 1, .5), "numeric pair")
  expect_error(annular_uniform_edges(p, c(1.5,3), 1, .2, 1, .5), class = "ricemath_error")
  expect_error(levy_edges_uniform(p, c(1,2), c(2,3), 1, c(1,0), -1), class = "ricemath_error")
  expect_error(levy_edges_uniform(p, c(1,2), c(2,3), 1, c(1,0), 2^32), class = "ricemath_error")
})
