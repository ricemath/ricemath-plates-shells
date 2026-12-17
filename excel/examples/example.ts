import { readFile } from "node:fs/promises";
import { load, PlatesShellsError } from "../../wasm/js/plates-shells.js";
import { call, setEngine } from "../src/engine.ts";
import {
  circular,
  cylinder_pressure,
  levy_simply_supported,
  navier_uniform,
  sphere_pressure,
} from "../src/functions.ts";

const modulePath = process.argv[2];
if (modulePath === undefined) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(await readFile(modulePath)));

type Cell = () => number[][];

const cells: [string, Cell][] = [
  [
    "=PLATESSHELLS.CIRCULAR(200E9, 0.01, 0.3, 1, 1, 1000, 0)",
    () => circular(200e9, 0.01, 0.3, 1, 1, 1000, 0),
  ],
  [
    "=PLATESSHELLS.NAVIER_UNIFORM(200E9, 0.01, 0.3, 2, 1, 1000, 0.5, 0.25, 25)",
    () => navier_uniform(200e9, 0.01, 0.3, 2, 1, 1000, 0.5, 0.25, 25),
  ],
  [
    "=PLATESSHELLS.LEVY_SIMPLY_SUPPORTED(200E9, 0.01, 0.3, 2, 1, 1000, 1, 0, 25)",
    () => levy_simply_supported(200e9, 0.01, 0.3, 2, 1, 1000, 1, 0, 25),
  ],
  ["=PLATESSHELLS.SPHERE_PRESSURE(1E6, 2)", () => sphere_pressure(1e6, 2)],
  ["=PLATESSHELLS.CYLINDER_PRESSURE(1E6, 2)", () => cylinder_pressure(1e6, 2)],
  [
    "=PLATESSHELLS.CIRCULAR(200E9, 0.01, 0.3, 1, -1, 1000, 0)",
    () => circular(200e9, 0.01, 0.3, 1, -1, 1000, 0),
  ],
  [
    "a library panic (simulated)",
    () =>
      call((): number[][] => {
        throw new PlatesShellsError(3, "panic", "", "internal error");
      }),
  ],
];

for (const [formula, run] of cells) {
  try {
    const values = run()
      .flat()
      .map((n: number): string => n.toPrecision(12));
    console.log(`${formula}\n  ${values.join("  ")}`);
  } catch (error) {
    console.log(`${formula}\n  ${error instanceof Error ? error.message : String(error)}`);
  }
}
