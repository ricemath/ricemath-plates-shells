import { call, engine } from "./engine.ts";
import type { RoundResult } from "../../wasm/js/plates-shells.js";

function row(r: RoundResult): number[][] {
  return [[r.w, r.slope, r.mr, r.mt, r.shear]];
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
