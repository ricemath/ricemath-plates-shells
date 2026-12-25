import { call, engine } from "./engine.ts";
import type { Result } from "../../wasm/js/plates-shells.js";

function row(r: Result): number[][] {
  return [Object.values(r)];
}
/**
 * Solid circular plate under a uniform pressure.
 * @customfunction CIRCULAR
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius in length (finite, > 0).
 * @param q Pressure in force per area (finite).
 * @param r Radius of the point in length, in [0, a].
 * @returns One row: w (length), slope (rad), mr and mt (moment per length), shear (force per length).
 */
export function circular(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  q: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.circularUniform(e, h, nu, edge, a, q, r)));
}
/**
 * Annular plate under a uniform pressure.
 * @customfunction ANNULAR
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Outer radius in length (finite, > 0).
 * @param b Inner radius in length (0 < b < a).
 * @param q Pressure in force per area (finite).
 * @param r Radius of the point in length, in [b, a].
 * @returns One row: w (length), slope (rad), mr and mt (moment per length), shear (force per length).
 */
export function annular(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  b: number,
  q: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.annularUniform(e, h, nu, edge, a, b, q, r)));
}
/**
 * Annular plate under a line load on the inner edge.
 * @customfunction ANNULAR_INNER_LOAD
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Outer radius in length (finite, > 0).
 * @param b Inner radius in length (0 < b < a).
 * @param p Line load in force per length (finite).
 * @param r Radius of the point in length, in [b, a].
 * @returns One row: w (length), slope (rad), mr and mt (moment per length), shear (force per length).
 */
export function annular_inner_load(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  b: number,
  p: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.annularInnerLoad(e, h, nu, edge, a, b, p, r)));
}
/**
 * Solid circular plate under a central point force.
 * @customfunction CIRCULAR_LOAD
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius in length (finite, > 0).
 * @param p Point force in force (finite).
 * @param r Radius of the point in length, in [0, a].
 * @returns One row: w (length), slope (rad), mr and mt (moment per length), shear (force per length).
 */
export function circular_load(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  p: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.circularPoint(e, h, nu, edge, a, p, r)));
}
/**
 * Central disk pressure on a circular plate.
 * @customfunction CIRCULAR_PATCH
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius (length), finite > 0.
 * @param q Pressure (force/area), finite.
 * @param c Loaded disk radius (length), in (0, a].
 * @param r Evaluation radius (length), in [0, a].
 * @returns One row: w (length), slope (rad), mr, mt (moment/length), shear (force/length).
 */
export function circular_patch(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  q: number,
  c: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.circularPatch(e, h, nu, edge, a, q, c, r)));
}
/**
 * Long cylinder bending under edge loads.
 * @customfunction CYLINDER_EDGE
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param radius Shell radius (length), finite > 0.
 * @param m0 Edge moment per circumference length, finite.
 * @param q0 Edge force per circumference length, finite.
 * @param x Distance from loaded edge (length), finite >= 0.
 * @returns One row: w (length), slope (rad), mx (moment/length), qx (force/length).
 */
