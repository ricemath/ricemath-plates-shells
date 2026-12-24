import { call, engine } from "./engine.ts";
import type { UncertainMembrane, UncertainRound } from "../../wasm/js/plates-shells.js";

// Each function below is the plain function of functions.ts with the suffix _U: the inputs in the
// same order, then one standard deviation for each input except the discrete input edge.
type Answer = UncertainRound | UncertainMembrane;

// An empty or text cell counts as a standard deviation of 0.
function spread(s: number): number {
  return typeof s === "number" ? s : 0;
}

// One row for each output: value, std_dev, note. An unavailable output has #N/A in the first two
// cells and the reason in the note cell; the near_limit warnings are the note text of the others.
function table(r: Answer): (number | string)[][] {
  const note = r.warnings.join("; ");
  const rows: (number | string)[][] = [];
  for (const [name, out] of Object.entries(r)) {
    if (name === "warnings" || name === "unavailable") continue;
    const measured = out as { value: number; stdDev: number } | null;
    if (measured === null) rows.push(["#N/A", "#N/A", r.unavailable[name] ?? "unavailable"]);
    else rows.push([measured.value, measured.stdDev, note]);
  }
  return rows;
}
/**
 * Solid circular plate under a uniform pressure. With a standard deviation for each input.
 * @customfunction CIRCULAR_U
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius in length (finite, > 0).
 * @param q Pressure in force per area (finite).
 * @param r Radius of the point in length, in [0, a].
 * @param e_sd Standard deviation of e, same unit as e; an empty cell counts as 0.
 * @param h_sd Standard deviation of h, same unit as h; an empty cell counts as 0.
 * @param nu_sd Standard deviation of nu, same unit as nu; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param q_sd Standard deviation of q, same unit as q; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function circular_u(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  q: number,
  r: number,
  e_sd: number,
  h_sd: number,
  nu_sd: number,
  a_sd: number,
  q_sd: number,
  r_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.circularUniform(
        { value: e, stdDev: spread(e_sd) },
        { value: h, stdDev: spread(h_sd) },
        { value: nu, stdDev: spread(nu_sd) },
        edge,
        { value: a, stdDev: spread(a_sd) },
        { value: q, stdDev: spread(q_sd) },
        { value: r, stdDev: spread(r_sd) },
      ),
    ),
  );
}
/**
 * Annular plate under a uniform pressure. With a standard deviation for each input.
 * @customfunction ANNULAR_U
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Outer radius in length (finite, > 0).
 * @param b Inner radius in length (0 < b < a).
 * @param q Pressure in force per area (finite).
 * @param r Radius of the point in length, in [b, a].
 * @param e_sd Standard deviation of e, same unit as e; an empty cell counts as 0.
 * @param h_sd Standard deviation of h, same unit as h; an empty cell counts as 0.
 * @param nu_sd Standard deviation of nu, same unit as nu; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param b_sd Standard deviation of b, same unit as b; an empty cell counts as 0.
 * @param q_sd Standard deviation of q, same unit as q; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function annular_u(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  b: number,
  q: number,
  r: number,
  e_sd: number,
  h_sd: number,
  nu_sd: number,
  a_sd: number,
  b_sd: number,
  q_sd: number,
  r_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.annularUniform(
        { value: e, stdDev: spread(e_sd) },
        { value: h, stdDev: spread(h_sd) },
        { value: nu, stdDev: spread(nu_sd) },
        edge,
        { value: a, stdDev: spread(a_sd) },
        { value: b, stdDev: spread(b_sd) },
        { value: q, stdDev: spread(q_sd) },
        { value: r, stdDev: spread(r_sd) },
      ),
    ),
  );
}
/**
 * Annular plate under a line load on the inner edge. With a standard deviation for each input.
 * @customfunction ANNULAR_INNER_LOAD_U
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Outer radius in length (finite, > 0).
 * @param b Inner radius in length (0 < b < a).
 * @param p Line load in force per length (finite).
 * @param r Radius of the point in length, in [b, a].
 * @param e_sd Standard deviation of e, same unit as e; an empty cell counts as 0.
 * @param h_sd Standard deviation of h, same unit as h; an empty cell counts as 0.
 * @param nu_sd Standard deviation of nu, same unit as nu; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param b_sd Standard deviation of b, same unit as b; an empty cell counts as 0.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function annular_inner_load_u(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  b: number,
  p: number,
  r: number,
  e_sd: number,
  h_sd: number,
  nu_sd: number,
  a_sd: number,
  b_sd: number,
  p_sd: number,
  r_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.annularInnerLoad(
        { value: e, stdDev: spread(e_sd) },
        { value: h, stdDev: spread(h_sd) },
        { value: nu, stdDev: spread(nu_sd) },
        edge,
        { value: a, stdDev: spread(a_sd) },
        { value: b, stdDev: spread(b_sd) },
        { value: p, stdDev: spread(p_sd) },
        { value: r, stdDev: spread(r_sd) },
      ),
    ),
  );
}
/**
 * Solid circular plate under a central point force. With a standard deviation for each input.
 * @customfunction CIRCULAR_LOAD_U
 * @param e Young's modulus in force per area (finite, > 0).
 * @param h Plate thickness in length (finite, > 0).
 * @param nu Poisson's ratio (dimensionless, finite).
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius in length (finite, > 0).
 * @param p Point force in force (finite).
 * @param r Radius of the point in length, in [0, a].
 * @param e_sd Standard deviation of e, same unit as e; an empty cell counts as 0.
 * @param h_sd Standard deviation of h, same unit as h; an empty cell counts as 0.
 * @param nu_sd Standard deviation of nu, same unit as nu; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function circular_load_u(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  p: number,
  r: number,
  e_sd: number,
  h_sd: number,
  nu_sd: number,
  a_sd: number,
  p_sd: number,
  r_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.circularPoint(
        { value: e, stdDev: spread(e_sd) },
        { value: h, stdDev: spread(h_sd) },
        { value: nu, stdDev: spread(nu_sd) },
        edge,
        { value: a, stdDev: spread(a_sd) },
        { value: p, stdDev: spread(p_sd) },
        { value: r, stdDev: spread(r_sd) },
      ),
    ),
  );
}
/**
 * Central disk pressure on a circular plate. With a standard deviation for each input.
 * @customfunction CIRCULAR_PATCH_U
 * @param e Young's modulus (force/area), finite > 0.
 * @param h Thickness (length), finite > 0.
 * @param nu Poisson's ratio, finite in (-1, 0.5].
 * @param edge Edge number: 0 simply supported, 1 clamped.
 * @param a Radius (length), finite > 0.
 * @param q Pressure (force/area), finite.
 * @param c Loaded disk radius (length), in (0, a].
 * @param r Evaluation radius (length), in [0, a].
 * @param e_sd Standard deviation of e, same unit as e; an empty cell counts as 0.
 * @param h_sd Standard deviation of h, same unit as h; an empty cell counts as 0.
 * @param nu_sd Standard deviation of nu, same unit as nu; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param q_sd Standard deviation of q, same unit as q; an empty cell counts as 0.
 * @param c_sd Standard deviation of c, same unit as c; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function circular_patch_u(
  e: number,
  h: number,
  nu: number,
  edge: number,
  a: number,
  q: number,
  c: number,
  r: number,
  e_sd: number,
  h_sd: number,
  nu_sd: number,
  a_sd: number,
  q_sd: number,
  c_sd: number,
  r_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.circularPatch(
        { value: e, stdDev: spread(e_sd) },
        { value: h, stdDev: spread(h_sd) },
        { value: nu, stdDev: spread(nu_sd) },
        edge,
        { value: a, stdDev: spread(a_sd) },
        { value: q, stdDev: spread(q_sd) },
        { value: c, stdDev: spread(c_sd) },
        { value: r, stdDev: spread(r_sd) },
      ),
    ),
  );
}
/**
 * Spherical dome membrane forces under shell weight. With a standard deviation for each input.
 * @customfunction SPHERICAL_DOME_WEIGHT_U
 * @param g Shell weight (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @param phi Crown angle (rad), finite in [0, pi).
 * @param g_sd Standard deviation of g, same unit as g; an empty cell counts as 0.
 * @param radius_sd Standard deviation of radius, same unit as radius; an empty cell counts as 0.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function spherical_dome_weight_u(
  g: number,
  radius: number,
  phi: number,
  g_sd: number,
  radius_sd: number,
  phi_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.sphericalDomeWeight(
        { value: g, stdDev: spread(g_sd) },
        { value: radius, stdDev: spread(radius_sd) },
        { value: phi, stdDev: spread(phi_sd) },
      ),
    ),
  );
}
/**
 * Spherical dome membrane forces under snow. With a standard deviation for each input.
 * @customfunction SPHERICAL_DOME_SNOW_U
 * @param s Snow load per horizontal area (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @param phi Crown angle (rad), finite in [0, pi/2].
 * @param s_sd Standard deviation of s, same unit as s; an empty cell counts as 0.
 * @param radius_sd Standard deviation of radius, same unit as radius; an empty cell counts as 0.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function spherical_dome_snow_u(
  s: number,
  radius: number,
  phi: number,
  s_sd: number,
  radius_sd: number,
  phi_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.sphericalDomeSnow(
        { value: s, stdDev: spread(s_sd) },
        { value: radius, stdDev: spread(radius_sd) },
        { value: phi, stdDev: spread(phi_sd) },
      ),
    ),
  );
}
/**
 * Conical roof membrane forces under shell weight. With a standard deviation for each input.
 * @customfunction CONICAL_ROOF_WEIGHT_U
 * @param g Shell weight (force/area), finite.
 * @param alpha Apex half angle (rad), finite in [0, pi/2).
 * @param s Distance along generator (length), finite >= 0.
 * @param g_sd Standard deviation of g, same unit as g; an empty cell counts as 0.
 * @param alpha_sd Standard deviation of alpha, same unit as alpha; an empty cell counts as 0.
 * @param s_sd Standard deviation of s, same unit as s; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function conical_roof_weight_u(
  g: number,
  alpha: number,
  s: number,
  g_sd: number,
  alpha_sd: number,
  s_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.conicalRoofWeight(
        { value: g, stdDev: spread(g_sd) },
        { value: alpha, stdDev: spread(alpha_sd) },
        { value: s, stdDev: spread(s_sd) },
      ),
    ),
  );
}
/**
 * Spherical shell membrane forces under internal pressure. With a standard deviation for each input.
 * @customfunction SPHERE_PRESSURE_U
 * @param p Pressure (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param radius_sd Standard deviation of radius, same unit as radius; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function sphere_pressure_u(
  p: number,
  radius: number,
  p_sd: number,
  radius_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.spherePressure(
        { value: p, stdDev: spread(p_sd) },
        { value: radius, stdDev: spread(radius_sd) },
      ),
    ),
  );
}
/**
 * Closed cylinder membrane forces under internal pressure. With a standard deviation for each input.
 * @customfunction CYLINDER_PRESSURE_U
 * @param p Pressure (force/area), finite.
 * @param radius Shell radius (length), finite > 0.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param radius_sd Standard deviation of radius, same unit as radius; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function cylinder_pressure_u(
  p: number,
  radius: number,
  p_sd: number,
  radius_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.cylinderPressure(
        { value: p, stdDev: spread(p_sd) },
        { value: radius, stdDev: spread(radius_sd) },
      ),
    ),
  );
}
/**
 * Conical shell membrane forces under internal pressure. With a standard deviation for each input.
 * @customfunction CONE_PRESSURE_U
 * @param p Pressure (force/area), finite.
 * @param alpha Apex half angle (rad), finite in [0, pi/2).
 * @param r0 Parallel radius (length), finite > 0.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param alpha_sd Standard deviation of alpha, same unit as alpha; an empty cell counts as 0.
 * @param r0_sd Standard deviation of r0, same unit as r0; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function cone_pressure_u(
  p: number,
  alpha: number,
  r0: number,
  p_sd: number,
  alpha_sd: number,
  r0_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.conePressure(
        { value: p, stdDev: spread(p_sd) },
        { value: alpha, stdDev: spread(alpha_sd) },
        { value: r0, stdDev: spread(r0_sd) },
      ),
    ),
  );
}
/**
 * Ellipsoid membrane forces under internal pressure. With a standard deviation for each input.
 * @customfunction ELLIPSOID_PRESSURE_U
 * @param p Pressure (force/area), finite.
 * @param a Equatorial semi-axis (length), finite > 0.
 * @param b Polar semi-axis (length), finite > 0.
 * @param phi Normal angle (rad), finite in [0, pi].
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param b_sd Standard deviation of b, same unit as b; an empty cell counts as 0.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function ellipsoid_pressure_u(
  p: number,
  a: number,
  b: number,
  phi: number,
  p_sd: number,
  a_sd: number,
  b_sd: number,
  phi_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.ellipsoidPressure(
        { value: p, stdDev: spread(p_sd) },
        { value: a, stdDev: spread(a_sd) },
        { value: b, stdDev: spread(b_sd) },
        { value: phi, stdDev: spread(phi_sd) },
      ),
    ),
  );
}
/**
 * Torus membrane forces under internal pressure. With a standard deviation for each input.
 * @customfunction TORUS_PRESSURE_U
 * @param p Pressure (force/area), finite.
 * @param a Tube radius (length), finite > 0.
 * @param r0 Tube centre radius (length), finite > a.
 * @param phi Normal angle (rad), finite.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @param a_sd Standard deviation of a, same unit as a; an empty cell counts as 0.
 * @param r0_sd Standard deviation of r0, same unit as r0; an empty cell counts as 0.
 * @param phi_sd Standard deviation of phi, same unit as phi; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty, a near_limit warning, or the reason that the output is unavailable.
 */
export function torus_pressure_u(
  p: number,
  a: number,
  r0: number,
  phi: number,
  p_sd: number,
  a_sd: number,
  r0_sd: number,
  phi_sd: number,
): (number | string)[][] {
  return table(
    call(() =>
      engine().f64.torusPressure(
        { value: p, stdDev: spread(p_sd) },
        { value: a, stdDev: spread(a_sd) },
        { value: r0, stdDev: spread(r0_sd) },
        { value: phi, stdDev: spread(phi_sd) },
      ),
    ),
  );
}
