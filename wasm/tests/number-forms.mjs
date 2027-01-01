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
