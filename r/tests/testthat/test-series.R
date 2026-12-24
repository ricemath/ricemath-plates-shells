# Closed forms are the reference: the tests of tests/convergence.rs use the same ones.
# No fixture file holds a series sum, so none is read.

test_that("series_sum_st sums a geometric series to 2 within the tolerance", {
  r <- series_sum_st(200, 1e-12, function(k) 0.5^k)
  expect_equal(names(r), c("sum", "terms"))
  expect_equal(unname(r["sum"]), 2, tolerance = 1e-11)
  expect_true(r["terms"] >= 30 && r["terms"] <= 200)
})

test_that("series_sum_aitken is exact on a geometric series and quick on Leibniz", {
  g <- series_sum_aitken(50, 1e-12, function(k) 0.5^k)
  expect_equal(unname(g["sum"]), 2, tolerance = 1e-12)
  expect_true(g["terms"] <= 10)
  l <- series_sum_aitken(200, 1e-10, function(k) (-1)^k / (2 * k + 1))
  expect_equal(unname(l["sum"]), pi / 4, tolerance = 1e-8)
})

test_that("series_sum_st on the Basel series is within the tail bound", {
  r <- series_sum_st(100000, 1e-5, function(k) 1 / (k + 1)^2)
  expect_lt(abs(r[["sum"]] - pi^2 / 6), 2 / r[["terms"]])
})

test_that("invalid input is a ricemath_error", {
  e <- tryCatch(series_sum_st(0, 1e-6, function(k) 1), ricemath_error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_error(series_sum_st(10, -1, function(k) 1), class = "ricemath_error")
  expect_error(series_sum_aitken(2, 1e-6, function(k) 1), class = "ricemath_error")
  expect_error(series_sum_st(-1, 1e-6, function(k) 1), class = "ricemath_error")
  expect_error(series_sum_st(10, 1e-6, 5), "function")
})

test_that("a series that does not stop within max_terms is an error", {
  expect_error(series_sum_aitken(10, 1e-12, function(k) 1 / (k + 1)), class = "ricemath_error")
})

test_that("an error in the term does not cross the C call", {
  expect_error(series_sum_st(10, 1e-6, function(k) stop("boom")), "boom")
  expect_error(series_sum_aitken(10, 1e-6, function(k) "x"), "number")
  expect_error(series_sum_st(10, 1e-6, function(k) c(1, 2)), "one number")
  expect_equal(unname(sphere_pressure(2, 3)[1]), 3)
})

test_that("calls nest", {
  r <- series_sum_st(100, 1e-9, function(k) series_sum_aitken(20, 1e-12, function(j) 0.5^j)[["sum"]] * 0.25^k)
  expect_equal(r[["sum"]], 2 * 4 / 3, tolerance = 1e-8)
})
