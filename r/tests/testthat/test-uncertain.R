# A small test class with the same attributes and operators as a class `uncertain`: a value, the
# standard deviation, and the coefficient of each independent source (so that x - x is exactly 0).
mk <- function(nominal, std_dev, coef = std_dev) {
  structure(list(nominal = nominal, std_dev = std_dev, coef = coef), class = "uncertain")
}
nominal <- function(x) x$nominal
std_dev <- function(x) x$std_dev
Ops.uncertain <- function(e1, e2) {
  a <- if (inherits(e1, "uncertain")) e1 else mk(e1, 0, 0)
  b <- if (inherits(e2, "uncertain")) e2 else mk(e2, 0, 0)
  op <- .Generic
  value <- get(op)(a$nominal, b$nominal)
  coef <- switch(op,
    "+" = a$coef + b$coef,
    "-" = a$coef - b$coef,
    "*" = a$coef * b$nominal + b$coef * a$nominal,
    stop("operator not supported")
  )
  mk(value, abs(coef), coef)
}

registerS3method("Ops", "uncertain", Ops.uncertain)

p <- plate(200e9, 0.01, 0.3)

test_that("plain calls give the same result and need no uncertain class", {
  expect_named(circular_uniform(p, "clamped", 1, 1000, 0.5), c("w", "slope", "mr", "mt", "shear"))
  expect_false(is.list(circular_uniform(p, "clamped", 1, 1000, 0.5)))
})

test_that("an uncertain input gives the plain value and a std_dev", {
  plain <- circular_uniform(p, "clamped", 1, 1000, 0.5)
  res <- circular_uniform(p, "clamped", 1, mk(1000, 10), 0.5)
  expect_s3_class(res, "uncertain_result")
  expect_identical(res$w$nominal, unname(plain[["w"]]))
  expect_gt(res$w$std_dev, 0)
})

test_that("the same input in two calls keeps the correlation", {
  q <- mk(1000, 10)
  d <- circular_uniform(p, "clamped", 1, q, 0.5)$w - circular_uniform(p, "clamped", 1, q, 0.5)$w
  expect_equal(d$std_dev, 0)
})

test_that("a bad std_dev or input is an error that names the input", {
  expect_error(circular_uniform(p, "clamped", 1, mk(1000, -1), 0.5), class = "ricemath_error")
  expect_error(circular_uniform(p, "clamped", mk(-1, 0.1), 1000, 0.5), class = "ricemath_error")
  expect_error(sphere_pressure(mk(2, 0.1), c(1, 2)), "single numbers")
})