export function cylinder_edge(
  e: number,
  h: number,
  nu: number,
  radius: number,
  m0: number,
  q0: number,
  x: number,
): number[][] {
  return row(call(() => engine().f64.cylinderEdge(e, h, nu, radius, m0, q0, x)));
}
/**
 * Spherical dome membrane forces under shell weight.
 * @customfunction SPHERICAL_DOME_WEIGHT
 * @param g Shell weight (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @param phi Crown angle (rad), finite in [0, pi).
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function spherical_dome_weight(g: number, radius: number, phi: number): number[][] {
  return row(call(() => engine().f64.sphericalDomeWeight(g, radius, phi)));
}
/**
 * Spherical dome membrane forces under snow.
 * @customfunction SPHERICAL_DOME_SNOW
 * @param s Snow load per horizontal area (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @param phi Crown angle (rad), finite in [0, pi/2].
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function spherical_dome_snow(s: number, radius: number, phi: number): number[][] {
  return row(call(() => engine().f64.sphericalDomeSnow(s, radius, phi)));
}
/**
 * Conical roof membrane forces under shell weight.
 * @customfunction CONICAL_ROOF_WEIGHT
 * @param g Shell weight (force/area), finite.
 * @param alpha Apex half angle (rad), finite in [0, pi/2).
 * @param s Distance along generator (length), finite >= 0.
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function conical_roof_weight(g: number, alpha: number, s: number): number[][] {
  return row(call(() => engine().f64.conicalRoofWeight(g, alpha, s)));
}
/**
 * Uniform pressure with all edges simply supported, Levy sum.
 * @customfunction LEVY_SIMPLY_SUPPORTED
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param a X side (length), finite > 0.
 * @param b Y side (length), finite > 0.
 * @param q Pressure (force/area), finite.
 * @param x Evaluation x (length), finite in [0, a].
 * @param y Evaluation y from middle (length), in [-b/2, b/2].
 * @param terms Largest series index, integer in [1, 4294967295].
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function levy_simply_supported(
  e: number,
  h: number,
  nu: number,
  a: number,
  b: number,
  q: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(call(() => engine().f64.levySimplySupported(e, h, nu, a, b, q, x, y, terms)));
}
/**
 * Uniform pressure with the two y edges clamped, Levy sum.
 * @customfunction LEVY_CLAMPED
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param a X side (length), finite > 0.
 * @param b Y side (length), finite > 0.
 * @param q Pressure (force/area), finite.
 * @param x Evaluation x (length), finite in [0, a].
 * @param y Evaluation y from middle (length), in [-b/2, b/2].
 * @param terms Largest series index, integer in [1, 4294967295].
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function levy_clamped(
  e: number,
  h: number,
  nu: number,
  a: number,
  b: number,
  q: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(call(() => engine().f64.levyClamped(e, h, nu, a, b, q, x, y, terms)));
}
/**
 * Spherical shell membrane forces under internal pressure.
 * @customfunction SPHERE_PRESSURE
 * @param p Pressure (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function sphere_pressure(p: number, radius: number): number[][] {
  return row(call(() => engine().f64.spherePressure(p, radius)));
}
/**
 * Closed cylinder membrane forces under internal pressure.
 * @customfunction CYLINDER_PRESSURE
 * @param p Pressure (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function cylinder_pressure(p: number, radius: number): number[][] {
  return row(call(() => engine().f64.cylinderPressure(p, radius)));
}
/**
 * Conical shell membrane forces under internal pressure.
 * @customfunction CONE_PRESSURE
 * @param p Pressure (force/area), finite.
 * @param alpha Apex half angle (rad), finite in [0, pi/2).
 * @param r0 Parallel radius (length), finite > 0.
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function cone_pressure(p: number, alpha: number, r0: number): number[][] {
  return row(call(() => engine().f64.conePressure(p, alpha, r0)));
}
/**
 * Ellipsoid membrane forces under internal pressure.
 * @customfunction ELLIPSOID_PRESSURE
 * @param p Pressure (force/area), finite.
 * @param a Equatorial semi-axis (length), finite > 0.
 * @param b Polar semi-axis (length), finite > 0.
 * @param phi Normal angle (rad), finite in [0, pi].
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function ellipsoid_pressure(p: number, a: number, b: number, phi: number): number[][] {
  return row(call(() => engine().f64.ellipsoidPressure(p, a, b, phi)));
}
/**
 * Torus membrane forces under internal pressure.
 * @customfunction TORUS_PRESSURE
 * @param p Pressure (force/area), finite.
 * @param a Tube radius (length), finite > 0.
 * @param r0 Tube centre radius (length), finite > a.
 * @param phi Normal angle (rad), finite.
 * @returns One row: n_meridian, n_hoop (force/length, tension positive).
 */
