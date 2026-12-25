import { load } from "../../wasm/js/plates-shells.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as f from "./functions.ts";
import * as u from "./functions_u.ts";

/* Ambient declarations for the few host names used here; no typings package. */
declare const Office: { onReady(callback: () => void | Promise<void>): void };
declare const CustomFunctions: {
  ErrorCode: Readonly<{ invalidNumber: string; notAvailable: string; invalidValue: string }>;
  Error: new (code: string, message?: string) => { name: string; message: string };
  associate(id: string, fn: (...args: never[]) => unknown): void;
};
declare function fetch(url: string): Promise<{ arrayBuffer(): Promise<ArrayBuffer> }>;

/** The module file sits next to the page. */
const WASM_URL = "ricemath_plates_shells_wasm.wasm";

/** One map: the id in functions.json and the function that answers it. */
const functions: Readonly<Record<string, (...args: never[]) => (number | string)[][]>> = {
  CIRCULAR: f.circular,
  ANNULAR: f.annular,
  ANNULAR_INNER_LOAD: f.annular_inner_load,
  CIRCULAR_LOAD: f.circular_load,
  CIRCULAR_PATCH: f.circular_patch,
  CYLINDER_EDGE: f.cylinder_edge,
  SPHERICAL_DOME_WEIGHT: f.spherical_dome_weight,
  SPHERICAL_DOME_SNOW: f.spherical_dome_snow,
  CONICAL_ROOF_WEIGHT: f.conical_roof_weight,
  LEVY_SIMPLY_SUPPORTED: f.levy_simply_supported,
  LEVY_CLAMPED: f.levy_clamped,
  SPHERE_PRESSURE: f.sphere_pressure,
  CYLINDER_PRESSURE: f.cylinder_pressure,
  CONE_PRESSURE: f.cone_pressure,
  ELLIPSOID_PRESSURE: f.ellipsoid_pressure,
  TORUS_PRESSURE: f.torus_pressure,
  NAVIER_UNIFORM: f.navier_uniform,
  NAVIER_PATCH: f.navier_patch,
  NAVIER_POINT: f.navier_point,
  ANNULAR_UNIFORM_EDGES: f.annular_uniform_edges,
  ANNULAR_RING: f.annular_ring,
  LEVY_EDGES_UNIFORM: f.levy_edges_uniform,
  LEVY_EDGES_HYDROSTATIC: f.levy_edges_hydrostatic,
  LEVY_EDGES_POINT: f.levy_edges_point,
  CIRCULAR_OFFCENTRE: f.circular_offcentre,
  CIRCULAR_U: u.circular_u,
  ANNULAR_U: u.annular_u,
  ANNULAR_INNER_LOAD_U: u.annular_inner_load_u,
  CIRCULAR_LOAD_U: u.circular_load_u,
  CIRCULAR_PATCH_U: u.circular_patch_u,
  SPHERICAL_DOME_WEIGHT_U: u.spherical_dome_weight_u,
  SPHERICAL_DOME_SNOW_U: u.spherical_dome_snow_u,
  CONICAL_ROOF_WEIGHT_U: u.conical_roof_weight_u,
  SPHERE_PRESSURE_U: u.sphere_pressure_u,
  CYLINDER_PRESSURE_U: u.cylinder_pressure_u,
  CONE_PRESSURE_U: u.cone_pressure_u,
  ELLIPSOID_PRESSURE_U: u.ellipsoid_pressure_u,
  TORUS_PRESSURE_U: u.torus_pressure_u,
};

function excelCode(code: ExcelErrorCode): string {
  if (code === "#NUM!") return CustomFunctions.ErrorCode.invalidNumber;
  if (code === "#N/A") return CustomFunctions.ErrorCode.notAvailable;
  return CustomFunctions.ErrorCode.invalidValue;
}

Office.onReady(async () => {
  const bytes = await (await fetch(WASM_URL)).arrayBuffer();
  setEngine(await load(bytes));
  setErrorFactory((code, message) => new CustomFunctions.Error(excelCode(code), message));
  for (const [id, fn] of Object.entries(functions)) CustomFunctions.associate(id, fn);
});
