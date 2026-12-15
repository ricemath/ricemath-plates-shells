# Excel add-in

## Status

Nothing is published: no AppSource listing and no npm package. The add-in is in this repository and you build it from a checkout. The XLL chain (a native add-in) follows in a separate document, [docs/excel-xll.md](excel-xll.md).

## Functions

The add-in is made of Office.js custom functions in the namespace `PLATESSHELLS`. Every function returns one row of numbers (a matrix that spills into the cells next to it). Only double precision is used. Give every value in one consistent unit system; angles are in radians. The table lists every function, its arguments with units and ranges, and the Rust function of the crate that does the work.

| Excel name | Arguments | Rust function |
|---|---|---|
| `PLATESSHELLS.CIRCULAR` | `e`: Young's modulus in force per area (finite, > 0); `h`: Plate thickness in length (finite, > 0); `nu`: Poisson's ratio (dimensionless, finite); `edge`: Edge number: 0 simply supported, 1 clamped; `a`: Radius in length (finite, > 0); `q`: Pressure in force per area (finite); `r`: Radius of the point in length, in [0, a] | `circular_uniform` |
| `PLATESSHELLS.ANNULAR` | `e`: Young's modulus in force per area (finite, > 0); `h`: Plate thickness in length (finite, > 0); `nu`: Poisson's ratio (dimensionless, finite); `edge`: Edge number: 0 simply supported, 1 clamped; `a`: Outer radius in length (finite, > 0); `b`: Inner radius in length (0 < b < a); `q`: Pressure in force per area (finite); `r`: Radius of the point in length, in [b, a] | `annular_uniform` |
| `PLATESSHELLS.ANNULAR_INNER_LOAD` | `e`: Young's modulus in force per area (finite, > 0); `h`: Plate thickness in length (finite, > 0); `nu`: Poisson's ratio (dimensionless, finite); `edge`: Edge number: 0 simply supported, 1 clamped; `a`: Outer radius in length (finite, > 0); `b`: Inner radius in length (0 < b < a); `p`: Line load in force per length (finite); `r`: Radius of the point in length, in [b, a] | `annular_inner_load` |
| `PLATESSHELLS.CIRCULAR_LOAD` | `e`: Young's modulus in force per area (finite, > 0); `h`: Plate thickness in length (finite, > 0); `nu`: Poisson's ratio (dimensionless, finite); `edge`: Edge number: 0 simply supported, 1 clamped; `a`: Radius in length (finite, > 0); `p`: Point force in force (finite); `r`: Radius of the point in length, in [0, a] | `circular_point` |
| `PLATESSHELLS.CIRCULAR_PATCH` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `edge`: Edge number: 0 simply supported, 1 clamped; `a`: Radius (length), finite > 0; `q`: Pressure (force/area), finite; `c`: Loaded disk radius (length), in (0, a]; `r`: Evaluation radius (length), in [0, a] | `circular_patch` |
| `PLATESSHELLS.CYLINDER_EDGE` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `radius`: Shell radius (length), finite > 0; `m0`: Edge moment per circumference length, finite; `q0`: Edge force per circumference length, finite; `x`: Distance from loaded edge (length), finite >= 0 | `cylinder_edge` |
| `PLATESSHELLS.SPHERICAL_DOME_WEIGHT` | `g`: Shell weight (force/area), finite; `radius`: Shell radius (length), finite > 0; `phi`: Crown angle (rad), finite in [0, pi) | `spherical_dome_weight` |
| `PLATESSHELLS.SPHERICAL_DOME_SNOW` | `s`: Snow load per horizontal area (force/area), finite; `radius`: Shell radius (length), finite > 0; `phi`: Crown angle (rad), finite in [0, pi/2] | `spherical_dome_snow` |
| `PLATESSHELLS.CONICAL_ROOF_WEIGHT` | `g`: Shell weight (force/area), finite; `alpha`: Apex half angle (rad), finite in [0, pi/2); `s`: Distance along generator (length), finite >= 0 | `conical_roof_weight` |
| `PLATESSHELLS.LEVY_SIMPLY_SUPPORTED` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `a`: X side (length), finite > 0; `b`: Y side (length), finite > 0; `q`: Pressure (force/area), finite; `x`: Evaluation x (length), finite in [0, a]; `y`: Evaluation y from middle (length), in [-b/2, b/2]; `terms`: Largest series index, integer in [1, 4294967295] | `levy_simply_supported` |
| `PLATESSHELLS.LEVY_CLAMPED` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `a`: X side (length), finite > 0; `b`: Y side (length), finite > 0; `q`: Pressure (force/area), finite; `x`: Evaluation x (length), finite in [0, a]; `y`: Evaluation y from middle (length), in [-b/2, b/2]; `terms`: Largest series index, integer in [1, 4294967295] | `levy_clamped` |
| `PLATESSHELLS.SPHERE_PRESSURE` | `p`: Pressure (force/area), finite; `radius`: Shell radius (length), finite > 0 | `sphere_pressure` |
| `PLATESSHELLS.CYLINDER_PRESSURE` | `p`: Pressure (force/area), finite; `radius`: Shell radius (length), finite > 0 | `cylinder_pressure` |
| `PLATESSHELLS.CONE_PRESSURE` | `p`: Pressure (force/area), finite; `alpha`: Apex half angle (rad), finite in [0, pi/2); `r0`: Parallel radius (length), finite > 0 | `cone_pressure` |
| `PLATESSHELLS.ELLIPSOID_PRESSURE` | `p`: Pressure (force/area), finite; `a`: Equatorial semi-axis (length), finite > 0; `b`: Polar semi-axis (length), finite > 0; `phi`: Normal angle (rad), finite in [0, pi] | `ellipsoid_pressure` |
| `PLATESSHELLS.TORUS_PRESSURE` | `p`: Pressure (force/area), finite; `a`: Tube radius (length), finite > 0; `r0`: Tube centre radius (length), finite > a; `phi`: Normal angle (rad), finite | `torus_pressure` |
| `PLATESSHELLS.NAVIER_UNIFORM` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `a`: X side (length), finite > 0; `b`: Y side (length), finite > 0; `q`: Pressure (force/area), finite; `x`: Evaluation x (length), finite in [0, a]; `y`: Evaluation y (length), finite in [0, b]; `terms`: Largest series index, integer in [1, 4294967295] | `navier_uniform` |
| `PLATESSHELLS.NAVIER_PATCH` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `a`: X side (length), finite > 0; `b`: Y side (length), finite > 0; `q`: Pressure (force/area), finite; `xi`: Load centre x (length), inside the plate; `eta`: Load centre y (length), inside the plate; `u`: Patch x side (length), > 0; whole patch inside plate; `v`: Patch y side (length), > 0; whole patch inside plate; `x`: Evaluation x (length), finite in [0, a]; `y`: Evaluation y (length), finite in [0, b]; `terms`: Largest series index, integer in [1, 4294967295] | `navier_patch` |
| `PLATESSHELLS.NAVIER_POINT` | `e`: Young's modulus (force/area), finite > 0; `h`: Thickness (length), finite > 0; `nu`: Poisson's ratio, finite in (-1, 0.5]; `a`: X side (length), finite > 0; `b`: Y side (length), finite > 0; `p`: Point force (force), finite; `xi`: Load centre x (length), inside the plate; `eta`: Load centre y (length), inside the plate; `x`: Evaluation x (length), finite in [0, a]; `y`: Evaluation y (length), finite in [0, b]; `terms`: Largest series index, integer in [1, 4294967295] | `navier_point` |

