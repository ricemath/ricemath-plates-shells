# Excel functions for plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

## What this page is

`ricemath-plates-shells` does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it.

This page shows the Excel add-in. It gives you worksheet functions in the namespace `PLATESSHELLS`. You type a function in a cell, and the result spills into the cells to the right. Use one system of units for all inputs, for example newtons and metres. The results are then in the same system. Angles are in radians.

## Install

**Supported versions.** The add-in needs an Excel that supports the requirement sets `CustomFunctionsRuntime` 1.1 and `SharedRuntime` 1.1. The manifest of the add-in asks for them. Nothing is published: there is no AppSource listing and no npm package. You build the add-in from a checkout of this repository.

**Two kinds of Excel add-in.** The two kinds work in different ways:

- An **Office.js add-in** is a web page with JavaScript that Excel loads. It runs in Excel on Windows, Mac and the web. This page is about this kind. The numbers come from the WebAssembly module of the library. The add-in has no formulas of its own.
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

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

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

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.ANNULAR(200E9, 0.01, 0.3, 0, 1, 0.2, 1000, 0.5)
```

The row of the result (12 significant digits):

```text
0.00275117915798  -0.00481140345985  123.541923260  197.442692307  -210.000000000
```

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load` (`PLATESSHELLS.ANNULAR_INNER_LOAD`)

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Call:** `=PLATESSHELLS.ANNULAR_INNER_LOAD(e, h, nu, edge, a, b, p, r)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus in force per area (finite, > 0) | finite, > 0 |
| `h` | number | length | Plate thickness in length (finite, > 0) | finite, > 0 |
| `nu` | number | none | Poisson's ratio (dimensionless, finite) | dimensionless, finite |
| `edge` | number | none | Edge number: 0 simply supported, 1 clamped | 0 or 1 |
| `a` | number | radian | Outer radius in length (finite, > 0) | finite, > 0 |
| `b` | number | radian | Inner radius in length (0 < b < a) | 0 < b < a |
| `p` | number | force/length | Line load in force per length (finite) | finite |
| `r` | number | length | Radius of the point in length, in [b, a] | a] |

**Result:** one row of 5 numbers. The columns are w (length), slope (rad), mr and mt (moment per length), shear (force per length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.ANNULAR_INNER_LOAD(200E9, 0.01, 0.3, 0, 1, 0.2, 500, 0.5)
```

The row of the result (12 significant digits):

```text
0.00108794883424  -0.00220244196648  25.4471913007  81.0488896061  -159.154943092
```

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `circular_point` (`PLATESSHELLS.CIRCULAR_LOAD`)

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Call:** `=PLATESSHELLS.CIRCULAR_LOAD(e, h, nu, edge, a, p, r)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus in force per area (finite, > 0) | finite, > 0 |
| `h` | number | length | Plate thickness in length (finite, > 0) | finite, > 0 |
| `nu` | number | none | Poisson's ratio (dimensionless, finite) | dimensionless, finite |
| `edge` | number | none | Edge number: 0 simply supported, 1 clamped | 0 or 1 |
| `a` | number | length | Radius in length (finite, > 0) | finite, > 0 |
| `p` | number | force | Point force in force (finite) | finite |
| `r` | number | length | Radius of the point in length, in [0, a] | a] |

**Result:** one row of 5 numbers. The columns are w (length), slope (rad), mr and mt (moment per length), shear (force per length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CIRCULAR_LOAD(200E9, 0.01, 0.3, 1, 1, 1000, 0.5)
```

The row of the result (12 significant digits):

```text
0.000438214872191  -0.00150583797104  -7.87090149634  47.8333285858  -318.309886184
```

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch` (`PLATESSHELLS.CIRCULAR_PATCH`)

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Call:** `=PLATESSHELLS.CIRCULAR_PATCH(e, h, nu, edge, a, q, c, r)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `edge` | number | none | Edge number: 0 simply supported, 1 clamped | 0 or 1 |
| `a` | number | length | Radius (length), finite > 0 | finite > 0 |
| `q` | number | force/area | Pressure (force/area), finite | finite |
| `c` | number | radian | Loaded disk radius (length), in (0, a] | a] |
| `r` | number | radian | Evaluation radius (length), in [0, a] | a] |

