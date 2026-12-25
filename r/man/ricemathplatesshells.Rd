\name{ricemathplatesshells}
\alias{ricemathplatesshells}
\alias{plate}
\alias{version}
\alias{error_kind_name}
\alias{circular_uniform}
\alias{annular_uniform}
\alias{annular_inner_load}
\alias{circular_point}
\alias{circular_patch}
\alias{cylinder_edge}
\alias{spherical_dome_weight}
\alias{spherical_dome_snow}
\alias{conical_roof_weight}
\alias{levy_simply_supported}
\alias{levy_clamped}
\alias{sphere_pressure}
\alias{cylinder_pressure}
\alias{cone_pressure}
\alias{ellipsoid_pressure}
\alias{torus_pressure}
\alias{navier_uniform}
\alias{navier_patch}
\alias{navier_point}
\alias{annular_uniform_edges}
\alias{annular_ring}
\alias{levy_edges_uniform}
\alias{levy_edges_hydrostatic}
\alias{levy_edges_point}
\alias{circular_offcentre}
\title{Plate and shell formulas}
\description{
Closed-form results for round plates, rectangular plates, cylinder edges and
shell membranes. Each function returns a named numeric vector. An input that
the C library rejects stops the call with an error of class
\code{ricemath_error}.
}
\usage{
plate(e, h, nu)
version()
error_kind_name(code)
circular_uniform(plate, edge, a, q, r)
annular_uniform(plate, edge, a, b, q, r)
annular_inner_load(plate, edge, a, b, p, r)
circular_point(plate, edge, a, p, r)
circular_patch(plate, edge, a, q, c, r)
cylinder_edge(plate, radius, loads, x)
spherical_dome_weight(g, radius, phi)
spherical_dome_snow(s, radius, phi)
conical_roof_weight(g, alpha, s)
levy_simply_supported(plate, size, q, at, terms)
levy_clamped(plate, size, q, at, terms)
sphere_pressure(p, radius)
cylinder_pressure(p, radius)
cone_pressure(p, alpha, r0)
ellipsoid_pressure(p, a, b, phi)
torus_pressure(p, a, r0, phi)
navier_uniform(plate, size, q, at, terms)
navier_patch(plate, size, q, patch, at, terms)
navier_point(plate, size, p, load, at, terms)
circular_offcentre(plate, edge, a, p, c, at, terms)
}
\arguments{
\item{e, h, nu}{Young's modulus, the thickness and Poisson's ratio of the plate.}
\item{plate}{a plate made by \code{plate(e, h, nu)}.}
\item{edge}{\code{"simply_supported"} or \code{"clamped"}.}
\item{a, b, c, p, q, r, s, g, x, phi, alpha, r0, radius}{numbers, in one system of units.}
\item{loads, size, at, load}{numeric vectors of two numbers.}
\item{patch}{a numeric vector of four numbers.}
\item{terms}{the number of series terms, a whole number.}
\item{code}{an error status code.}
}
\value{
A named numeric vector. \code{version()} gives a text.
}
\examples{
p <- plate(210e9, 0.01, 0.3)
circular_uniform(p, "clamped", 0.5, 1e4, 0)
}
