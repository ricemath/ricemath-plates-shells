import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, PlatesShellsError } from "../../wasm/js/plates-shells.js";
import type { RoundResult } from "../../wasm/js/plates-shells.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { annular, annular_inner_load, circular, circular_load } from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_PLATES_SHELLS_WASM;

function bits(rows: number[][]): string[] {
  return rows.flat().map((n) => new BigUint64Array(new Float64Array([n]).buffer).join(""));
}

function expected(r: RoundResult): number[][] {
  return [[r.w, r.slope, r.mr, r.mt, r.shear]];
}

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions equal the wrapper f64 members bit for bit", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_PLATES_SHELLS_WASM is not set");
  const lib = await load(await readFile(wasmPath));
  setEngine(lib);
  const f = lib.f64;
  const E = 200e9;
  assert.deepEqual(
    bits(circular(E, 0.01, 0.3, 1, 1, 1000, 0.5)),
    bits(expected(f.circularUniform(E, 0.01, 0.3, 1, 1, 1000, 0.5))),
  );
  assert.deepEqual(
    bits(annular(E, 0.01, 0.3, 0, 1, 0.3, 1000, 0.6)),
    bits(expected(f.annularUniform(E, 0.01, 0.3, 0, 1, 0.3, 1000, 0.6))),
  );
  assert.deepEqual(
    bits(annular_inner_load(E, 0.01, 0.3, 1, 1, 0.3, 50, 0.6)),
    bits(expected(f.annularInnerLoad(E, 0.01, 0.3, 1, 1, 0.3, 50, 0.6))),
  );
  assert.deepEqual(
    bits(circular_load(E, 0.01, 0.3, 0, 1, 50, 0.5)),
    bits(expected(f.circularPoint(E, 0.01, 0.3, 0, 1, 50, 0.5))),
  );
});

await test("an invalid input throws #NUM! naming the input", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_PLATES_SHELLS_WASM is not set");
  setEngine(await load(await readFile(wasmPath)));
  assert.throws(() => circular(200e9, 0.01, 0.3, 1, -1, 1000, 0.5), /#NUM!.*\(a\)/);
  assert.equal(
    call(() => 7),
    7,
  );
  assert.throws(
    () =>
      call(() => {
        throw new TypeError("x");
      }),
    TypeError,
  );
});

await test("error kinds and the custom factory preserve Excel codes and details", (): void => {
  const seen: string[] = [];
  setErrorFactory((code, message): Error => {
    seen.push(code);
    return new RangeError(`${code} ${message}`);
  });
  try {
    for (const [kind, code] of [
      ["invalid_input", "#NUM!"],
      ["no_value", "#NUM!"],
      ["panic", "#VALUE!"],
    ] as const) {
      assert.throws(
        () =>
          call(() => {
            throw new PlatesShellsError(999, kind, "r", "detail");
          }),
        (error: unknown): boolean =>
          error instanceof RangeError && error.message === `${code} ${kind} (r): detail`,
      );
    }
    assert.deepEqual(seen, ["#NUM!", "#NUM!", "#VALUE!"]);
  } finally {
    setErrorFactory((code, message): Error => new Error(`${code} ${message}`));
  }
});
