# Numbers with an uncertainty: objects of the S3 class `uncertain`. Plain numbers never reach this file.
# The package knows only the class name and the accessors `nominal` and `std_dev`; it does not import
# the package that defines the class. The result is made with the operators of the caller's objects.

rm_propagated <- c(
  circular_uniform = 0, annular_uniform = 1, annular_inner_load = 2, circular_point = 3,
  circular_patch = 4, spherical_dome_weight = 6, spherical_dome_snow = 7, conical_roof_weight = 8,
  sphere_pressure = 11, cylinder_pressure = 12, cone_pressure = 13, ellipsoid_pressure = 14,
  torus_pressure = 15
)
rm_fields <- list(
  w5 = c("w", "slope", "mr", "mt", "shear"),
  n2 = c("n_meridian", "n_hoop")
)

rm_is_u <- function(x) !is.numeric(x) && inherits(x, "uncertain")

# TRUE when an argument (or a part of a plate list) is an uncertain number.
rm_any_u <- function(...) {
  for (x in list(...)) {
    if (is.numeric(x)) next
    if (rm_is_u(x)) return(TRUE)
    if (is.list(x) && any(vapply(x, rm_is_u, NA))) return(TRUE)
  }
  FALSE
}

rm_accessor <- function(x, name) {
  f <- get0(name, envir = globalenv(), mode = "function", inherits = TRUE)
  if (!is.null(f)) {
    value <- tryCatch(f(x), error = function(e) NULL)
    if (is.numeric(value) && length(value) == 1L) return(as.double(value))
  }
  value <- tryCatch(unclass(x)[[name]], error = function(e) NULL)
  if (is.null(value)) value <- attr(x, name, exact = TRUE)
  if (!is.numeric(value) || length(value) != 1L) {
    stop(sprintf("an uncertain number needs the accessor `%s`", name), call. = FALSE)
  }
  as.double(value)
}
rm_nominal <- function(x) if (rm_is_u(x)) rm_accessor(x, "nominal") else as.double(x)
rm_sd <- function(x) if (rm_is_u(x)) rm_accessor(x, "std_dev") else 0

# The correlation matrix (n x n, row-major) when the type has a function `covariance`, else NULL.
rm_correlation <- function(objects) {
  n <- length(objects)
  sd <- vapply(objects, rm_sd, 0)
  cov <- get0("covariance", envir = globalenv(), mode = "function", inherits = TRUE)
  if (is.null(cov)) return(NULL)
  m <- diag(1, n)
  linked <- FALSE
  for (a in seq_len(n)) for (b in seq_len(n)) {
    if (a < b && rm_is_u(objects[[a]]) && rm_is_u(objects[[b]]) && sd[a] > 0 && sd[b] > 0) {
      rho <- tryCatch(as.double(cov(objects[[a]], objects[[b]])) / (sd[a] * sd[b]), error = function(e) 0)
      if (length(rho) == 1L && is.finite(rho) && rho != 0) {
        m[a, b] <- rho
        m[b, a] <- rho
        linked <- TRUE
      }
    }
  }
  if (linked) as.double(t(m)) else NULL
}

rm_near_limit <- function(name, input) {
  text <- sprintf("%s: input %s is near a limit; the result is valid", name, input)
  warning(structure(class = c("near_limit_warning", "warning", "condition"),
                    list(message = text, call = NULL, input = input)))
}

# Run the _propagate function. `inputs` is a named list in the plain order; `plate` is NULL or a plate.
rm_run_u <- function(name, edge, plate, inputs) {
  names_in <- c(if (!is.null(plate)) c("e", "h", "nu"), names(inputs))
  parts <- list()
  if (!is.null(plate)) {
    if (!is.list(plate)) plate <- as.list(plate)
    parts <- list(plate[["e"]], plate[["h"]], plate[["nu"]])
  }
  objects <- c(parts, unname(inputs))
  for (x in objects) {
    if (is.numeric(x) && length(x) != 1L || !is.numeric(x) && !rm_is_u(x)) {
      stop(sprintf("%s: an uncertain function takes single numbers, not arrays", name), call. = FALSE)
    }
  }
  value <- vapply(objects, rm_nominal, 0)
  sd <- vapply(objects, rm_sd, 0)
  id <- rm_propagated[[name]]
  edge_code <- if (is.null(edge)) 0 else rm_edge(edge)
  res <- .Call(C_rm_propagate, as.integer(id), as.integer(edge_code), value, sd, rm_correlation(objects))
  if (res$code != 0L) rm_error(name, list(code = res$code, field = res$field, reason = res$reason))
  fields <- rm_fields[[if (id <= 4) "w5" else "n2"]]
  n <- length(objects)
  unavailable <- character()
  out <- vector("list", length(fields))
  names(out) <- fields
  for (k in seq_along(fields)) {
    note <- res$note[k]
    kind <- bitwAnd(note, 255L)
    position <- bitwShiftR(note, 8L)
    if (kind == 2L) {
      where <- if (position > 0L) names_in[position] else "an input"
      unavailable[[fields[k]]] <- sprintf("jump across a seam near %s; the output has no valid std_dev", where)
      out[[k]] <- NA_real_
      next
    }
    if (kind == 1L && position > 0L) rm_near_limit(name, names_in[position])
    total <- res$value[k]
    for (i in seq_len(n)) {
      if (rm_is_u(objects[[i]])) {
        total <- total + res$grad[(k - 1L) * n + i] * (objects[[i]] - rm_nominal(objects[[i]]))
      }
    }
    out[[k]] <- total
  }
  structure(c(out, list(unavailable = unavailable)), class = "uncertain_result")
}

#' Print an uncertain result: each field, and the reason for each field that is not available.
print.uncertain_result <- function(x, ...) {
  cat("<uncertain result>\n")
  for (field in setdiff(names(x), "unavailable")) {
    reason <- x$unavailable[field]
    if (!is.na(reason)) {
      cat(sprintf("%s: unavailable (%s)\n", field, reason))
    } else {
      cat(field, ": ", sep = "")
      print(x[[field]])
    }
  }
  invisible(x)
}