The result columns of each function are in the JSDoc of `excel/src/functions.ts` and in `excel/generated/functions.json`.

## Errors

A refused input is an Excel error, and the hover message tells why.

| Kind of the library | Excel error |
|---|---|
| `invalid_input` | `#NUM!` |
| `no_value` | `#NUM!` |
| any other kind (for example `panic`) | `#VALUE!` |

The message is the kind, the name of the input in brackets and the reason, for example `invalid_input (a): must be finite and greater than 0`. An exception that is not a library error is not changed.

## How it works

- A shared runtime page, `excel/src/functions.html`, loads the WebAssembly module of the crate and associates every function with its name.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by `excel/tools/addin.mjs`. The gate checks that it is up to date.
- The numbers come from the Rust crate through the wasm wrapper in `wasm/js/plates-shells.js`; the add-in has no formulas of its own. See [docs/wasm.md](wasm.md).

## Build and sideload

These steps are owner steps. The gate does not run them.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel accepts.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose `manifest.xml` of the output.

The URLs in the manifest are placeholders. Replace them before you use the add-in outside your own machine. The online check `office-addin-manifest validate` is also an owner check.

## Lint and tests

The gate runs these steps: the check of `functions.json`, the TypeScript check, eslint, prettier, the manifest check, the tests `excel/tests/*.test.ts` under Node over the wasm module (no Excel is needed), and the build of the add-in.

The host tools are in one prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception is one line above the code, with a reason after ` -- `, for example `// eslint-disable-next-line rule-name -- the reason`. Any other form fails the gate.

## Example

`excel/examples/example.ts` shows formulas of several modules and their results as an Excel user sees them. Run it with the module as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_plates_shells_wasm.wasm
```

Output (12 significant digits; `docs.test.ts` keeps it equal to the program):

<!-- expected output of excel/examples/example.ts -->
```text
=PLATESSHELLS.CIRCULAR(200E9, 0.01, 0.3, 1, 1, 1000, 0)
  0.000853125000000  0.00000000000  81.2500000000  81.2500000000  0.00000000000
=PLATESSHELLS.NAVIER_UNIFORM(200E9, 0.01, 0.3, 2, 1, 1000, 0.5, 0.25, 25)
  0.000304983828659  33.9132710626  62.2496670633  -15.2596539295
=PLATESSHELLS.LEVY_SIMPLY_SUPPORTED(200E9, 0.01, 0.3, 2, 1, 1000, 1, 0, 25)
  0.000553025473038  46.3648483631  101.687450800  0.00000000000
=PLATESSHELLS.SPHERE_PRESSURE(1E6, 2)
  1000000.00000  1000000.00000
=PLATESSHELLS.CYLINDER_PRESSURE(1E6, 2)
  1000000.00000  2000000.00000
=PLATESSHELLS.CIRCULAR(200E9, 0.01, 0.3, 1, -1, 1000, 0)
  #NUM! invalid_input (a): must be finite and greater than 0
a library panic (simulated)
  #VALUE! panic: internal error
```

Source:

```ts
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
```
