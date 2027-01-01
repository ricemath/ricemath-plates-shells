/** Number-form coverage, register examples and exact-input boundary checks. */
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {load} from '../js/plates-shells.js';
const m = await load(readFileSync('target/wasm/ricemath_plates_shells_wasm.wasm'));
test('rounded ratio forms reject integers that would lose precision', () => {
  assert.equal(typeof m.f64.spherePressureRatio, 'function');
  assert.throws(() => m.f64.spherePressureRatio(9007199254740993n, 2n));
});

const {forms} = await import('../js/number-forms.js');
const register = readFileSync('docs/number-forms.tsv', 'utf8').trim().split('\n');
const columns = register.shift().split('\t');
const rows = register.map(line => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const page = readFileSync('wasm/js/README.md', 'utf8');
const discrete = new Set(['edge', 'inner', 'outer', 'lower', 'upper', 'terms']);

test('every enabled register form is bound or has a reason on the page', () => {
  for (const row of rows) {
    const binding = forms.find(([, name]) => name === row.function);
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      if (row[column] === '-') {
        if (binding) assert.equal(m.f64[binding[0] + suffix], undefined);
      } else if (binding) {
        for (const precision of ['f64', 'f32']) assert.equal(typeof m[precision][binding[0] + suffix], 'function', row.function + suffix);
      } else {
        assert.ok(page.includes('`' + row.function + '`'), row.function + ': no documented reason');
      }
    }
  }
});

for (const [member, , names, suffixes, example, ratioText] of forms) {
  for (const precision of ['f64', 'f32']) {
    for (const suffix of suffixes) {
      test(`${precision}.${member}${suffix} matches the register example`, () => {
        let args, expected;
        if (suffix === 'F32') {
          args = example;
          expected = m.f32[member](...example.map((v, i) => discrete.has(names[i]) ? v : Math.fround(v)));
        } else if (suffix === 'Ratio') {
          args = [...ratioText.matchAll(/\{num: (-?\d+)n, den: (-?\d+)n\}|(-?\d+)/g)].map((match, i) => {
            if (discrete.has(names[i])) return Number(match[3]);
            const num = BigInt(match[1]), den = BigInt(match[2]);
            // Mix integral bigint inputs with ratio records within the same call.
            return den === 1n ? num : {num, den};
          });
          assert.equal(args.length, names.length);
          expected = m.f64[member](...example);
        } else {
          args = example.map((v, i) => discrete.has(names[i]) ? v : BigInt(Math.trunc(v)));
          // Fractional examples need integral counterparts for the integer-only form.
          expected = () => m.f64[member](...example.map((v, i) => discrete.has(names[i]) ? v : Math.trunc(v)));
        }
        if (typeof expected === 'function') {
          try { expected = expected(); }
          catch (error) {
            assert.throws(() => m[precision][member + suffix](...args), error.constructor);
            return;
          }
        }
        assert.deepEqual(m[precision][member + suffix](...args), expected);
        if (suffix === 'F32') {
          for (const v of Object.values(expected)) assert.ok(Object.is(v, Math.fround(v)));
          assert.throws(() => m[precision][member + suffix](Number.MAX_VALUE, ...args.slice(1)), RangeError);
        } else {
          for (const bad of [9007199254740993n, 1n << 63n, -(1n << 63n) - 1n, {num: 1n, den: 0n}, {num: 9007199254740993n, den: 1n}, {num: 2n, den: 1n << 63n}]) {
            assert.throws(() => m[precision][member + suffix](bad, ...args.slice(1)));
          }
        }
      });
    }
  }
}

test('ratio rounding and integer bounds include negative values and reduced integers', () => {
  const sphere = m.f64.spherePressureRatio;
  for (const [num, den, value] of [[1n, 10n, 0.1], [-1n, 10n, -0.1], [1n, -10n, -0.1], [0n, -1n, -0], [-(1n << 63n), 1n, -(2 ** 63)], [6n, 3n, 2]]) {
    assert.deepEqual(sphere({num, den}, 2n), m.f64.spherePressure(value, 2));
  }
  assert.throws(() => sphere({num: 9007199254740993n, den: 1n}, 2n), RangeError);
  assert.deepEqual(sphere(9007199254740992n, 2n), m.f64.spherePressure(9007199254740992, 2));
  assert.throws(() => sphere(2, 3n), TypeError);
  assert.throws(() => sphere({num: 2n, den: 1}, 3n), RangeError);
  assert.throws(() => m.f64.spherePressureI64({num: 2n, den: 1n}, 3n), TypeError);
});
