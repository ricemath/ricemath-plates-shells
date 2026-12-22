# Excel functions for plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1675 chars by kit>>

## What this page is

`ricemath-plates-shells` does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the p <<cut 128 chars by kit>>

This page shows the Excel add-in. It gives you worksheet functions in the namespace `PLATESSHELLS`. You type a function in a cell, and the result spills into the cells to the right. Use one system of units for all inputs, for example newton <<cut 77 chars by kit>>

## Install

**Supported versions.** The add-in needs an Excel that supports the requirement sets `CustomFunctionsRuntime` 1.1 and `SharedRuntime` 1.1. The manifest of the add-in asks for them. Nothing is published: there is no AppSource listing and no  <<cut 69 chars by kit>>

**Two kinds of Excel add-in.** The two kinds work in different ways:

- An **Office.js add-in** is a web page with JavaScript that Excel loads. It runs in Excel on Windows, Mac and the web. This page is about this kind. The numbers come from the WebAssembly module of the library. The add-in has no formulas of <<cut 9 chars by kit>>
- An **XLL add-in** is a native file that Excel loads from your disk. It runs only in Excel on Windows. It is described in a separate document, [docs/excel-xll.md](excel-xll.md).

**Build and sideload.** These steps are owner steps. The gate does not run them.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel accepts.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose `manifest.xml` of the output.

The URLs in the manifest are placeholders. Replace them before you use the add-in outside your own machine. The online check `office-addin-manifest validate` is also an owner check.

**Use.** After the upload, type the formula in a cell. No import line is needed. For example: `=PLATESSHELLS.SPHERE_PRESSURE(1E6, 2)`.

## Quick start

**Step 1.** Type this formula in a cell:

```text
=PLATESSHELLS.CIRCULAR(200E9, 0.01, 0.3, 1, 1, 1000, 0)
```

The result spills into five cells: the deflection, the slope, two moments and the shear force of a clamped steel plate of radius 1 m and thickness 10 mm under 1000 Pa, at its centre.

**Step 2.** The program below does the same on the command line, without Excel. It runs the same functions over the WebAssembly module. Run it with the module as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_plates_shells_wasm.wasm
```

Output (12 significant digits; the test `excel/tests/docs.test.ts` keeps it equal to the program):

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

**Catch an error.** A refused input is an Excel error. In a cell you see `#NUM!`. In a program the call throws an `Error`. The short program below shows it:

```ts
try {
  circular(200e9, 0.01, 0.3, 1, -1, 1000, 0); // radius -1 is not allowed
} catch (error) {
  console.log(error instanceof Error ? error.message : String(error));
}
```

It prints:

```text
#NUM! invalid_input (a): must be finite and greater than 0
```

## Functions

Every function returns one row of numbers. The row spills into the cells next to the formula. The table lists every function. The sections after it explain each function.