**Result:** one row of 5 numbers. The columns are w (length), slope (rad), mr, mt (moment/length), shear (force/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CIRCULAR_PATCH(200E9, 0.01, 0.3, 0, 1, 1000, 0.3, 0.5)
```

The row of the result (12 significant digits):

```text
0.000453536475331  -0.000835541280659  21.3376800314  34.2526800314  -90.0000000000
```

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `cylinder_edge` (`PLATESSHELLS.CYLINDER_EDGE`)

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Call:** `=PLATESSHELLS.CYLINDER_EDGE(e, h, nu, radius, m0, q0, x)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `radius` | number | radian | Shell radius (length), finite > 0 | finite > 0 |
| `m0` | number | moment/length | Edge moment per circumference length, finite | finite |
| `q0` | number | length | Edge force per circumference length, finite | finite |
| `x` | number | length | Distance from loaded edge (length), finite >= 0 | finite >= 0 |

**Result:** one row of 4 numbers. The columns are w (length), slope (rad), mx (moment/length), qx (force/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CYLINDER_EDGE(200E9, 0.01, 0.3, 1, 100, 0, 0.1)
```

The row of the result (12 significant digits):

```text
0.00000309798524542  0.0000330699174339  34.3206667947  -682.172263790
```

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

### `spherical_dome_weight` (`PLATESSHELLS.SPHERICAL_DOME_WEIGHT`)

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Call:** `=PLATESSHELLS.SPHERICAL_DOME_WEIGHT(g, radius, phi)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number | force/area | Shell weight (force/area), finite | finite |
| `radius` | number | radian | Shell radius (length), finite > 0 | finite > 0 |
| `phi` | number | radian | Crown angle (rad), finite in [0, pi) | pi) |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.SPHERICAL_DOME_WEIGHT(2400, 10, 0.5)
```

The row of the result (12 significant digits):

```text
-12782.3939608  -8279.58752457
```

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow` (`PLATESSHELLS.SPHERICAL_DOME_SNOW`)

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Call:** `=PLATESSHELLS.SPHERICAL_DOME_SNOW(s, radius, phi)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | force/area | Snow load per horizontal area (force/area), finite | finite |
| `radius` | number | radian | Shell radius (length), finite > 0 | finite > 0 |
| `phi` | number | radian | Crown angle (rad), finite in [0, pi/2] | pi/2] |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.SPHERICAL_DOME_SNOW(1000, 10, 0.5)
```

The row of the result (12 significant digits):

```text
-5000.00000000  -2701.51152934
```

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight` (`PLATESSHELLS.CONICAL_ROOF_WEIGHT`)

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Call:** `=PLATESSHELLS.CONICAL_ROOF_WEIGHT(g, alpha, s)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number | force/area | Shell weight (force/area), finite | finite |
| `alpha` | number | radian | Apex half angle (rad), finite in [0, pi/2) | pi/2) |
| `s` | number | length | Distance along generator (length), finite >= 0 | finite >= 0 |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CONICAL_ROOF_WEIGHT(2400, 0.6, 5)
```

The row of the result (12 significant digits):

```text
-7269.76988707  -4635.51239523
```

**Method:** It uses the balance of forces of a thin cone with no bending.

### `levy_simply_supported` (`PLATESSHELLS.LEVY_SIMPLY_SUPPORTED`)

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Call:** `=PLATESSHELLS.LEVY_SIMPLY_SUPPORTED(e, h, nu, a, b, q, x, y, terms)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `a` | number | length | X side (length), finite > 0 | finite > 0 |
| `b` | number | length | Y side (length), finite > 0 | finite > 0 |
| `q` | number | force/area | Pressure (force/area), finite | finite |
| `x` | number | length | Evaluation x (length), finite in [0, a] | a] |
| `y` | number | length | Evaluation y from middle (length), in [-b/2, b/2] | b/2] |
| `terms` | whole number | none | Largest series index, integer in [1, 4294967295] | 4294967295] |

