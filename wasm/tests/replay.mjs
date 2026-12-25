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
// Replay independent expansion tables in place; these also exercise every new numbered call.
for (const [file, precision, annular] of [['annular_edges.tsv','f64',true], ['annular_edges_f32.tsv','f32',true], ['levy_edges.tsv','f64',false]]) {
  const table = readFileSync(new URL('../../tests/data/' + file, import.meta.url), 'utf8');
  const edge = value => ({ss:0, clamped:1, guided:2, free:annular ? 3 : 2})[value];
  for (const line of table.trimEnd().split('\n')) {
    if (line.startsWith('#') || line.startsWith('function')) continue;
    const f = line.split('\t'), a = f[3].split(',').map(Number);
    let name, args, index, oracle, bound;
    if (annular) {
      name = f[0];
      args = [...a.slice(0,3), ...f[1].split(',').map(edge), ...a.slice(3,6)];
      if (name === 'annular_ring') args.push(a[6]);
      args.push(a[7]);
      index = Number(f[4]); oracle = Number(f[6]);
      bound = Number(f[8]) * (precision === 'f32' ? 2**-23 : 2**-52) * Number(f[7]);
    } else {
      name = 'levy_edges_' + f[0];
      args = [...a.slice(0,3), edge(f[1]), edge(f[2]), ...a.slice(3) , Number(f[4]), Number(f[5]), Number(f[6])];
      index = Number(f[7]); oracle = Number(f[8]); bound = 1e-10 * Number(f[9]);
    }
    const result = Object.values(m[precision].call(name,args));
    assert.ok(Number.isFinite(result[index]) && Math.abs(result[index]-oracle) <= bound, line);
    const id = m.functionNames.indexOf(name);
    seen[precision].add(id);
    if (!samples.has(id)) samples.set(id,args);
  }
}
// Off-centre load: replay the reference data in place at the tolerance of tests/circular_offcentre.rs.
{
  const table = readFileSync(new URL('../../tests/data/circular_offcentre.tsv', import.meta.url), 'utf8');
  const counts = {f64: 0, f32: 0};
  for (const line of table.trimEnd().split('\n')) {
    if (line.startsWith('#') || line.startsWith('function')) continue;
    const f = line.split('\t'), a = f[3].split(',').map(Number);
    const args = [...a.slice(0, 3), f[1] === 'clamped' ? 1 : 0, ...a.slice(3)];
    for (const precision of ['f64', 'f32']) {
      if (precision === 'f32' && a[8] > 200) continue;
      const got = Object.values(m[precision].call('circular_offcentre', args))[Number(f[4])];
      const bound = Number(f[8]) * (precision === 'f32' ? 2 ** -23 : 2 ** -52) * Number(f[7]);
      assert.ok(Math.abs(got - Number(f[6])) <= bound, `${precision} ${line}: got ${got}`);
      counts[precision]++;
    }
  }
  assert.equal(counts.f64, 432);
  assert.ok(counts.f32 > 200);
  const id = m.functionNames.indexOf('circular_offcentre');
  for (const precision of ['f64', 'f32']) {
    seen[precision].add(id);
    // Given an invalid input, when the function is called, then the caller gets a PlatesShellsError.
    assert.throws(() => m[precision].circularOffcentre(12, 1, 0.3, 1, -1, 1, 0.5, 0.25, 1, 20), PlatesShellsError);
    assert.throws(() => m[precision].circularOffcentre(12, 1, 0.3, 1, 1, 1, 0.5, 0.25, 1, 0), PlatesShellsError);
    assert.throws(() => m[precision].circularOffcentre(12, 1, 0.3, 1, 1, 1, 0.5, 0.5, 0, 20), PlatesShellsError);
  }
}
for (const name of ['levy_edges_uniform','levy_edges_hydrostatic','levy_edges_point']) {
  const id = m.functionNames.indexOf(name), args = samples.get(id);
  const d = Object.values(m.f64.call(name,args));
  const f = Object.values(m.f32.call(name,args));
  const scale = Math.max(...d.map(Math.abs));
  f.forEach((value,i) => assert.ok(Number.isFinite(value) && Math.abs(value-d[i]) <= 1e-4*scale, name));
  seen.f32.add(id);
}
for (const name of ['annular_uniform_edges','annular_ring','levy_edges_uniform','levy_edges_hydrostatic','levy_edges_point']) {
  for (const precision of ['f64','f32']) {
    const id = m.functionNames.indexOf(name), args = [...samples.get(id)];
    args[0] = -1;
    assert.throws(() => m[precision].call(name,args), PlatesShellsError);
  }
}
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
