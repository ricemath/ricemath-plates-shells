/** Replay native results without tolerances, including signed zero and NaN bits. */
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, PlatesShellsError} from '../js/plates-shells.js';

const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_plates_shells_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const buffer = new DataView(new ArrayBuffer(8));
const bits = value => {
  buffer.setFloat64(0, value);
  return buffer.getBigUint64(0).toString(16).padStart(16, '0');
};
const number = hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  buffer.setBigUint64(0, BigInt(`0x${hex}`));
  return buffer.getFloat64(0);
};
let count = 0, differences = 0, ended = false;
const seen = {f64: new Set(), f32: new Set()};
const samples = new Map();
const difference = message => {
  if (differences++ < 20) console.error(message);
};
const lines = readFileSync(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n');
for (const line of lines) {
  assert.equal(ended, false, 'data after END');
  if (line.startsWith('END ')) {
    assert.equal(line, `END ${count}`, 'fixture count');
    ended = true;
    continue;
  }
  const fields = line.split('\t');
  assert.equal(fields.length, 8, 'R column count');
  const [tag, precision, idText, label, input, output, statusText, field] = fields;
  assert.equal(tag, 'R');
  assert.ok(Object.hasOwn(seen, precision), 'precision');
  const id = Number(idText), status = Number(statusText);
  assert.ok(Number.isInteger(id) && id >= 0 && id < m.functionNames.length, 'function number');
  const args = input.split(',').map(number);
  const expected = output === '-' ? [] : output.split(',');
  expected.forEach(number);
  let gotStatus = 0, gotField = '-', values = [];
  try { values = Object.values(m[precision].call(m.functionNames[id], args)).map(bits); }
  catch (error) {
    if (!(error instanceof PlatesShellsError)) throw error;
    gotStatus = error.status;
    gotField = error.input || '-';
  }
  if (gotStatus !== status || gotField !== field || values.join(',') !== expected.join(',')) {
    difference(`${precision} ${id} ${label}: status ${gotStatus}/${status}, field ${gotField}/${field}, bits ${values}/${expected}`);
  }
  seen[precision].add(id);
  if (status === 0 && !samples.has(id)) samples.set(id, args);
  count++;
}
assert.ok(ended, 'missing END');
for (const precision of Object.keys(seen)) {
  assert.equal(seen[precision].size, m.functionNames.length, `${precision}: function has no line`);
}
assert.equal(differences, 0, `${differences} fixture differences (at most 20 shown)`);
for (const [id, member] of [[0, 'circularUniform'], [11, 'spherePressure'], [17, 'navierPatch']]) {
  for (const precision of ['f64', 'f32']) {
    const args = samples.get(id);
    assert.ok(args, `${member}: missing successful sample`);
    assert.deepEqual(m[precision][member](...args), m[precision].call(m.functionNames[id], args));
  }
}
console.log(`wasm replay: ${count} fixture rows with equal bits`);
