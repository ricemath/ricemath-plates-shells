# Edge pairs remain numeric so the C library reports each domain error.
rm_pair <- function(x) {
  if (!is.numeric(x) || length(x) != 2L) stop("expected a numeric pair", call. = FALSE)
  x
}

annular_uniform_edges <- function(plate, edges, a, b, q, r) {
  rm_run(19, "annular_uniform_edges", c(rm_plate(plate), rm_pair(edges), a, b, q, r))
}
annular_ring <- function(plate, edges, a, b, p, c, r) {
  rm_run(20, "annular_ring", c(rm_plate(plate), rm_pair(edges), a, b, p, c, r))
}
levy_edges_uniform <- function(plate, edges, size, q, at, terms) {
  rm_run(21, "levy_edges_uniform", c(rm_plate(plate), rm_pair(edges), rm_pair(size), q,
                                  rm_pair(at), terms))
}
levy_edges_hydrostatic <- function(plate, edges, size, q, at, terms) {
  rm_run(22, "levy_edges_hydrostatic", c(rm_plate(plate), rm_pair(edges), rm_pair(size),
                                      rm_pair(q), rm_pair(at), terms))
}
levy_edges_point <- function(plate, edges, size, p, load_at, at, terms) {
  rm_run(23, "levy_edges_point", c(rm_plate(plate), rm_pair(edges), rm_pair(size), p,
                                rm_pair(load_at), rm_pair(at), terms))
}