| Excel function | Short description |
|---|---|
| [`PLATESSHELLS.CIRCULAR`](#circularuniform-platesshellscircular) | Solid circular plate under a uniform pressure |
| [`PLATESSHELLS.ANNULAR`](#annularuniform-platesshellsannular) | Annular plate under a uniform pressure |
| [`PLATESSHELLS.ANNULAR_INNER_LOAD`](#annularinnerload-platesshellsannularinnerload) | Annular plate under a line load on the inner edge |
| [`PLATESSHELLS.CIRCULAR_LOAD`](#circularpoint-platesshellscircularload) | Solid circular plate under a central point force |
| [`PLATESSHELLS.CIRCULAR_PATCH`](#circularpatch-platesshellscircularpatch) | Central disk pressure on a circular plate |
| [`PLATESSHELLS.CYLINDER_EDGE`](#cylinderedge-platesshellscylinderedge) | Long cylinder bending under edge loads |
| [`PLATESSHELLS.SPHERICAL_DOME_WEIGHT`](#sphericaldomeweight-platesshellssphericaldomeweight) | Spherical dome membrane forces under shell weight |
| [`PLATESSHELLS.SPHERICAL_DOME_SNOW`](#sphericaldomesnow-platesshellssphericaldomesnow) | Spherical dome membrane forces under snow |
| [`PLATESSHELLS.CONICAL_ROOF_WEIGHT`](#conicalroofweight-platesshellsconicalroofweight) | Conical roof membrane forces under shell weight |
| [`PLATESSHELLS.LEVY_SIMPLY_SUPPORTED`](#levysimplysupported-platesshellslevysimplysupported) | Uniform pressure with all edges simply supported, Levy sum |
| [`PLATESSHELLS.LEVY_CLAMPED`](#levyclamped-platesshellslevyclamped) | Uniform pressure with the two y edges clamped, Levy sum |
| [`PLATESSHELLS.SPHERE_PRESSURE`](#spherepressure-platesshellsspherepressure) | Spherical shell membrane forces under internal pressure |
| [`PLATESSHELLS.CYLINDER_PRESSURE`](#cylinderpressure-platesshellscylinderpressure) | Closed cylinder membrane forces under internal pressure |
| [`PLATESSHELLS.CONE_PRESSURE`](#conepressure-platesshellsconepressure) | Conical shell membrane forces under internal pressure |
| [`PLATESSHELLS.ELLIPSOID_PRESSURE`](#ellipsoidpressure-platesshellsellipsoidpressure) | Ellipsoid membrane forces under internal pressure |
| [`PLATESSHELLS.TORUS_PRESSURE`](#toruspressure-platesshellstoruspressure) | Torus membrane forces under internal pressure |
| [`PLATESSHELLS.NAVIER_UNIFORM`](#navieruniform-platesshellsnavieruniform) | Uniform pressure on a simply supported plate, Navier sum |
| [`PLATESSHELLS.NAVIER_PATCH`](#navierpatch-platesshellsnavierpatch) | Patch pressure on a simply supported plate, Navier sum |
| [`PLATESSHELLS.NAVIER_POINT`](#navierpoint-platesshellsnavierpoint) | Point force on a simply supported plate, Navier sum |

### `circular_uniform` (`PLATESSHELLS.CIRCULAR`)

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Call:** `=PLATESSHELLS.CIRCULAR(e, h, nu, edge, a, q, r)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus in force per area (finite, > 0) | finite, > 0 |
| `h` | number | length | Plate thickness in length (finite, > 0) | finite, > 0 |
| `nu` | number | none | Poisson's ratio (dimensionless, finite) | dimensionless, finite |
| `edge` | number | none | Edge number: 0 simply supported, 1 clamped | 0 or 1 |
| `a` | number | length | Radius in length (finite, > 0) | finite, > 0 |
| `q` | number | force/area | Pressure in force per area (finite) | finite |
| `r` | number | length | Radius of the point in length, in [0, a] | a] |

**Result:** one row of 5 numbers. The columns are w (length), slope (rad), mr and mt (moment per length), shear (force per length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number  <<cut 167 chars by kit>>

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CIRCULAR(200E9, 0.01, 0.3, 1, 1, 1000, 0)
```

The row of the result (12 significant digits):

```text
0.000853125000000  0.00000000000  81.2500000000  81.2500000000  0.00000000000
```

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `annular_uniform` (`PLATESSHELLS.ANNULAR`)

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Call:** `=PLATESSHELLS.ANNULAR(e, h, nu, edge, a, b, q, r)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus in force per area (finite, > 0) | finite, > 0 |
| `h` | number | length | Plate thickness in length (finite, > 0) | finite, > 0 |
| `nu` | number | none | Poisson's ratio (dimensionless, finite) | dimensionless, finite |
| `edge` | number | none | Edge number: 0 simply supported, 1 clamped | 0 or 1 |
| `a` | number | radian | Outer radius in length (finite, > 0) | finite, > 0 |
| `b` | number | radian | Inner radius in length (0 < b < a) | 0 < b < a |
| `q` | number | force/area | Pressure in force per area (finite) | finite |
| `r` | number | length | Radius of the point in length, in [b, a] | a] |

**Result:** one row of 5 numbers. The columns are w (length), slope (rad), mr and mt (moment per length), shear (force per length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside <<cut 204 chars by kit>>

**Example:** Type this formula in
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 36089 bytes)
