# Public functions. Each one packs its inputs into one numeric vector and calls the C library.
# The numbers 0 to 18 are the function numbers of src/rm_call.c.

rm_edges <- c(simply_supported = 0, ss = 0, clamped = 1)

rm_error <- function(name, res) {
  kind <- bitwAnd(res$code, 255L)
  kind_name <- if (res$code < 0L) "invalid_input" else .Call(C_rm_kind_name, kind)
  position <- if (res$code < 0L) NA_integer_ else bitwShiftR(res$code, 8L) - 1L
  text <- sprintf("%s: %s (%s, argument %s)", name, res$reason, res$field, position)
  stop(structure(
    class = c("ricemath_error", "error", "condition"),
    list(message = text, call = NULL, name = name, status = res$code, kind = kind_name,
         field = res$field, reason = res$reason, position = position)
  ))
}

rm_run <- function(id, name, x) {
  res <- .Call(C_rm_call, as.integer(id), as.double(x))
  if (res$code != 0L) rm_error(name, res)
  res$values
}

rm_plate <- function(p) {
  if (is.list(p)) p <- unlist(p[c("e", "h", "nu")])
  if (!is.numeric(p) || length(p) != 3L) stop("plate must be made by plate(e, h, nu)", call. = FALSE)
  as.double(p)
}

rm_edge <- function(edge) {
  if (is.character(edge)) {
    if (length(edge) != 1L || !(edge %in% names(rm_edges))) {
      stop("edge must be \"simply_supported\" or \"clamped\"", call. = FALSE)
    }
    return(unname(rm_edges[edge]))
  }
  as.double(edge)
}

#' Make a plate from the Young modulus `e`, the thickness `h` and the Poisson ratio `nu`.
#' The numbers are checked by the first function that uses the plate.
plate <- function(e, h, nu) {
  c(e = as.double(e), h = as.double(h), nu = as.double(nu))
}

version <- function() .Call(C_rm_version)

error_kind_name <- function(code) .Call(C_rm_kind_name, as.integer(code))

