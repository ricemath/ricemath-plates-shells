/** Status kinds; an error's status also retains the C argument position. */
export const STATUS: Readonly<{OK: 0; INVALID_INPUT: 1; NULL_POINTER: 2; PANIC: 3; UNKNOWN_ERROR: 4; BAD_CALL: 100}>;
export class PlatesShellsError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export type RoundResult = Readonly<{w: number; slope: number; mr: number; mt: number; shear: number}>;
export type CylinderResult = Readonly<{w: number; slope: number; mx: number; qx: number}>;
export type MembraneResult = Readonly<{n_meridian: number; n_hoop: number}>;
export type MomentsResult = Readonly<{w: number; mx: number; my: number; mxy: number}>;
export type Result = RoundResult | CylinderResult | MembraneResult | MomentsResult;
/** Positional arguments use one consistent unit system; angles are radians. */
export interface Functions {
  call(name: string, args: readonly number[]): Result;
  annularUniformEdges(e: number, h: number, nu: number, inner: number, outer: number, a: number, b: number, q: number, r: number): RoundResult;
  annularRing(e: number, h: number, nu: number, inner: number, outer: number, a: number, b: number, p: number, c: number, r: number): RoundResult;
  levyEdgesUniform(e: number, h: number, nu: number, lower: number, upper: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  levyEdgesHydrostatic(e: number, h: number, nu: number, lower: number, upper: number, a: number, b: number, qLo: number, qHi: number, x: number, y: number, terms: number): MomentsResult;
  levyEdgesPoint(e: number, h: number, nu: number, lower: number, upper: number, a: number, b: number, p: number, xi: number, eta: number, x: number, y: number, terms: number): MomentsResult;

  circularUniform(e: number, h: number, nu: number, edge: number, a: number, q: number, r: number): RoundResult;
  annularUniform(e: number, h: number, nu: number, edge: number, a: number, b: number, q: number, r: number): RoundResult;
  annularInnerLoad(e: number, h: number, nu: number, edge: number, a: number, b: number, p: number, r: number): RoundResult;
  circularPoint(e: number, h: number, nu: number, edge: number, a: number, p: number, r: number): RoundResult;
  circularPatch(e: number, h: number, nu: number, edge: number, a: number, q: number, c: number, r: number): RoundResult;
  cylinderEdge(e: number, h: number, nu: number, radius: number, m0: number, q0: number, x: number): CylinderResult;
  sphericalDomeWeight(g: number, radius: number, phi: number): MembraneResult;
  sphericalDomeSnow(s: number, radius: number, phi: number): MembraneResult;
  conicalRoofWeight(g: number, alpha: number, s: number): MembraneResult;
  levySimplySupported(e: number, h: number, nu: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  levyClamped(e: number, h: number, nu: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  spherePressure(p: number, radius: number): MembraneResult;
  cylinderPressure(p: number, radius: number): MembraneResult;
  conePressure(p: number, alpha: number, r0: number): MembraneResult;
  ellipsoidPressure(p: number, a: number, b: number, phi: number): MembraneResult;
  torusPressure(p: number, a: number, r0: number, phi: number): MembraneResult;
  navierUniform(e: number, h: number, nu: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  navierPatch(e: number, h: number, nu: number, a: number, b: number, q: number, xi: number, eta: number, u: number, v: number, x: number, y: number, terms: number): MomentsResult;
  navierPoint(e: number, h: number, nu: number, a: number, b: number, p: number, xi: number, eta: number, x: number, y: number, terms: number): MomentsResult;
}
export interface PlatesShells {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Readonly<Functions>;
  f32: Readonly<Functions>;
}
/** With no argument, load the plates-shells.wasm file packaged next to the JavaScript file. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<PlatesShells>;
