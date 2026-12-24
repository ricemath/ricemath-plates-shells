import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/plates-shells.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as unc from "../src/functions_u.ts";

type Fn = (...args: number[]) => (number | string)[][];
const wasm = process.env.RICEMATH_PLATES_SHELLS_WASM;
assert.ok(wasm, "RICEMATH_PLATES_SHELLS_WASM is not set");
setEngine(await load(readFileSync(wasm)));
const all = (name: string, from: object): Fn => {
  const fn = (from as Record<string, Fn | undefined>)[name];
  assert.ok(fn, `missing function ${name}`);
  return fn;
};

// Reference name, the plain function and the _U function of the add-in.
const names = new Map([
  ["circular_uniform", ["circular", "circular_u"]],
  ["annular_uniform", ["annular", "annular_u"]],
  ["annular_inner_load", ["annular_inner_load", "annular_inner_load_u"]],
  ["circular_point", ["circular_load", "circular_load_u"]],
  ["circular_patch", ["circular_patch", "circular_patch_u"]],
  ["spherical_dome_weight", ["spherical_dome_weight", "spherical_dome_weight_u"]],
  ["spherical_dome_snow", ["spherical_dome_snow", "spherical_dome_snow_u"]],
  ["conical_roof_weight", ["conical_roof_weight", "conical_roof_weight_u"]],
  ["sphere_pressure", ["sphere_pressure", "sphere_pressure_u"]],
  ["cylinder_pressure", ["cylinder_pressure", "cylinder_pressure_u"]],
  ["cone_pressure", ["cone_pressure", "cone_pressure_u"]],
  ["ellipsoid_pressure", ["ellipsoid_pressure", "ellipsoid_pressure_u"]],
  ["torus_pressure", ["torus_pressure", "torus_pressure_u"]],
]);
const plates = new Set([
  "circular_uniform",
  "annular_uniform",
  "annular_inner_load",
  "circular_point",
  "circular_patch",
]);

function close(got: number, want: number, what: string): void {
  assert.ok(
    Math.abs(got - want) <= 1e-9 * Math.abs(want) + 1e-15,
    `${what}: ${String(got)} vs ${String(want)}`,
  );
}
function list(text: string | undefined): number[] {
  return (text ?? "").split(",").map(Number);
}

await test("the _U functions agree with the reference table; the value has the plain bits", () => {
  const table = new URL("../../tests/data/uncertain_reference.tsv", import.meta.url);
  const lines = readFileSync(table, "utf8")
    .split("\n")
    .filter(
      (l) =>
        l !== "" && !l.startsWith("#") && !l.startsWith("function\t") && !l.startsWith("plate\t"),
    );
  let used = 0;
  for (const line of lines) {
    const c = line.split("\t");
    const pair = names.get(c[0] ?? "");
    if (pair === undefined) continue;
    const values = list(c[2]);
    const sds = list(c[3]);
    if (plates.has(c[0] ?? "")) values.splice(3, 0, c[1] === "clamped" ? 1 : 0);
    const plainRows = all(pair[0] ?? "", plain)(...values);
    const rows = all(pair[1] ?? "", unc)(...values, ...sds);
    const index = Number(c[4]);
    const row = rows[index] ?? [];
    assert.equal(Object.is(row[0], plainRows[0]?.[index]), true, `value bits ${c[0] ?? ""}`);
    close(row[1] as number, Number(c[7]), `${c[0] ?? ""} std_dev`);
    used += 1;
  }
  assert.ok(used > 40);
});

await test("an empty std_dev counts as 0, and all exact inputs give std_dev 0", () => {
  const rows = unc.sphere_pressure_u(7.1, 2.3, 0, 0);
  assert.equal(rows.length, 2);
  assert.equal(rows[0]?.[1], 0);
  const blank = unc.sphere_pressure_u(7.1, 2.3, "" as unknown as number, "" as unknown as number);
  assert.deepEqual(blank, rows);
});

await test("a negative std_dev is refused with an error that names std_dev", () => {
  assert.throws(() => unc.sphere_pressure_u(7.1, 2.3, -1, 0), /#NUM!.*std_dev/);
});

await test("near a limit the note cell holds the warning that names the input", () => {
  const warn = console.warn;
  console.warn = (): void => undefined;
  try {
    const rows = unc.spherical_dome_weight_u(7.1, 2.3, 0.001, 0, 0, 0.01);
    assert.match(String(rows[0]?.[2]), /near_limit: phi/);
    assert.equal(typeof rows[0]?.[0], "number");
  } finally {
    console.warn = warn;
  }
});