circular_uniform <- function(plate, edge, a, q, r) {
  if (rm_any_u(plate, edge, a, q, r)) return(rm_run_u("circular_uniform", edge, plate, list(a = a, q = q, r = r)))
  rm_run(0, "circular_uniform", c(rm_plate(plate), rm_edge(edge), a, q, r))
}
annular_uniform <- function(plate, edge, a, b, q, r) {
  if (rm_any_u(plate, edge, a, b, q, r)) return(rm_run_u("annular_uniform", edge, plate, list(a = a, b = b, q = q, r = r)))
  rm_run(1, "annular_uniform", c(rm_plate(plate), rm_edge(edge), a, b, q, r))
}
annular_inner_load <- function(plate, edge, a, b, p, r) {
  if (rm_any_u(plate, edge, a, b, p, r)) return(rm_run_u("annular_inner_load", edge, plate, list(a = a, b = b, p = p, r = r)))
  rm_run(2, "annular_inner_load", c(rm_plate(plate), rm_edge(edge), a, b, p, r))
}
circular_point <- function(plate, edge, a, p, r) {
  if (rm_any_u(plate, edge, a, p, r)) return(rm_run_u("circular_point", edge, plate, list(a = a, p = p, r = r)))
  rm_run(3, "circular_point", c(rm_plate(plate), rm_edge(edge), a, p, r))
}
circular_patch <- function(plate, edge, a, q, c, r) {
  if (rm_any_u(plate, edge, a, q, c, r)) return(rm_run_u("circular_patch", edge, plate, list(a = a, q = q, c = c, r = r)))
  rm_run(4, "circular_patch", c(rm_plate(plate), rm_edge(edge), a, q, c, r))
}
cylinder_edge <- function(plate, radius, loads, x) {
  rm_run(5, "cylinder_edge", c(rm_plate(plate), radius, loads, x))
}
spherical_dome_weight <- function(g, radius, phi) {
  if (rm_any_u(g, radius, phi)) return(rm_run_u("spherical_dome_weight", NULL, NULL, list(g = g, radius = radius, phi = phi)))
  rm_run(6, "spherical_dome_weight", c(g, radius, phi))
}
spherical_dome_snow <- function(s, radius, phi) {
  if (rm_any_u(s, radius, phi)) return(rm_run_u("spherical_dome_snow", NULL, NULL, list(s = s, radius = radius, phi = phi)))
  rm_run(7, "spherical_dome_snow", c(s, radius, phi))
}
conical_roof_weight <- function(g, alpha, s) {
  if (rm_any_u(g, alpha, s)) return(rm_run_u("conical_roof_weight", NULL, NULL, list(g = g, alpha = alpha, s = s)))
  rm_run(8, "conical_roof_weight", c(g, alpha, s))
}
levy_simply_supported <- function(plate, size, q, at, terms) {
  rm_run(9, "levy_simply_supported", c(rm_plate(plate), size, q, at, terms))
}
levy_clamped <- function(plate, size, q, at, terms) {
  rm_run(10, "levy_clamped", c(rm_plate(plate), size, q, at, terms))
}
sphere_pressure <- function(p, radius) {
  if (rm_any_u(p, radius)) return(rm_run_u("sphere_pressure", NULL, NULL, list(p = p, radius = radius)))
  rm_run(11, "sphere_pressure", c(p, radius))
}
cylinder_pressure <- function(p, radius) {
  if (rm_any_u(p, radius)) return(rm_run_u("cylinder_pressure", NULL, NULL, list(p = p, radius = radius)))
  rm_run(12, "cylinder_pressure", c(p, radius))
}
cone_pressure <- function(p, alpha, r0) {
  if (rm_any_u(p, alpha, r0)) return(rm_run_u("cone_pressure", NULL, NULL, list(p = p, alpha = alpha, r0 = r0)))
  rm_run(13, "cone_pressure", c(p, alpha, r0))
}
ellipsoid_pressure <- function(p, a, b, phi) {
  if (rm_any_u(p, a, b, phi)) return(rm_run_u("ellipsoid_pressure", NULL, NULL, list(p = p, a = a, b = b, phi = phi)))
  rm_run(14, "ellipsoid_pressure", c(p, a, b, phi))
}
torus_pressure <- function(p, a, r0, phi) {
  if (rm_any_u(p, a, r0, phi)) return(rm_run_u("torus_pressure", NULL, NULL, list(p = p, a = a, r0 = r0, phi = phi)))
  rm_run(15, "torus_pressure", c(p, a, r0, phi))
}
navier_uniform <- function(plate, size, q, at, terms) {
  rm_run(16, "navier_uniform", c(rm_plate(plate), size, q, at, terms))
}
navier_patch <- function(plate, size, q, patch, at, terms) {
  rm_run(17, "navier_patch", c(rm_plate(plate), size, q, patch, at, terms))
}
navier_point <- function(plate, size, p, load, at, terms) {
  rm_run(18, "navier_point", c(rm_plate(plate), size, p, load, at, terms))
}
circular_offcentre <- function(plate, edge, a, p, c, at, terms) {
  rm_run(24, "circular_offcentre", c(rm_plate(plate), rm_edge(edge), a, p, c, at, terms))
}

rm_series <- function(which, name, term, max_terms, rel_tol) {
  if (!is.function(term)) stop("term must be a function of the index k, counted from 0", call. = FALSE)
  res <- .Call(C_rm_series, as.integer(which), term, as.double(max_terms), as.double(rel_tol))
  if (nzchar(res$callback)) stop(sprintf("%s: the term function failed: %s", name, trimws(res$callback)), call. = FALSE)
  if (res$code != 0L) rm_error(name, res)
  res$values
}

#' Sum a series with method ST: stop when a term is at most `rel_tol` times the partial sum.
#' `term(k)` gives the k-th term, k counted from 0. Returns c(sum, terms).
series_sum_st <- function(max_terms, rel_tol, term) rm_series(0L, "series_sum_st", term, max_terms, rel_tol)

#' Sum a series with method A2 (Aitken delta-squared). `max_terms` is at least 3. Returns c(sum, terms).
series_sum_aitken <- function(max_terms, rel_tol, term) rm_series(1L, "series_sum_aitken", term, max_terms, rel_tol)
