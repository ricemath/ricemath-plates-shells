p <- plate(200e9, 0.01, 0.3)

test_that("the library version is a text", {
  expect_match(version(), "^[0-9]+\\.[0-9]+\\.[0-9]+")
})

test_that("input the C library rejects gives an R error and the session goes on", {
  err <- tryCatch(circular_uniform(p, "clamped", -1, 1000, 0), ricemath_error = function(e) e)
  expect_s3_class(err, "ricemath_error")
  expect_equal(err$kind, "invalid_input")
  expect_equal(err$field, "a")
  expect_true(nzchar(err$reason))
  expect_equal(bitwAnd(err$status, 255L), 1L)
  expect_error(sphere_pressure(NaN, 1), class = "ricemath_error")
  expect_error(circular_uniform(plate(-1, 0.01, 0.3), "ss", 1, 1, 0), class = "ricemath_error")
  expect_equal(unname(sphere_pressure(2, 3)[1]), 3)
})

test_that("a bad edge, count or whole number is an error and not a crash", {
  expect_error(circular_uniform(p, "free", 1, 1, 0), "edge")
  expect_error(ricemathplatesshells:::rm_run(0, "circular_uniform", c(1, 2)), "argument count")
  expect_error(circular_uniform(p, "ss", 1, 1), "missing")
  expect_error(navier_uniform(p, c(1, 1), 1, c(0.5, 0.5), 2.5), class = "ricemath_error")
  expect_error(navier_uniform(p, c(1, 1), 1, c(0.5, 0.5), -3), class = "ricemath_error")
  expect_error(circular_uniform(p, 1e30, 1, 1, 0), class = "ricemath_error")
  expect_error(circular_uniform(c(1, 2), "ss", 1, 1, 0), "plate")
})

test_that("a result is a named vector and the edge may be a number", {
  a <- circular_uniform(p, "clamped", 1, 1000, 0.5)
  expect_named(a, c("w", "slope", "mr", "mt", "shear"))
  expect_identical(a, circular_uniform(p, 1, 1, 1000, 0.5))
  expect_named(sphere_pressure(2, 3), c("n_meridian", "n_hoop"))
  expect_named(navier_uniform(p, c(1, 1), 1, c(0.5, 0.5), 5), c("w", "mx", "my", "mxy"))
  expect_named(cylinder_edge(p, 1, c(1, 1), 0.2), c("w", "slope", "mx", "qx"))
})
