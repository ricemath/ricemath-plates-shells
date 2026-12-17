# Replays the f64 records of the native fixture results through the public R functions.
# The records come from the cases of the repository fixtures (tests/fixtures/cases.tsv).

fn_names <- c(
  "circular_uniform", "annular_uniform", "annular_inner_load", "circular_point",
  "circular_patch", "cylinder_edge", "spherical_dome_weight", "spherical_dome_snow",
  "conical_roof_weight", "levy_simply_supported", "levy_clamped", "sphere_pressure",
  "cylinder_pressure", "cone_pressure", "ellipsoid_pressure", "torus_pressure",
  "navier_uniform", "navier_patch", "navier_point"
)
# Widths of the arguments in the flat list, per function (3 = a plate).
widths <- list(
  c(3, 1, 1, 1, 1), c(3, 1, 1, 1, 1, 1), c(3, 1, 1, 1, 1, 1), c(3, 1, 1, 1, 1),
  c(3, 1, 1, 1, 1, 1), c(3, 1, 2, 1), c(1, 1, 1), c(1, 1, 1), c(1, 1, 1),
  c(3, 2, 1, 2, 1), c(3, 2, 1, 2, 1), c(1, 1), c(1, 1), c(1, 1, 1), c(1, 1, 1, 1),
  c(1, 1, 1, 1), c(3, 2, 1, 2, 1), c(3, 2, 1, 4, 2, 1), c(3, 2, 1, 2, 2, 1)
)

hex_to_double <- function(hex) {
  vapply(hex, function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(bytes, "double", endian = "big")
  }, numeric(1), USE.NAMES = FALSE)
}

double_to_hex <- function(x) {
  vapply(x, function(v) {
    paste(as.character(writeBin(v, raw(), endian = "big")), collapse = "")
  }, character(1), USE.NAMES = FALSE)
}

results_path <- function() {
  path <- Sys.getenv("RICEMATH_PLATES_SHELLS_RESULTS")
  if (!nzchar(path)) skip("RICEMATH_PLATES_SHELLS_RESULTS is not set")
  path
}

call_record <- function(fields) {
  id <- as.integer(fields[3])
  x <- hex_to_double(strsplit(fields[5], ",", fixed = TRUE)[[1]])
  args <- list()
  for (w in widths[[id + 1L]]) {
    args[[length(args) + 1L]] <- x[seq_len(w)]
    x <- x[-seq_len(w)]
  }
  do.call(get(fn_names[id + 1L], envir = asNamespace("ricemathplatesshells")), args)
}

test_that("every f64 record of the fixtures replays with equal bits, status and field", {
  lines <- readLines(results_path())
  end <- lines[length(lines)]
  expect_match(end, "^END [0-9]+$")
  records <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  expect_equal(length(records), as.integer(sub("END ", "", end)))
  f64 <- Filter(function(f) f[2] == "f64", records)
  expect_gt(length(f64), 1000)
  seen <- character()
  bad <- 0L
  errors <- 0L
  for (fields in f64) {
    seen <- union(seen, fn_names[as.integer(fields[3]) + 1L])
    got <- tryCatch(
      list(values = call_record(fields), status = 0L, field = "-"),
      ricemath_error = function(e) list(values = NULL, status = e$status, field = e$field)
    )
    want <- if (fields[6] == "-") character() else strsplit(fields[6], ",", fixed = TRUE)[[1]]
    ok <- identical(got$status, as.integer(fields[7])) && identical(got$field, fields[8]) &&
      identical(double_to_hex(got$values), want)
    if (got$status != 0L) errors <- errors + 1L
    if (!ok) {
      bad <- bad + 1L
      if (bad <= 5L) message("difference: ", paste(fields[c(4, 7, 8)], collapse = " "))
    }
  }
  expect_equal(bad, 0L)
  expect_gt(errors, 0L)
  expect_setequal(seen, fn_names)
})