**Result:** one row of 4 numbers. The columns are w (length), mx, my, mxy (moment/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.LEVY_SIMPLY_SUPPORTED(200E9, 0.01, 0.3, 2, 1, 1000, 1, 0, 25)
```

The row of the result (12 significant digits):

```text
0.000553025473038  46.3648483631  101.687450800  0.00000000000
```

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped` (`PLATESSHELLS.LEVY_CLAMPED`)

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Call:** `=PLATESSHELLS.LEVY_CLAMPED(e, h, nu, a, b, q, x, y, terms)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `a` | number | length | X side (length), finite > 0 | finite > 0 |
| `b` | number | length | Y side (length), finite > 0 | finite > 0 |
| `q` | number | force/area | Pressure (force/area), finite | finite |
| `x` | number | length | Evaluation x (length), finite in [0, a] | a] |
| `y` | number | length | Evaluation y from middle (length), in [-b/2, b/2] | b/2] |
| `terms` | whole number | none | Largest series index, integer in [1, 4294967295] | 4294967295] |

**Result:** one row of 4 numbers. The columns are w (length), mx, my, mxy (moment/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.LEVY_CLAMPED(200E9, 0.01, 0.3, 2, 1, 1000, 1, 0, 25)
```

The row of the result (12 significant digits):

```text
0.000142550421950  14.1862230755  42.0672727487  0.00000000000
```

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure` (`PLATESSHELLS.SPHERE_PRESSURE`)

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Call:** `=PLATESSHELLS.SPHERE_PRESSURE(p, radius)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | force/area | Pressure (force/area), finite | finite |
| `radius` | number | radian | Shell radius (length), finite > 0 | finite > 0 |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `p` is not finite. It also fails when `radius` is not finite or not more than 0. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.SPHERE_PRESSURE(1E6, 2)
```

The row of the result (12 significant digits):

```text
1000000.00000  1000000.00000
```

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure` (`PLATESSHELLS.CYLINDER_PRESSURE`)

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Call:** `=PLATESSHELLS.CYLINDER_PRESSURE(p, radius)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | force/area | Pressure (force/area), finite | finite |
| `radius` | number | radian | Shell radius (length), finite > 0 | finite > 0 |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `p` is not finite. It also fails when `radius` is not finite or not more than 0. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CYLINDER_PRESSURE(1E6, 2)
```

The row of the result (12 significant digits):

```text
1000000.00000  2000000.00000
```

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure` (`PLATESSHELLS.CONE_PRESSURE`)

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Call:** `=PLATESSHELLS.CONE_PRESSURE(p, alpha, r0)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | force/area | Pressure (force/area), finite | finite |
| `alpha` | number | radian | Apex half angle (rad), finite in [0, pi/2) | pi/2) |
| `r0` | number | radian | Parallel radius (length), finite > 0 | finite > 0 |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.CONE_PRESSURE(1E6, 0.5, 2)
```

The row of the result (12 significant digits):

```text
1139493.92732  2278987.85465
```

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure` (`PLATESSHELLS.ELLIPSOID_PRESSURE`)

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Call:** `=PLATESSHELLS.ELLIPSOID_PRESSURE(p, a, b, phi)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | force/area | Pressure (force/area), finite | finite |
| `a` | number | length | Equatorial semi-axis (length), finite > 0 | finite > 0 |
| `b` | number | length | Polar semi-axis (length), finite > 0 | finite > 0 |
| `phi` | number | radian | Normal angle (rad), finite in [0, pi] | pi] |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.ELLIPSOID_PRESSURE(1E6, 2, 1, 0.5)
```

The row of the result (12 significant digits):

```text
1538667.97910  477684.796059
```

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure` (`PLATESSHELLS.TORUS_PRESSURE`)

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Call:** `=PLATESSHELLS.TORUS_PRESSURE(p, a, r0, phi)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | force/area | Pressure (force/area), finite | finite |
| `a` | number | radian | Tube radius (length), finite > 0 | finite > 0 |
| `r0` | number | radian | Tube centre radius (length), finite > a | finite > a |
| `phi` | number | radian | Normal angle (rad), finite | finite |

