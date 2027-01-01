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
export type OffcentreResult = Readonly<{w: number; mr: number; mt: number; mrt: number}>;
export type Result = RoundResult | CylinderResult | MembraneResult | MomentsResult | OffcentreResult;
/** A measured number: the nominal value and its standard deviation (same unit). */
export type Measured = {value: number; stdDev: number};
/** An input of an uncertain call: a plain number or a measured number. */
export type Input = number | Measured;
/** An output of an uncertain call; `gradient` maps each input name to the partial derivative. */
export type MeasuredOut = Readonly<{value: number; stdDev: number; gradient: Readonly<Record<string, number>>}>;
/** An output that is unavailable is null and named in `unavailable`; `warnings` holds near_limit texts. */
export type Uncertain<T extends string> = Readonly<{[K in T]: MeasuredOut | null} & {warnings: string[]; unavailable: Record<string, string>}>;
export type UncertainRound = Uncertain<'w' | 'slope' | 'mr' | 'mt' | 'shear'>;
export type UncertainMembrane = Uncertain<'n_meridian' | 'n_hoop'>;
/** Positional arguments use one consistent unit system; angles are radians. */
export type {Ratio, RatioInput} from './number-forms.js';
import type {NumberFunctions} from './number-forms.js';
export interface Functions extends NumberFunctions {
  call(name: string, args: readonly number[]): Result;
  annularUniformEdges(e: number, h: number, nu: number, inner: number, outer: number, a: number, b: number, q: number, r: number): RoundResult;
  annularRing(e: number, h: number, nu: number, inner: number, outer: number, a: number, b: number, p: number, c: number, r: number): RoundResult;
  levyEdgesUniform(e: number, h: number, nu: number, lower: number, upper: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  levyEdgesHydrostatic(e: number, h: number, nu: number, lower: number, upper: number, a: number, b: number, qLo: number, qHi: number, x: number, y: number, terms: number): MomentsResult;
  levyEdgesPoint(e: number, h: number, nu: number, lower: number, upper: number, a: number, b: number, p: number, xi: number, eta: number, x: number, y: number, terms: number): MomentsResult;

  circularOffcentre(e: number, h: number, nu: number, edge: number, a: number, p: number, c: number, r: number, theta: number, terms: number): OffcentreResult;
  circularUniform(e: number, h: number, nu: number, edge: number, a: number, q: number, r: number): RoundResult;
  circularUniform(e: Input, h: Input, nu: Input, edge: number, a: Input, q: Input, r: Input): UncertainRound;
  annularUniform(e: number, h: number, nu: number, edge: number, a: number, b: number, q: number, r: number): RoundResult;
  annularUniform(e: Input, h: Input, nu: Input, edge: number, a: Input, b: Input, q: Input, r: Input): UncertainRound;
  annularInnerLoad(e: number, h: number, nu: number, edge: number, a: number, b: number, p: number, r: number): RoundResult;
  annularInnerLoad(e: Input, h: Input, nu: Input, edge: number, a: Input, b: Input, p: Input, r: Input): UncertainRound;
  circularPoint(e: number, h: number, nu: number, edge: number, a: number, p: number, r: number): RoundResult;
  circularPoint(e: Input, h: Input, nu: Input, edge: number, a: Input, p: Input, r: Input): UncertainRound;
  circularPatch(e: number, h: number, nu: number, edge: number, a: number, q: number, c: number, r: number): RoundResult;
  circularPatch(e: Input, h: Input, nu: Input, edge: number, a: Input, q: Input, c: Input, r: Input): UncertainRound;
  cylinderEdge(e: number, h: number, nu: number, radius: number, m0: number, q0: number, x: number): CylinderResult;
  sphericalDomeWeight(g: number, radius: number, phi: number): MembraneResult;
  sphericalDomeWeight(g: Input, radius: Input, phi: Input): UncertainMembrane;
  sphericalDomeSnow(s: number, radius: number, phi: number): MembraneResult;
  sphericalDomeSnow(s: Input, radius: Input, phi: Input): UncertainMembrane;
  conicalRoofWeight(g: number, alpha: number, s: number): MembraneResult;
  conicalRoofWeight(g: Input, alpha: Input, s: Input): UncertainMembrane;
  levySimplySupported(e: number, h: number, nu: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  levyClamped(e: number, h: number, nu: number, a: number, b: number, q: number, x: number, y: number, terms: number): MomentsResult;
  spherePressure(p: number, radius: number): MembraneResult;
  spherePressure(p: Input, radius: Input): UncertainMembrane;
  cylinderPressure(p: number, radius: number): MembraneResult;
  cylinderPressure(p: Input, radius: Input): UncertainMembrane;
  conePressure(p: number, alpha: number, r0: number): MembraneResult;
  conePressure(p: Input, alpha: Input, r0: Input): UncertainMembrane;
  ellipsoidPressure(p: number, a: number, b: number, phi: number): MembraneResult;
  ellipsoidPressure(p: Input, a: Input, b: Input, phi: Input): UncertainMembrane;
  torusPressure(p: number, a: number, r0: number, phi: number): MembraneResult;
  torusPressure(p: Input, a: Input, r0: Input, phi: Input): UncertainMembrane;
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
