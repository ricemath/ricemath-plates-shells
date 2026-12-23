/** Uncertain calls of the WebAssembly package: the plain call is unchanged and the reference file agrees. */
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {load, PlatesShellsError} from '../js/plates-shells.js';

const m = await load();
const f = m.f64;
const plateNames = new Set(['circular_uniform', 'annular_uniform', 'annular_inner_load', 'circular_point', 'circular_patch']);
const rows = readFileSync(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8')
  .split('\n').filter(l => l && !l.startsWith('#') && !l.startsWith('function\t'))
  .map(l => l.split('\t')).filter(c => m.functionNames.includes(c[0] ?? ''));
/** @param {number} got @param {number} want @param {string} what */
const close = (got, want, what) =>
  assert.ok(Math.abs(got - want) <= 1e-9 * Math.abs(want) + 1e-15, `${what}: ${got} vs ${want}`);
/** @param {string[]} c @param {(v: number, s: number) => unknown} wrap */
const args = (c, wrap) => {
  const v = (c[2] ?? '').split(',').map(Number), s = (c[3] ?? '').split(',').map(Number);
  const list = v.map((x, i) => wrap(x, s[i] ?? 0));
  if (plateNames.has(c[0] ?? '')) list.splice(3, 0, c[1] === 'clamped' ? 1 : 0);
  return list;
};

test('plain numbers: the call gives the same bits as the named member', () => {
  const plain = f.call('sphere_pressure', [7.1, 2.3]);
  assert.deepEqual(Object.keys(plain), ['n_meridian', 'n_hoop']);
  assert.equal(Object.is(plain['n_meridian'], f['spherePressure'](7.1, 2.3)['n_meridian']), true);
});

test('uncertain calls agree with the reference file, also for std_dev 0', () => {
  assert.ok(rows.length > 40);
  for (const c of rows) {
    const name = c[0] ?? '';
    const plain = f.call(name, /** @type {number[]} */ (args(c, x => x)));
    const names = Object.keys(plain);
    const u = /** @type {any} */ (f.call(name, /** @type {number[]} */ (args(c, (x, s) => ({value: x, stdDev: s})))));
    const field = names[Number(c[4])] ?? '';
    const out = u[field];
    assert.ok(out, `${name} ${field}`);
    assert.equal(Object.is(out.value, plain[field]), true, `value bits ${name} ${field}`);
    close(out.stdDev, Number(c[7]), `${name} std_dev`);
    const g = (c[6] ?? '').split(',').map(Number);
    Object.values(out.gradient).forEach((x, i) => close(/** @type {number} */ (x), g[i] ?? NaN, `${name} gradient ${i}`));
  }
  const exact = /** @type {any} */ (f.call('sphere_pressure', /** @type {any} */ ([{value: 7.1, stdDev: 0}, 2.3])));
  assert.equal(exact['n_hoop'].stdDev, 0);
});

test('an Uncertain object, a negative std_dev and a bad record give errors', () => {
  class Uncertain { value = 1; stdDev = 0.1; }
  /** @param {unknown[]} a */
  const call = a => () => f.call('sphere_pressure', /** @type {any} */ (a));
  assert.throws(call([new Uncertain(), 2.3]), e => e instanceof PlatesShellsError && /correlations/.test(e.message));
  assert.throws(call([{value: 7, stdDev: -1}, 2.3]), e => e instanceof PlatesShellsError && /std_dev/.test(e.message));
  assert.throws(call([{value: 7}, 2.3]), PlatesShellsError);
});

test('near a limit the result has a warning that names the input', () => {
  const warn = console.warn;
  /** @type {string[]} */ const seen = [];
  console.warn = (/** @type {string} */ t) => { seen.push(t); };
  try {
    const r = /** @type {any} */ (f.call('spherical_dome_weight', /** @type {any} */ ([7.1, 2.3, {value: 0.001, stdDev: 0.01}])));
    assert.ok(r.warnings.some((/** @type {string} */ w) => w.includes('phi')));
    assert.ok(seen.some(w => w.includes('phi')));
  } finally { console.warn = warn; }
});