**Result:** one row of 2 numbers. The columns are n_meridian, n_hoop (force/length, tension positive).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.TORUS_PRESSURE(1E6, 0.5, 2, 0.5)
```

The row of the result (12 significant digits):

```text
473242.911704  250000.000000
```

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `navier_uniform` (`PLATESSHELLS.NAVIER_UNIFORM`)

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Call:** `=PLATESSHELLS.NAVIER_UNIFORM(e, h, nu, a, b, q, x, y, terms)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `a` | number | length | X side (length), finite > 0 | finite > 0 |
| `b` | number | length | Y side (length), finite > 0 | finite > 0 |
| `q` | number | force/area | Pressure (force/area), finite | finite |
| `x` | number | length | Evaluation x (length), finite in [0, a] | a] |
| `y` | number | length | Evaluation y (length), finite in [0, b] | b] |
| `terms` | whole number | none | Largest series index, integer in [1, 4294967295] | 4294967295] |

**Result:** one row of 4 numbers. The columns are w (length), mx, my, mxy (moment/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.NAVIER_UNIFORM(200E9, 0.01, 0.3, 2, 1, 1000, 0.5, 0.25, 25)
```

The row of the result (12 significant digits):

```text
0.000304983828659  33.9132710626  62.2496670633  -15.2596539295
```

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch` (`PLATESSHELLS.NAVIER_PATCH`)

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Call:** `=PLATESSHELLS.NAVIER_PATCH(e, h, nu, a, b, q, xi, eta, u, v, x, y, terms)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `a` | number | length | X side (length), finite > 0 | finite > 0 |
| `b` | number | length | Y side (length), finite > 0 | finite > 0 |
| `q` | number | force/area | Pressure (force/area), finite | finite |
| `xi` | number | length | Load centre x (length), inside the plate | inside the plate |
| `eta` | number | length | Load centre y (length), inside the plate | inside the plate |
| `u` | number | length | Patch x side (length), > 0; whole patch inside plate | > 0; whole patch inside plate |
| `v` | number | length | Patch y side (length), > 0; whole patch inside plate | > 0; whole patch inside plate |
| `x` | number | length | Evaluation x (length), finite in [0, a] | a] |
| `y` | number | length | Evaluation y (length), finite in [0, b] | b] |
| `terms` | whole number | none | Largest series index, integer in [1, 4294967295] | 4294967295] |

**Result:** one row of 4 numbers. The columns are w (length), mx, my, mxy (moment/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.NAVIER_PATCH(200E9, 0.01, 0.3, 2, 1, 1000, 1, 0.5, 0.4, 0.2, 0.8, 0.3, 25)
```

The row of the result (12 significant digits):

```text
0.0000455835441379  5.25950591808  8.16605522746  -2.04635309508
```

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point` (`PLATESSHELLS.NAVIER_POINT`)

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Call:** `=PLATESSHELLS.NAVIER_POINT(e, h, nu, a, b, p, xi, eta, x, y, terms)`. The result spills to the right, so keep the cells next to the formula empty.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force/area | Young's modulus (force/area), finite > 0 | finite > 0 |
| `h` | number | length | Thickness (length), finite > 0 | finite > 0 |
| `nu` | number | none | Poisson's ratio, finite in (-1, 0.5] | 0.5] |
| `a` | number | length | X side (length), finite > 0 | finite > 0 |
| `b` | number | length | Y side (length), finite > 0 | finite > 0 |
| `p` | number | force | Point force (force), finite | finite |
| `xi` | number | length | Load centre x (length), inside the plate | inside the plate |
| `eta` | number | length | Load centre y (length), inside the plate | inside the plate |
| `x` | number | length | Evaluation x (length), finite in [0, a] | a] |
| `y` | number | length | Evaluation y (length), finite in [0, b] | b] |
| `terms` | whole number | none | Largest series index, integer in [1, 4294967295] | 4294967295] |

**Result:** one row of 4 numbers. The columns are w (length), mx, my, mxy (moment/length).

**Errors:** The cell shows `#NUM!` and the hover message tells why. `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. To fix it, change the input that the message names, so that it is inside the limits of the table. An error of another kind, for example a panic, shows `#VALUE!`.

**Example:** Type this formula in a cell:

```text
=PLATESSHELLS.NAVIER_POINT(200E9, 0.01, 0.3, 2, 1, 1000, 1, 0.5, 0.8, 0.3, 25)
```

The row of the result (12 significant digits):

```text
0.000590947550190  61.9496206426  104.819496411  -32.0175849176
```

**Method:** It adds the terms of a double sine series with the load of one force.

### `annular_uniform_edges` (`PLATESSHELLS.ANNULAR_UNIFORM_EDGES`)

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**Call:** `=PLATESSHELLS.ANNULAR_UNIFORM_EDGES(e, h, nu, inner, outer, a, b, q, r)`.

**Inputs:** Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Use one consistent unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | consistent units | e | finite; limits above |
| `h` | number | consistent units | h | finite; limits above |
| `nu` | number | consistent units | nu | finite; limits above |
| `inner` | number | consistent units | inner | edge code above |
| `outer` | number | consistent units | outer | edge code above |
| `a` | number | consistent units | a | finite; limits above |
| `b` | number | consistent units | b | finite; limits above |
| `q` | number | consistent units | q | finite; limits above |
| `r` | number | consistent units | r | finite; limits above |

**Result:** A spilling row: w, slope, mr, mt, shear. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length. Excel uses double precision.

**Errors:** Invalid material, geometry, edge codes or term counts produce `#NUM!` with the input name.

**Example:** This call gives the following first cell of the result row:

```text
=PLATESSHELLS.ANNULAR_UNIFORM_EDGES(12, 1, 0.3, 1, 3, 1, 0.2, 1, 0.5)
```

```text
0.0132129412
```

**Method:** Calls the Rust expansion formula through WebAssembly.

### `annular_ring` (`PLATESSHELLS.ANNULAR_RING`)

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Call:** `=PLATESSHELLS.ANNULAR_RING(e, h, nu, inner, outer, a, b, p, c, r)`.

**Inputs:** Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Use one consistent unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | consistent units | e | finite; limits above |
| `h` | number | consistent units | h | finite; limits above |
| `nu` | number | consistent units | nu | finite; limits above |
| `inner` | number | consistent units | inner | edge code above |
| `outer` | number | consistent units | outer | edge code above |
| `a` | number | consistent units | a | finite; limits above |
| `b` | number | consistent units | b | finite; limits above |
| `p` | number | consistent units | p | finite; limits above |
| `c` | number | consistent units | c | finite; limits above |
| `r` | number | consistent units | r | finite; limits above |

**Result:** A spilling row: w, slope, mr, mt, shear. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length. Excel uses double precision.

**Errors:** Invalid material, geometry, edge codes or term counts produce `#NUM!` with the input name.

**Example:** This call gives the following first cell of the result row:

```text
=PLATESSHELLS.ANNULAR_RING(12, 1, 0.3, 1, 3, 1, 0.2, 1, 0.6, 0.5)
```

```text
0.0037226879
```

**Method:** Calls the Rust expansion formula through WebAssembly.

### `levy_edges_uniform` (`PLATESSHELLS.LEVY_EDGES_UNIFORM`)

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**Call:** `=PLATESSHELLS.LEVY_EDGES_UNIFORM(e, h, nu, lower, upper, a, b, q, x, y, terms)`.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Use one consistent unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | consistent units | e | finite; limits above |
| `h` | number | consistent units | h | finite; limits above |
| `nu` | number | consistent units | nu | finite; limits above |
| `lower` | number | consistent units | lower | edge code above |
| `upper` | number | consistent units | upper | edge code above |
| `a` | number | consistent units | a | finite; limits above |
| `b` | number | consistent units | b | finite; limits above |
| `q` | number | consistent units | q | finite; limits above |
| `x` | number | consistent units | x | finite; limits above |
| `y` | number | consistent units | y | finite; limits above |
| `terms` | number | consistent units | terms | positive integer |

**Result:** A spilling row: w, mx, my, mxy. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length. Excel uses double precision.

**Errors:** Invalid material, geometry, edge codes or term counts produce `#NUM!` with the input name.

**Example:** This call gives the following first cell of the result row:

```text
=PLATESSHELLS.LEVY_EDGES_UNIFORM(12, 1, 0.3, 1, 2, 2, 3, 1, 1, 0, 21)
```

```text
0.1271466928
```

**Method:** Calls the Rust expansion formula through WebAssembly.

### `levy_edges_hydrostatic` (`PLATESSHELLS.LEVY_EDGES_HYDROSTATIC`)

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Call:** `=PLATESSHELLS.LEVY_EDGES_HYDROSTATIC(e, h, nu, lower, upper, a, b, qLo, qHi, x, y, terms)`.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Use one consistent unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | consistent units | e | finite; limits above |
| `h` | number | consistent units | h | finite; limits above |
| `nu` | number | consistent units | nu | finite; limits above |
| `lower` | number | consistent units | lower | edge code above |
| `upper` | number | consistent units | upper | edge code above |
| `a` | number | consistent units | a | finite; limits above |
| `b` | number | consistent units | b | finite; limits above |
| `qLo` | number | consistent units | qLo | finite; limits above |
| `qHi` | number | consistent units | qHi | finite; limits above |
| `x` | number | consistent units | x | finite; limits above |
| `y` | number | consistent units | y | finite; limits above |
| `terms` | number | consistent units | terms | positive integer |

**Result:** A spilling row: w, mx, my, mxy. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length. Excel uses double precision.

**Errors:** Invalid material, geometry, edge codes or term counts produce `#NUM!` with the input name.

**Example:** This call gives the following first cell of the result row:

```text
=PLATESSHELLS.LEVY_EDGES_HYDROSTATIC(12, 1, 0.3, 1, 2, 2, 3, 1, 2, 1, 0, 21)
```

```text
0.2025362161
```

**Method:** Calls the Rust expansion formula through WebAssembly.

### `levy_edges_point` (`PLATESSHELLS.LEVY_EDGES_POINT`)

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Call:** `=PLATESSHELLS.LEVY_EDGES_POINT(e, h, nu, lower, upper, a, b, p, xi, eta, x, y, terms)`.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Use one consistent unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | consistent units | e | finite; limits above |
| `h` | number | consistent units | h | finite; limits above |
| `nu` | number | consistent units | nu | finite; limits above |
| `lower` | number | consistent units | lower | edge code above |
| `upper` | number | consistent units | upper | edge code above |
| `a` | number | consistent units | a | finite; limits above |
| `b` | number | consistent units | b | finite; limits above |
| `p` | number | consistent units | p | finite; limits above |
| `xi` | number | consistent units | xi | finite; limits above |
| `eta` | number | consistent units | eta | finite; limits above |
| `x` | number | consistent units | x | finite; limits above |
| `y` | number | consistent units | y | finite; limits above |
| `terms` | number | consistent units | terms | positive integer |

**Result:** A spilling row: w, mx, my, mxy. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length. Excel uses double precision.

**Errors:** Invalid material, geometry, edge codes or term counts produce `#NUM!` with the input name.

**Example:** This call gives the following first cell of the result row:

```text
=PLATESSHELLS.LEVY_EDGES_POINT(12, 1, 0.3, 1, 2, 2, 3, 1, 1, 0.3, 1, 0, 21)
```

```text
0.0529118730
```

**Method:** Calls the Rust expansion formula through WebAssembly.

### `circular_offcentre` (`PLATESSHELLS.CIRCULAR_OFFCENTRE`)

**In plain words:** Tells you how a round plate bends under one force that is not at its centre.

**Call:** `=PLATESSHELLS.CIRCULAR_OFFCENTRE(e, h, nu, edge, a, p, c, r, theta, terms)`.

**Inputs:** Use consistent units. The result is [w, mr, mt, mrt]. The force acts at the radius `c` on the line where `theta` is 0. The point of the result is `r` and `theta`. Use more `terms` when `r` is close to `c`. This function has no uncertain form.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | force per area | Young's modulus | finite, greater than 0 |
| `h` | number | length | thickness | finite, greater than 0 |
| `nu` | number | none | Poisson's ratio | finite, in the range of a plate |
| `edge` | number | none | edge number | 0 simply supported, 1 clamped |
| `a` | number | length | radius | finite, greater than 0 |
| `p` | number | force | point force | finite |
| `c` | number | length | radius of the force | from 0 up to but not including `a` |
| `r` | number | length | radius of the result point | greater than 0, up to `a` |
| `theta` | number | radians | angle from the line of the force | finite |
| `terms` | number | none | last harmonic of the series | integer, at least 1 |

**Result:** A spilling row: w, mr, mt, mrt. Deflection has length units. The moments are moment per length. With `c` equal to 0 the values are those of `CIRCULAR_LOAD`, and mrt is 0. Excel uses double precision.

**Errors:** Invalid material, geometry, `c`, `r`, `theta` or `terms` produce `#NUM!` with the input name. The load point (`r` equal to `c` and `theta` equal to 0) is refused with the name `at`.

**Example:** This call gives the following first cell of the result row:

```text
=PLATESSHELLS.CIRCULAR_OFFCENTRE(12, 1, 0.3, 1, 1, 500, 0.5, 0.25, 1, 60)
```

```text
3.7917736463
```

**Method:** Calls the Rust Fourier series in the angle through WebAssembly.

The functions `series_sum_aitken` and `series_sum_st` are not offered in Excel because a term is a function, and a callback from Excel across the add-in boundary has no standing design.

## Uncertainty

This section is for a measured input that has a standard deviation. Existing formulas do not change:
the name, the arguments and the result of each function above stay the same.

A function with the suffix `_U` takes the same inputs in the same order. After them come one standard
deviation for each input, in the same order. The input `edge` is a choice, not a measurement, so it has
no standard deviation. An empty standard deviation cell counts as 0, which means an exact input. A standard
deviation has the unit of its input. For a temperature it is a difference.

The same name cannot work, because a cell holds one number. This is why the uncertain call has its own
name. The result of `_U` is a table with one row for each output and three columns: the value, the
standard deviation, and a note. The value is the same number as the plain call gives. The note is empty,
or it is the text `near_limit: ` and the name of the input, when a value plus or minus 2 standard
deviations leaves the range of that input (the result is still valid). When one output cannot be given
with a correct standard deviation, its first two cells show `#N/A` and its note cell tells why; the other
outputs are normal. A refused call (for example a negative standard deviation) shows `#NUM!` and the
hover message names `std_dev`.

The plain formula and the `_U` formula, side by side:

| Plain | With uncertainty |
|---|---|
| `=PLATESSHELLS.SPHERE_PRESSURE(1000, 10)` | `=PLATESSHELLS.SPHERE_PRESSURE_U(1000, 10, 20, 0.1)` |
| 5000 and 5000 (one row) | 5000, 111.803398875, "" and 5000, 111.803398875, "" (two rows) |

| Function | With uncertainty |
|---|---|
| `PLATESSHELLS.CIRCULAR` | `PLATESSHELLS.CIRCULAR_U` |
| `PLATESSHELLS.ANNULAR` | `PLATESSHELLS.ANNULAR_U` |
| `PLATESSHELLS.ANNULAR_INNER_LOAD` | `PLATESSHELLS.ANNULAR_INNER_LOAD_U` |
| `PLATESSHELLS.CIRCULAR_LOAD` | `PLATESSHELLS.CIRCULAR_LOAD_U` |
| `PLATESSHELLS.CIRCULAR_PATCH` | `PLATESSHELLS.CIRCULAR_PATCH_U` |
| `PLATESSHELLS.SPHERICAL_DOME_WEIGHT` | `PLATESSHELLS.SPHERICAL_DOME_WEIGHT_U` |
| `PLATESSHELLS.SPHERICAL_DOME_SNOW` | `PLATESSHELLS.SPHERICAL_DOME_SNOW_U` |
| `PLATESSHELLS.CONICAL_ROOF_WEIGHT` | `PLATESSHELLS.CONICAL_ROOF_WEIGHT_U` |
| `PLATESSHELLS.SPHERE_PRESSURE` | `PLATESSHELLS.SPHERE_PRESSURE_U` |
| `PLATESSHELLS.CYLINDER_PRESSURE` | `PLATESSHELLS.CYLINDER_PRESSURE_U` |
| `PLATESSHELLS.CONE_PRESSURE` | `PLATESSHELLS.CONE_PRESSURE_U` |
| `PLATESSHELLS.ELLIPSOID_PRESSURE` | `PLATESSHELLS.ELLIPSOID_PRESSURE_U` |
| `PLATESSHELLS.TORUS_PRESSURE` | `PLATESSHELLS.TORUS_PRESSURE_U` |

These functions have no `_U` form yet: `CYLINDER_EDGE`, `LEVY_SIMPLY_SUPPORTED`, `LEVY_CLAMPED`,
`NAVIER_UNIFORM`, `NAVIER_PATCH`, `NAVIER_POINT`, `ANNULAR_UNIFORM_EDGES`, `ANNULAR_RING`,
`LEVY_EDGES_UNIFORM`, `LEVY_EDGES_HYDROSTATIC` and `LEVY_EDGES_POINT`. They take cell ranges or a
count of terms, or the library does not give an uncertain call for them.

## Errors

A refused input is an Excel error, and the hover message tells why.

| Kind of the library | Excel error | Meaning |
|---|---|---|
| `invalid_input` | `#NUM!` | An input is outside its limits. |
| `no_value` | `#NUM!` | The result has no value. |
| any other kind (for example `panic`) | `#VALUE!` | An internal error. |

The message is the kind, the name of the input in brackets and the reason, for example `invalid_input (a): must be finite and greater than 0`. An exception that is not a library error is not changed.

## Number types

Only double precision (64-bit) is used. Excel numbers are double precision, so no conversion loses digits. Every input is a number. `edge` is 0 (simply supported) or 1 (clamped). `terms` is a whole number from 1 up.

## Accuracy

The functions use linear elastic thin-plate and thin-shell theory. The material is isotropic: it has the same properties in each direction. Deflections must be small. The pressure functions use membrane theory, which omits bending. The cylinder edge function includes local bending near the end of a long cylinder. These functions do not check whether a real structure meets these assumptions.

A series call returns the partial sum for the requested `terms`. Repeat a call with more terms and compare the results, especially the moments. There is no automatic convergence check. More terms cost more calculation time. A point force has a singular local moment; do not treat a finite sum there as an exact value. The examples on this page show 12 significant digits.

## Release notes

Version 0.1.1 provides the add-in with 19 worksheet functions. Build it from a checkout. The owner controls package distribution.

## Help

The result columns of each function are also in the JSDoc of `excel/src/functions.ts` and in `excel/generated/functions.json`. See the [shared function guide](pages/functions.md) for the mechanics terms and the [WebAssembly page](wasm.md) for the module under the add-in. Report problems at the [project issue tracker](https://github.com/ricemath/ricemath-plates-shells/issues). Include the library version, the Excel version, the formula and the error text.

## Technical notes

- A shared runtime page, `excel/src/functions.html`, loads the WebAssembly module of the crate and associates every function with its name.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by `excel/tools/addin.mjs`. The gate checks that it is up to date.
- The numbers come from the Rust crate through the wasm wrapper in `wasm/js/plates-shells.js`. See [docs/wasm.md](wasm.md).
- The gate checks `functions.json`, the TypeScript code, the style rules, the manifest and the tests `excel/tests/*.test.ts` under Node over the wasm module. No Excel is needed.
- A lint exception is one line above the code, with a reason after ` -- `, for example `// eslint-disable-next-line rule-name -- the reason`. Any other form fails the gate.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
