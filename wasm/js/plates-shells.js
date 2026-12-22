/** Named calls over the plain WebAssembly ABI; all calculation stays in Rust. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NULL_POINTER: 2, PANIC: 3, UNKNOWN_ERROR: 4, BAD_CALL: 100,
});

/** A module status, its kind name, and the C error detail text. */
export class PlatesShellsError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'PlatesShellsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/** @typedef {Readonly<Record<string, number>>} Result */
/** @typedef {(name: string, args: readonly number[]) => Result} Call */
/** @typedef {((...args: number[]) => Result)} Member */
/** @typedef {{call: Call} & Record<string, Call | Member>} Functions */
const round = ['w', 'slope', 'mr', 'mt', 'shear'];
const cylinder = ['w', 'slope', 'mx', 'qx'];
const membrane = ['n_meridian', 'n_hoop'];
const moments = ['w', 'mx', 'my', 'mxy'];
// Member, module name, flattened argument names, result field names. No function numbers.
/** @type {readonly [string, string, string, readonly string[]][]} */
const members = [
  ['circularUniform', 'circular_uniform', 'e h nu edge a q r', round],
  ['annularUniform', 'annular_uniform', 'e h nu edge a b q r', round],
  ['annularInnerLoad', 'annular_inner_load', 'e h nu edge a b p r', round],
  ['circularPoint', 'circular_point', 'e h nu edge a p r', round],
  ['circularPatch', 'circular_patch', 'e h nu edge a q c r', round],
  ['cylinderEdge', 'cylinder_edge', 'e h nu radius m0 q0 x', cylinder],
  ['sphericalDomeWeight', 'spherical_dome_weight', 'g radius phi', membrane],
  ['sphericalDomeSnow', 'spherical_dome_snow', 's radius phi', membrane],
  ['conicalRoofWeight', 'conical_roof_weight', 'g alpha s', membrane],
  ['levySimplySupported', 'levy_simply_supported', 'e h nu a b q x y terms', moments],
  ['levyClamped', 'levy_clamped', 'e h nu a b q x y terms', moments],
  ['spherePressure', 'sphere_pressure', 'p radius', membrane],
  ['cylinderPressure', 'cylinder_pressure', 'p radius', membrane],
  ['conePressure', 'cone_pressure', 'p alpha r0', membrane],
  ['ellipsoidPressure', 'ellipsoid_pressure', 'p a b phi', membrane],
  ['torusPressure', 'torus_pressure', 'p a r0 phi', membrane],
  ['navierUniform', 'navier_uniform', 'e h nu a b q x y terms', moments],
  ['navierPatch', 'navier_patch', 'e h nu a b q xi eta u v x y terms', moments],
  ['navierPoint', 'navier_point', 'e h nu a b p xi eta x y terms', moments],
  ['annularUniformEdges', 'annular_uniform_edges', 'e h nu inner outer a b q r', round],
  ['annularRing', 'annular_ring', 'e h nu inner outer a b p c r', round],
  ['levyEdgesUniform', 'levy_edges_uniform', 'e h nu lower upper a b q x y terms', moments],
  ['levyEdgesHydrostatic', 'levy_edges_hydrostatic', 'e h nu lower upper a b qLo qHi x y terms', moments],
  ['levyEdgesPoint', 'levy_edges_point', 'e h nu lower upper a b p xi eta x y terms', moments],
];

/** File name of the module packaged next to this file by wasm/build-npm.sh. */
const packagedFile = 'plates-shells.wasm';

/**
 * Read the packaged module: from the file system when this file is a file: URL (Node), else with fetch.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(packagedFile, import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables: browser bundlers and the type check do not resolve node: modules.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    /** @type {{readFile: (path: string) => Promise<Uint8Array>}} */
    const fs = await import(fsName);
    /** @type {{fileURLToPath: (url: URL) => string}} */
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new TypeError(`Cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Instantiate bytes or an already compiled module without imports. With no argument, load the
 * module packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<{version: string, exports: WebAssembly.Exports,
 * functionNames: readonly string[], f64: Functions, f32: Functions}>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const bytes = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const instance = await WebAssembly.instantiate(module);
  const exports = instance.exports;
  const memory = exports['memory'];
  if (!(memory instanceof WebAssembly.Memory)) throw new TypeError('Missing WebAssembly memory');
  /** @param {string} suffix @param {number[]} args @returns {number} */
  const invoke = (suffix, ...args) => {
    const fn = exports[`rm_platesshells_wasm_${suffix}`];
    if (typeof fn !== 'function') throw new TypeError(`Missing WebAssembly export: ${suffix}`);
    return Number(fn(...args));
  };
  /** Views are local to this read, after the export has returned.
   * @param {number} pointer @param {number} [limit] */
  const text = (pointer, limit = memory.buffer.byteLength - pointer) => {
    const bytes = new Uint8Array(memory.buffer, pointer, limit);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
  };
  const version = text(invoke('version') >>> 0);
  const count = invoke('function_count');
  const functionNames = Object.freeze(Array.from({length: count}, (_, i) =>
    text(invoke('function_name', i) >>> 0)));
  /** @returns {never} */
  const badCall = () => { throw new PlatesShellsError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name'); };
  /** @param {number} status @returns {never} */
  const failure = (status) => {
    const pointer = invoke('error_ptr') >>> 0;
    // repr(C): five integer slots and two doubles precede the text at byte 48.
    const input = text(pointer + 48, 32);
    const reason = text(pointer + 80, 128);
    const code = text(invoke('status_name', status) >>> 0);
    throw new PlatesShellsError(status, code, input, reason);
  };
  /** @param {string} precision @returns {Functions} */
  const functions = (precision) => {
    /** @type {Call} */
    const call = (name, args) => {
      const number = functionNames.indexOf(name);
      const entry = members.find((row) => row[1] === name);
      if (number < 0 || !entry) return badCall();
      const pointer = invoke('args', args.length) >>> 0;
      if (pointer === 0) return failure(STATUS.BAD_CALL);
      new Float64Array(memory.buffer, pointer, args.length).set(args);
      const status = invoke(precision, number);
      if (status !== STATUS.OK) return failure(status);
      const resultPointer = invoke('result_ptr') >>> 0;
      const length = invoke('result_len');
      const values = new Float64Array(memory.buffer, resultPointer, length);
      return Object.freeze(Object.fromEntries(entry[3].map((field, i) => [field, values[i]])));
    };
    /** @type {Functions} */
    const result = {call};
    for (const [member, name] of members) {
      result[member] = /** @param {...number} args */ (...args) => call(name, args);
    }
    return Object.freeze(result);
  };
  return {version, exports, functionNames, f64: functions('call'), f32: functions('call_f32')};
}