export function torus_pressure(p: number, a: number, r0: number, phi: number): number[][] {
  return row(call(() => engine().f64.torusPressure(p, a, r0, phi)));
}
/**
 * Uniform pressure on a simply supported plate, Navier sum.
 * @customfunction NAVIER_UNIFORM
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param a X side (length), finite > 0.
 * @param b Y side (length), finite > 0.
 * @param q Pressure (force/area), finite.
 * @param x Evaluation x (length), finite in [0, a].
 * @param y Evaluation y (length), finite in [0, b].
 * @param terms Largest series index, integer in [1, 4294967295].
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function navier_uniform(
  e: number,
  h: number,
  nu: number,
  a: number,
  b: number,
  q: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(call(() => engine().f64.navierUniform(e, h, nu, a, b, q, x, y, terms)));
}
/**
 * Patch pressure on a simply supported plate, Navier sum.
 * @customfunction NAVIER_PATCH
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param a X side (length), finite > 0.
 * @param b Y side (length), finite > 0.
 * @param q Pressure (force/area), finite.
 * @param xi Load centre x (length), inside the plate.
 * @param eta Load centre y (length), inside the plate.
 * @param u Patch x side (length), > 0; whole patch inside plate.
 * @param v Patch y side (length), > 0; whole patch inside plate.
 * @param x Evaluation x (length), finite in [0, a].
 * @param y Evaluation y (length), finite in [0, b].
 * @param terms Largest series index, integer in [1, 4294967295].
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function navier_patch(
  e: number,
  h: number,
  nu: number,
  a: number,
  b: number,
  q: number,
  xi: number,
  eta: number,
  u: number,
  v: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(call(() => engine().f64.navierPatch(e, h, nu, a, b, q, xi, eta, u, v, x, y, terms)));
}
/**
 * Point force on a simply supported plate, Navier sum.
 * @customfunction NAVIER_POINT
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param a X side (length), finite > 0.
 * @param b Y side (length), finite > 0.
 * @param p Point force (force), finite.
 * @param xi Load centre x (length), inside the plate.
 * @param eta Load centre y (length), inside the plate.
 * @param x Evaluation x (length), finite in [0, a].
 * @param y Evaluation y (length), finite in [0, b].
 * @param terms Largest series index, integer in [1, 4294967295].
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function navier_point(
  e: number,
  h: number,
  nu: number,
  a: number,
  b: number,
  p: number,
  xi: number,
  eta: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(call(() => engine().f64.navierPoint(e, h, nu, a, b, p, xi, eta, x, y, terms)));
}

/**
 * annular uniform edges.
 * @customfunction ANNULAR_UNIFORM_EDGES
 * @param e Young's modulus (force/area), finite and positive.
 * @param h Thickness (length), finite and positive.
 * @param nu Poisson ratio, finite in (-1, 0.5].
 * @param inner Inner edge: 0 supported, 1 clamped, 2 guided, 3 free.
 * @param outer Outer edge: 0 supported, 1 clamped, 2 guided, 3 free.
 * @param a Coordinate or side (length), finite within the plate geometry.
 * @param b Coordinate or side (length), finite within the plate geometry.
 * @param q Uniform pressure (force/area), finite.
 * @param r Coordinate or side (length), finite within the plate geometry.
 * @returns One row: w (length), slope (dimensionless), mr, mt (moment/length), shear (force/length).
 */
export function annular_uniform_edges(
  e: number,
  h: number,
  nu: number,
  inner: number,
  outer: number,
  a: number,
  b: number,
  q: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.annularUniformEdges(e, h, nu, inner, outer, a, b, q, r)));
}

/**
 * annular ring.
 * @customfunction ANNULAR_RING
 * @param e Young's modulus (force/area), finite and positive.
 * @param h Thickness (length), finite and positive.
 * @param nu Poisson ratio, finite in (-1, 0.5].
 * @param inner Inner edge: 0 supported, 1 clamped, 2 guided, 3 free.
 * @param outer Outer edge: 0 supported, 1 clamped, 2 guided, 3 free.
 * @param a Coordinate or side (length), finite within the plate geometry.
 * @param b Coordinate or side (length), finite within the plate geometry.
 * @param p Total applied force (force), finite.
 * @param c Coordinate or side (length), finite within the plate geometry.
 * @param r Coordinate or side (length), finite within the plate geometry.
 * @returns One row: w (length), slope (dimensionless), mr, mt (moment/length), shear (force/length).
 */
export function annular_ring(
  e: number,
  h: number,
  nu: number,
  inner: number,
  outer: number,
  a: number,
  b: number,
  p: number,
  c: number,
  r: number,
): number[][] {
  return row(call(() => engine().f64.annularRing(e, h, nu, inner, outer, a, b, p, c, r)));
}

