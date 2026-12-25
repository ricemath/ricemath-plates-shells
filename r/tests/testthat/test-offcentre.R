# Given the off-centre reference data, when each row is called, then it agrees at the tolerance of the Rust test.
test_that("circular_offcentre agrees with the reference data", {
  path <- file.path("..", "..", "..", "tests", "data", "circular_offcentre.tsv")
  if (!file.exists(path)) skip("reference data not found")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")]
  rows <- strsplit(lines, "\t", fixed = TRUE)
  rows <- Filter(function(f) f[1] == "circular_offcentre", rows)
  expect_equal(length(rows), 432L)
  bad <- 0L
  for (f in rows) {
    a <- as.numeric(strsplit(f[4], ",", fixed = TRUE)[[1]])
    r <- circular_offcentre(a[1:3], if (f[2] == "clamped") "clamped" else "simply_supported",
                            a[4], a[5], a[6], a[7:8], a[9])
    got <- r[[as.integer(f[5]) + 1L]]
    if (abs(got - as.numeric(f[7])) > as.numeric(f[9]) * .Machine$double.eps * as.numeric(f[8])) bad <- bad + 1L
  }
  expect_equal(bad, 0L)
})

# Given terms 0, when called, then the usual R error of class ricemath_error is raised.
test_that("circular_offcentre rejects terms 0", {
  expect_error(circular_offcentre(c(12, 1, 0.3), "clamped", 1, 1, 0.5, c(0.5, 1), 0), class = "ricemath_error")
})