/**
 * levy edges uniform.
 * @customfunction LEVY_EDGES_UNIFORM
 * @param e Young's modulus (force/area), finite and positive.
 * @param h Thickness (length), finite and positive.
 * @param nu Poisson ratio, finite in (-1, 0.5].
 * @param lower Lower edge: 0 supported, 1 clamped, 2 free.
 * @param upper Upper edge: 0 supported, 1 clamped, 2 free.
 * @param a Coordinate or side (length), finite within the plate geometry.
 * @param b Coordinate or side (length), finite within the plate geometry.
 * @param q Uniform pressure (force/area), finite.
 * @param x Coordinate or side (length), finite within the plate geometry.
 * @param y Coordinate or side (length), finite within the plate geometry.
 * @param terms Positive series limit, integer at most 4294967295.
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function levy_edges_uniform(
  e: number,
  h: number,
  nu: number,
  lower: number,
  upper: number,
  a: number,
  b: number,
  q: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(
    call(() => engine().f64.levyEdgesUniform(e, h, nu, lower, upper, a, b, q, x, y, terms)),
  );
}

/**
 * levy edges hydrostatic.
 * @customfunction LEVY_EDGES_HYDROSTATIC
 * @param e Young's modulus (force/area), finite and positive.
 * @param h Thickness (length), finite and positive.
 * @param nu Poisson ratio, finite in (-1, 0.5].
 * @param lower Lower edge: 0 supported, 1 clamped, 2 free.
 * @param upper Upper edge: 0 supported, 1 clamped, 2 free.
 * @param a Coordinate or side (length), finite within the plate geometry.
 * @param b Coordinate or side (length), finite within the plate geometry.
 * @param qLo Lower-edge pressure (force/area), finite.
 * @param qHi Upper-edge pressure (force/area), finite.
 * @param x Coordinate or side (length), finite within the plate geometry.
 * @param y Coordinate or side (length), finite within the plate geometry.
 * @param terms Positive series limit, integer at most 4294967295.
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function levy_edges_hydrostatic(
  e: number,
  h: number,
  nu: number,
  lower: number,
  upper: number,
  a: number,
  b: number,
  qLo: number,
  qHi: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(
    call(() =>
      engine().f64.levyEdgesHydrostatic(e, h, nu, lower, upper, a, b, qLo, qHi, x, y, terms),
    ),
  );
}

/**
 * levy edges point.
 * @customfunction LEVY_EDGES_POINT
 * @param e Young's modulus (force/area), finite and positive.
 * @param h Thickness (length), finite and positive.
 * @param nu Poisson ratio, finite in (-1, 0.5].
 * @param lower Lower edge: 0 supported, 1 clamped, 2 free.
 * @param upper Upper edge: 0 supported, 1 clamped, 2 free.
 * @param a Coordinate or side (length), finite within the plate geometry.
 * @param b Coordinate or side (length), finite within the plate geometry.
 * @param p Total applied force (force), finite.
 * @param xi Coordinate or side (length), finite within the plate geometry.
 * @param eta Coordinate or side (length), finite within the plate geometry.
 * @param x Coordinate or side (length), finite within the plate geometry.
 * @param y Coordinate or side (length), finite within the plate geometry.
 * @param terms Positive series limit, integer at most 4294967295.
 * @returns One row: w (length), mx, my, mxy (moment/length).
 */
export function levy_edges_point(
  e: number,
  h: number,
  nu: number,
  lower: number,
  upper: number,
  a: number,
  b: number,
  p: number,
  xi: number,
  eta: number,
  x: number,
  y: number,
  terms: number,
): number[][] {
  return row(
    call(() => engine().f64.levyEdgesPoint(e, h, nu, lower, upper, a, b, p, xi, eta, x, y, terms)),
  );
}
/**
 * Solid circular plate under one point force that is not at the centre.
 * @customfunction CIRCULAR_OFFCENTRE
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius in length (finite, > 0).
 * @param p Point force in force (finite).
 * @param c Radius of the force in length, in [0, a).
 * @param r Radius of the result point in length, in (0, a].
 * @param theta Angle of the result point from the line of the force, in radians (finite).
 * @param terms Last harmonic of the series, integer from 1 to 4294967295.
 * @returns One row: w (length), mr, mt and mrt (moment per length).
 */
export function circular_offcentre(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  p: number,
  c: number,
  r: number,
  theta: number,
  terms: number,
): number[][] {
  return row(
    call(() => engine().f64.circularOffcentre(e, h, nu, edge, a, p, c, r, theta, terms)),
  );
}
