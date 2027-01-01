# @ricemath/plates-shells, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

In JavaScript and TypeScript, the package `@ricemath/plates-shells` gives you this library as a WebAssembly module (a small program that runs in Node and in the browser). Every number comes from the packaged `.wasm` file. The JavaScript wrapper only names the calls. The module has no imports and needs no network access.

## Install

```sh
npm install @ricemath/plates-shells
```

If the registry does not have this version, build it from the source:

From the repository root, with the `wasm32-unknown-unknown` Rust target installed, run:

```sh
bash wasm/build-npm.sh
```

- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only. It has no `require` entry.
- The package has type declarations for TypeScript in `plates-shells.d.ts`.
- Import line: `import {load, PlatesShellsError} from '@ricemath/plates-shells';`

## Quick start

### Node: get a result

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. `f64` uses double precision. `f32` uses single precision. Both have the same functions.

```js
import {load} from '@ricemath/plates-shells';

const m = await load(); // no argument: loads plates-shells.wasm of the package
const plate = m.f64.circularUniform(210e9, 0.01, 0.3, 1, 0.5, 1e4, 0);
console.log(plate.w, plate.mr);
// > 0.0005078124999999999 203.12499999999997
const sphere = m.f64.spherePressure(2, 3);
console.log(sphere.n_meridian, sphere.n_hoop);
// > 3 3
```

### Node: show an error

```js
import {load, PlatesShellsError} from '@ricemath/plates-shells';

const m = await load();
try {
  m.f64.spherePressure(2, -3);
} catch (error) {
  if (error instanceof PlatesShellsError) console.log(error.code, error.input);
}
// > invalid_input radius
```

### Browser

`load()` with no argument fetches `plates-shells.wasm` from the folder of `plates-shells.js`. If a bundler moves the file, give the bytes or a compiled module to `load`.

```js
import {load} from '@ricemath/plates-shells';

const bytes = await (await fetch('/assets/plates-shells.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compileStreaming(fetch('/assets/plates-shells.wasm')));
```

## Functions

The arguments are positional numbers. The plate arguments `e` (Young's modulus), `h` (thickness) and `nu` (Poisson's ratio) come first. `edge` is 0 for simply supported and 1 for clamped. `terms` is a whole number of series terms. Use one system of units for all inputs, for example newtons and metres. Give angles in radians. The method `call(name, args)` calls a function by its name with a list of numbers.

| Function | What it gives |
|---|---|
| [`circularUniform`](#circularuniform) | Tells you how a solid round plate bends when the same pressure pushes on all of it. |
| [`circularPoint`](#circularpoint) | Tells you how a solid round plate bends when one force pushes on its centre. |
| [`circularPatch`](#circularpatch) | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. |
| [`annularUniform`](#annularuniform) | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`annularInnerLoad`](#annularinnerload) | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`navierUniform`](#navieruniform) | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`navierPatch`](#navierpatch) | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`navierPoint`](#navierpoint) | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`levySimplySupported`](#levysimplysupported) | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`levyClamped`](#levyclamped) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`spherePressure`](#spherepressure) | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`cylinderPressure`](#cylinderpressure) | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`conePressure`](#conepressure) | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`ellipsoidPressure`](#ellipsoidpressure) | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`torusPressure`](#toruspressure) | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`sphericalDomeWeight`](#sphericaldomeweight) | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`sphericalDomeSnow`](#sphericaldomesnow) | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`conicalRoofWeight`](#conicalroofweight) | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`cylinderEdge`](#cylinderedge) | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |

### `circularUniform`

- **In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

- **Call:** `m.f64.circularUniform(e, h, nu, edge, a, q, r)` returns `RoundResult`. `m.f32.circularUniform` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `edge` | number (0 or 1) | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | number | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | number | pressure | the pressure, in force on each area. A positive value pushes in the direction of positive deflection. | It must be finite. |
| `r` | number | length | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** an object of TypeScript type `RoundResult` with these number fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularUniform(2.1e11, 0.01, 0.3, 1, 0.5, 10000, 0)));
```

```text
{"w":0.0005078124999999999,"slope":0,"mr":203.12499999999997,"mt":203.12499999999997,"shear":0}
```

- **Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circularPoint`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

- **Call:** `m.f64.circularPoint(e, h, nu, edge, a, p, r)` returns `RoundResult`. `m.f32.circularPoint` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `edge` | number (0 or 1) | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | number | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `p` | number | force | the total force at the centre, in a force unit. | It must be finite. |
| `r` | number | length | the distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

- **Result:** an object of TypeScript type `RoundResult` with these number fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularPoint(2.1e11, 0.01, 0.3, 0, 0.5, 1000, 0.25)));
```

```text
{"w":0.00040275239262853644,"slope":-0.0015128404159555943,"mr":71.70657004961177,"mt":127.41080013177513,"shear":-636.6197723675814}
```

- **Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circularPatch`

- **In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

- **Call:** `m.f64.circularPatch(e, h, nu, edge, a, q, c, r)` returns `RoundResult`. `m.f32.circularPatch` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `edge` | number (0 or 1) | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | number | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | number | pressure | the pressure on the disk, in force on each area. | It must be finite. |
| `c` | number | length | the radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
| `r` | number | length | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** an object of TypeScript type `RoundResult` with these number fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularPatch(2.1e11, 0.01, 0.3, 1, 0.5, 10000, 0.2, 0.1)));
```

```text
{"w":0.000214301822913816,"slope":-0.0004647711805745606,"mr":103.69279514364018,"mt":112.4427951436402,"shear":-500}
```

- **Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annularUniform`

- **In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

- **Call:** `m.f64.annularUniform(e, h, nu, edge, a, b, q, r)` returns `RoundResult`. `m.f32.annularUniform` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `edge` | number (0 or 1) | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | number | length | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | number | length | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `q` | number | pressure | the pressure, in force on each area. | It must be finite. |
| `r` | number | length | the distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** an object of TypeScript type `RoundResult` with these number fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.annularUniform(2.1e11, 0.01, 0.3, 0, 0.5, 0.1, 10000, 0.3)));
```

```text
{"w":0.0013398976299945824,"slope":-0.0061739921966059135,"mr":280.60607331309467,"mt":444.33136679593997,"shear":-1333.3333333333333}
```

- **Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annularInnerLoad`

- **In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

- **Call:** `m.f64.annularInnerLoad(e, h, nu, edge, a, b, p, r)` returns `RoundResult`. `m.f32.annularInnerLoad` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `edge` | number (0 or 1) | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | number | length | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | number | length | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `p` | number | force | the total force on the whole inner edge, in a force unit. Do not give a force for each length. | It must be finite. |
| `r` | number | length | the distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** an object of TypeScript type `RoundResult` with these number fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.annularInnerLoad(2.1e11, 0.01, 0.3, 0, 0.5, 0.1, 500, 0.3)));
```

```text
{"w":0.00020653032074637232,"slope":-0.0010508897723027595,"mr":20.25606344236818,"mt":67.37872241703809,"shear":-265.25823848649225}
```

- **Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navierUniform`

- **In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

- **Call:** `m.f64.navierUniform(e, h, nu, a, b, q, x, y, terms)` returns `MomentsResult`. `m.f32.navierUniform` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `a` | number | length | The first side length. | finite and more than 0 |
| `b` | number | length | The second side length. | finite and more than 0 |
| `q` | number | pressure | the pressure, in force on each area. | It must be finite. |
| `x` | number | length | The x position where you want the result. | inside the plate |
| `y` | number | length | The y position where you want the result. | inside the plate |
| `terms` | number (whole number) | none | How many terms of the series to add. | 1 or more |

- **Result:** an object of TypeScript type `MomentsResult` with these number fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.navierUniform(2.1e11, 0.01, 0.3, 1, 0.8, 10000, 0.5, 0.4, 25)));
```

```text
{"w":0.00128371248280286,"mx":321.72951118688263,"my":423.0692620020326,"mxy":-1.026500958641876e-30}
```

- **Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navierPatch`

- **In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

- **Call:** `m.f64.navierPatch(e, h, nu, a, b, q, xi, eta, u, v, x, y, terms)` returns `MomentsResult`. `m.f32.navierPatch` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `a` | number | length | The first side length. | finite and more than 0 |
| `b` | number | length | The second side length. | finite and more than 0 |
| `q` | number | pressure | the pressure on the patch, in force on each area. | It must be finite. |
| `xi` | number | length | The x position of the load. | inside the plate |
| `eta` | number | length | The y position of the load. | inside the plate |
| `u` | number | length | The full side length of the loaded rectangle in x. | more than 0; the patch stays inside the plate |
| `v` | number | length | The full side length of the loaded rectangle in y. | more than 0; the patch stays inside the plate |
| `x` | number | length | The x position where you want the result. | inside the plate |
| `y` | number | length | The y position where you want the result. | inside the plate |
| `terms` | number (whole number) | none | How many terms of the series to add. | 1 or more |

- **Result:** an object of TypeScript type `MomentsResult` with these number fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.navierPatch(2.1e11, 0.01, 0.3, 1, 0.8, 10000, 0.5, 0.4, 0.2, 0.2, 0.5, 0.4, 25)));
```

```text
{"w":0.0001709609107717292,"mx":75.0056655593217,"my":83.84705109692977,"mxy":3.5728835637550417e-31}
```

- **Method:** It adds the terms of a double sine series with the load of the patch.

### `navierPoint`

- **In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

- **Call:** `m.f64.navierPoint(e, h, nu, a, b, p, xi, eta, x, y, terms)` returns `MomentsResult`. `m.f32.navierPoint` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `a` | number | length | The first side length. | finite and more than 0 |
| `b` | number | length | The second side length. | finite and more than 0 |
| `p` | number | force | the force, in a force unit. It is a force and not a pressure. | It must be finite. |
| `xi` | number | length | The x position of the load. | inside the plate |
| `eta` | number | length | The y position of the load. | inside the plate |
| `x` | number | length | The x position where you want the result. | inside the plate |
| `y` | number | length | The y position where you want the result. | inside the plate |
| `terms` | number (whole number) | none | How many terms of the series to add. | 1 or more |

- **Result:** an object of TypeScript type `MomentsResult` with these number fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.navierPoint(2.1e11, 0.01, 0.3, 1, 0.8, 1000, 0.5, 0.4, 0.5, 0.4, 25)));
```

```text
{"w":0.0004634337610474937,"mx":372.64278194263863,"my":403.0252668847621,"mxy":2.5721476314971508e-30}
```

- **Method:** It adds the terms of a double sine series with the load of one force.

### `levySimplySupported`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

- **Call:** `m.f64.levySimplySupported(e, h, nu, a, b, q, x, y, terms)` returns `MomentsResult`. `m.f32.levySimplySupported` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `a` | number | length | The first side length. | finite and more than 0 |
| `b` | number | length | The second side length. | finite and more than 0 |
| `q` | number | pressure | the pressure, in force on each area. | It must be finite. |
| `x` | number | length | The x position where you want the result. | 0 to `a` |
| `y` | number | length | The y position, measured from the middle of the plate. | `-b/2` to `b/2` |
| `terms` | number (whole number) | none | How many terms of the series to add. | 1 or more |

- **Result:** an object of TypeScript type `MomentsResult` with these number fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.levySimplySupported(2.1e11, 0.01, 0.3, 1, 0.8, 10000, 0.5, 0, 25)));
```

```text
{"w":0.001283712367107292,"mx":321.7223269525306,"my":423.0457259241985,"mxy":0}
```

- **Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levyClamped`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

- **Call:** `m.f64.levyClamped(e, h, nu, a, b, q, x, y, terms)` returns `MomentsResult`. `m.f32.levyClamped` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `a` | number | length | The first side length. | finite and more than 0 |
| `b` | number | length | The second side length. | finite and more than 0 |
| `q` | number | pressure | the pressure, in force on each area. | It must be finite. |
| `x` | number | length | The x position where you want the result. | 0 to `a` |
| `y` | number | length | The y position, measured from the middle of the plate. | `-b/2` to `b/2` |
| `terms` | number (whole number) | none | How many terms of the series to add. | 1 or more |

- **Result:** an object of TypeScript type `MomentsResult` with these number fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.levyClamped(2.1e11, 0.01, 0.3, 1, 0.8, 10000, 0.5, 0, 25)));
```

```text
{"w":0.0004858348353983834,"mx":133.51141396902122,"my":244.3727927828909,"mxy":0}
```

- **Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `spherePressure`

- **In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

- **Call:** `m.f64.spherePressure(p, radius)` returns `MembraneResult`. `m.f32.spherePressure` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | pressure | the inner pressure, in force on each area. | It must be finite. |
| `radius` | number | length | the radius of the ball, in a length unit. | It must be finite and more than 0. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `p` is not finite. It also fails when `radius` is not finite or not more than 0. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.spherePressure(100000, 2)));
```

```text
{"n_meridian":100000,"n_hoop":100000}
```

- **Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinderPressure`

- **In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

- **Call:** `m.f64.cylinderPressure(p, radius)` returns `MembraneResult`. `m.f32.cylinderPressure` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | pressure | the inner pressure, in force on each area. | It must be finite. |
| `radius` | number | length | the radius of the cylinder, in a length unit. Do not give the diameter. | It must be finite and more than 0. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `p` is not finite. It also fails when `radius` is not finite or not more than 0. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.cylinderPressure(100000, 2)));
```

```text
{"n_meridian":100000,"n_hoop":200000}
```

- **Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `conePressure`

- **In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

- **Call:** `m.f64.conePressure(p, alpha, r0)` returns `MembraneResult`. `m.f32.conePressure` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | pressure | the inner pressure, in force on each area. | It must be finite. |
| `alpha` | number | radian | the half angle at the tip of the cone, in radians. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
| `r0` | number | length | the radius of the ring where you want the result, in a length unit. Do not give the slant length. | It must be finite and more than 0. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.conePressure(100000, 0.5, 2)));
```

```text
{"n_meridian":113949.3927324549,"n_hoop":227898.7854649098}
```

- **Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoidPressure`

- **In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

- **Call:** `m.f64.ellipsoidPressure(p, a, b, phi)` returns `MembraneResult`. `m.f32.ellipsoidPressure` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | pressure | the inner pressure, in force on each area. | It must be finite. |
| `a` | number | length | the radius at the equator, in a length unit. | It must be finite and more than 0. |
| `b` | number | length | the half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
| `phi` | number | radian | the angle between the wall normal and the axis, in radians. | It must be from 0 to about 3.14159. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.ellipsoidPressure(100000, 2, 1, 0.8)));
```

```text
{"n_meridian":125397.41254487324,"n_hoop":-68191.02308862856}
```

- **Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torusPressure`

- **In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

- **Call:** `m.f64.torusPressure(p, a, r0, phi)` returns `MembraneResult`. `m.f32.torusPressure` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | pressure | the inner pressure, in force on each area. | It must be finite. |
| `a` | number | length | the radius of the tube, in a length unit. | It must be finite and more than 0. |
| `r0` | number | length | the distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
| `phi` | number | radian | the angle round the tube, in radians. | It must be finite. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.torusPressure(100000, 0.5, 2, 0.8)));
```

```text
{"n_meridian":46198.314919010416,"n_hoop":25000}
```

- **Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `sphericalDomeWeight`

- **In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

- **Call:** `m.f64.sphericalDomeWeight(g, radius, phi)` returns `MembraneResult`. `m.f32.sphericalDomeWeight` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number | pressure | the weight of the dome skin on each area, in a force unit on each area. A weight that pulls down is positive. | It must be finite. |
| `radius` | number | length | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | number | radian | the angle from the top of the dome, in radians. | It must be from 0 up to, but not including, 3.14159. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.sphericalDomeWeight(2000, 10, 0.6)));
```

```text
{"n_meridian":-10956.889153225471,"n_hoop":-5549.823144968096}
```

- **Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `sphericalDomeSnow`

- **In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

- **Call:** `m.f64.sphericalDomeSnow(s, radius, phi)` returns `MembraneResult`. `m.f32.sphericalDomeSnow` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | length | the load on each area of the ground, in a force unit on each area. | It must be finite. |
| `radius` | number | length | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | number | radian | the angle from the top of the dome, in radians. | It must be from 0 to 1.5708 (a quarter turn). |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.sphericalDomeSnow(800, 10, 0.6)));
```

```text
{"n_meridian":-4000,"n_hoop":-1449.4310179066945}
```

- **Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conicalRoofWeight`

- **In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

- **Call:** `m.f64.conicalRoofWeight(g, alpha, s)` returns `MembraneResult`. `m.f32.conicalRoofWeight` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number | pressure | the weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
| `alpha` | number | radian | the half angle at the tip of the cone, in radians. It is not the angle to the ground. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
| `s` | number | length | the distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

- **Result:** an object of TypeScript type `MembraneResult` with these number fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.conicalRoofWeight(2000, 0.6, 5)));
```

```text
{"n_meridian":-6058.141572561583,"n_hoop":-3862.9269960263846}
```

- **Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinderEdge`

- **In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

- **Call:** `m.f64.cylinderEdge(e, h, nu, radius, m0, q0, x)` returns `CylinderResult`. `m.f32.cylinderEdge` has the same arguments and rounds them to single precision first.
- **Inputs:** all are JavaScript numbers (TypeScript type `number`). Use one unit system.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number | pressure | Young's modulus of the material. | finite and more than 0 |
| `h` | number | length | The thickness of the plate. | finite and more than 0 |
| `nu` | number | none | Poisson's ratio. | more than -1 and not more than 0.5 |
| `radius` | number | length | the radius of the pipe, in a length unit. | It must be finite and more than 0. |
| `m0` | number | moment on each length | Bending moment on the end, for each length of the circle. | finite |
| `q0` | number | force on each length | Shear force on the end, for each length of the circle. | finite |
| `x` | number | length | the distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

- **Result:** an object of TypeScript type `CylinderResult` with these number fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mx`: bending moment in x, in moment on each length.
  - `qx`: shear force, in force on each length.
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. `input` names the first input that fails. Correct that input and call again.
- **Example:**

```js
console.log(JSON.stringify(m.f64.cylinderEdge(2.1e11, 0.01, 0.3, 1, 100, 50, 0.2)));
```

```text
{"w":0.000001702176729359235,"slope":-0.000026213756983635244,"mx":-2.1426044413179968,"qx":-111.50314325812143}
```

- **Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

### `annularUniformEdges`

**In plain words:** Tells you the bending response with independent edge choices.

**Call:** `m.f64.annularUniformEdges(e,h,nu,inner,outer,a,b,q,r)`. Use `m.f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Material inputs E,h,nu have units force/area, length and 1. Use one consistent unit system.

**Result:** An immutable record with w, slope, mr, mt, shear. Deflection has length units, moments are moment per length, slope is dimensionless, shear is force per length.

**Errors:** Invalid inputs throw `PlatesShellsError` with the core input name and reason.

**Example:**

```js
console.log(m.f64.annularUniformEdges(12,1,.3,1,3,1,.2,1,.5).w.toFixed(10));
```

```text
0.0132129412
```

**Method:** Calls the Rust expansion formula with the supplied series term limit.

### `annularRing`

**In plain words:** Tells you the bending response with independent edge choices.

**Call:** `m.f64.annularRing(e,h,nu,inner,outer,a,b,p,c,r)`. Use `m.f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Material inputs E,h,nu have units force/area, length and 1. Use one consistent unit system.

**Result:** An immutable record with w, slope, mr, mt, shear. Deflection has length units, moments are moment per length, slope is dimensionless, shear is force per length.

**Errors:** Invalid inputs throw `PlatesShellsError` with the core input name and reason.

**Example:**

```js
console.log(m.f64.annularRing(12,1,.3,1,3,1,.2,1,.6,.5).w.toFixed(10));
```

```text
0.0037226879
```

**Method:** Calls the Rust expansion formula with the supplied series term limit.

### `levyEdgesUniform`

**In plain words:** Tells you the bending response with independent edge choices.

**Call:** `m.f64.levyEdgesUniform(e,h,nu,lower,upper,a,b,q,x,y,terms)`. Use `m.f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Material inputs E,h,nu have units force/area, length and 1. Use one consistent unit system.

**Result:** An immutable record with w, mx, my, mxy. Deflection has length units, moments are moment per length, slope is dimensionless, shear is force per length.

**Errors:** Invalid inputs throw `PlatesShellsError` with the core input name and reason.

**Example:**

```js
console.log(m.f64.levyEdgesUniform(12,1,.3,1,2,2,3,1,1,0,21).w.toFixed(10));
```

```text
0.1271466928
```

**Method:** Calls the Rust expansion formula with the supplied series term limit.

### `levyEdgesHydrostatic`

**In plain words:** Tells you the bending response with independent edge choices.

**Call:** `m.f64.levyEdgesHydrostatic(e,h,nu,lower,upper,a,b,qLo,qHi,x,y,terms)`. Use `m.f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Material inputs E,h,nu have units force/area, length and 1. Use one consistent unit system.

**Result:** An immutable record with w, mx, my, mxy. Deflection has length units, moments are moment per length, slope is dimensionless, shear is force per length.

**Errors:** Invalid inputs throw `PlatesShellsError` with the core input name and reason.

**Example:**

```js
console.log(m.f64.levyEdgesHydrostatic(12,1,.3,1,2,2,3,1,2,1,0,21).w.toFixed(10));
```

```text
0.2025362161
```

**Method:** Calls the Rust expansion formula with the supplied series term limit.

### `levyEdgesPoint`

**In plain words:** Tells you the bending response with independent edge choices.

**Call:** `m.f64.levyEdgesPoint(e,h,nu,lower,upper,a,b,p,xi,eta,x,y,terms)`. Use `m.f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes. Material inputs E,h,nu have units force/area, length and 1. Use one consistent unit system.

**Result:** An immutable record with w, mx, my, mxy. Deflection has length units, moments are moment per length, slope is dimensionless, shear is force per length.

**Errors:** Invalid inputs throw `PlatesShellsError` with the core input name and reason.

**Example:**

```js
console.log(m.f64.levyEdgesPoint(12,1,.3,1,2,2,3,1,1,.3,1,0,21).w.toFixed(10));
```

```text
0.0529118730
```

**Method:** Calls the Rust expansion formula with the supplied series term limit.

### `circularOffcentre`

**In plain words:** Tells you how a round plate bends under one force that is not at its centre.

**Call:** `m.f64.circularOffcentre(e,h,nu,edge,a,p,c,r,theta,terms)`. Use `m.f32` for float calculations.

**Inputs:** Use consistent units. `edge` is 0 for simply supported and 1 for clamped. `a` is the plate radius and `p` is the force. `c` is the radius of the force, from 0 up to but not including `a`. The point is `r` (from 0 up to `a`, not 0) and `theta`, in radians from the line of the force. `terms` is the last harmonic of the series (at least 1). Use more terms when `r` is close to `c`. This function takes plain numbers only and has no uncertain form.

**Result:** An immutable record with w, mr, mt, mrt. Deflection has length units. The radial, tangential and twisting moments are moment per length. With `c` equal to 0 the values are those of `circularPoint`.

**Errors:** Invalid inputs throw `PlatesShellsError` with the core input name and reason. The point `r` equal to `c` with `theta` equal to 0 is the load point and is refused.

**Example:**

```js
console.log(m.f64.circularOffcentre(12,1,.3,1,1,500,.5,.25,1,60).w.toFixed(10));
```

```text
3.7917736463
```

**Method:** Calls the Rust Fourier series in the angle, with each harmonic solved in closed form.

The functions `series_sum_aitken` and `series_sum_st` are not offered in JavaScript because a term is a function, and a callback from JavaScript across the wasm boundary has no standing design.

## Errors

A call with a bad input throws `PlatesShellsError`. It is a subclass of `Error`. It has these fields:

- `status`: a number, one of the `STATUS` kinds.
- `code`: a text name of the kind, for example `invalid_input`.
- `input`: the name of the first argument that fails.
- `reason`: why it fails, for example `must be finite and greater than 0`.

The export `STATUS` gives the status kinds: `OK` 0, `INVALID_INPUT` 1, `NULL_POINTER` 2, `PANIC` 3, `UNKNOWN_ERROR` 4 and `BAD_CALL` 100.
An unknown function name, a wrong argument count or a list that is too long gives `BAD_CALL`.
A panic in the module (an internal failure) traps as a `WebAssembly.RuntimeError`. It is not a `PlatesShellsError`.

## Number types

The plain functions take and return JavaScript numbers, which are double-precision floats. Use one consistent unit system. Angles are in radians.
`f64` uses double precision. `f32` rounds the inputs to single precision in the module and widens the results to JavaScript numbers. For example, `console.log(JSON.stringify(m.f32.spherePressure(1e5, 2)));` prints:

```text
{"n_meridian":100000,"n_hoop":100000}
```

The suffix `F32` gives the same single precision calculation in either namespace.
It rounds each real input with `Math.fround` and rejects values outside the finite
single precision range. Discrete arguments such as `edge` and `terms` stay numbers.

```js
console.log(m.f64.spherePressure(2, 3));
// > { n_meridian: 3, n_hoop: 3 }
console.log(m.f64.spherePressureF32(2, 3));
// > { n_meridian: 3, n_hoop: 3 }
console.log(m.f64.spherePressureI64(2n, 3n));
// > { n_meridian: 3, n_hoop: 3 }
console.log(m.f64.spherePressureRatio({num: 1n, den: 2n}, 3n));
// > { n_meridian: 0.75, n_hoop: 0.75 }
```

`I64` takes signed 64-bit `bigint` real inputs. `Ratio` takes either such integers
or `{num, den}` records with signed 64-bit `bigint` parts; you can mix them.
A zero denominator, an out-of-range part, or an integer that cannot be represented
exactly as a JavaScript number throws an error. For example, `2n ** 53n + 1n`
is refused. Nonintegral ratios round once to double precision before the plain
calculation. These bound functions return records of numbers; none has an exact
scalar ratio result. TypeScript exports `Ratio` and `RatioInput` for the inputs.

<!-- wasm-number-forms:begin -->
These register entries have no number forms in this package because the present
WebAssembly binding has no call for their slices, callbacks, structures or results:

`sphere_pressure_batch`, `cylinder_pressure_batch`, `series_sum_st`, `series_sum_aitken`.

`levyEdgesHydrostaticRatio` and `levyEdgesHydrostaticI64` are absent because
the register marks these forms `-`. All other bound functions have all three suffixes.
<!-- wasm-number-forms:end -->

## Accuracy

The worst difference to the reference values is less than 8 units of rounding of the type in all cases, except `cylinderEdge` (80.2 for `f64`, 59.0 for `f32`).
The references are mpmath at 60 digits and numpy in `float64`. No reference calls this package.
The package makes no other accuracy claim.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-12):** the first release of the JavaScript and TypeScript package `@ricemath/plates-shells`. It wraps a WebAssembly module, has type definitions and a documented Node example. It has all 19 functions in `f64` and `f32`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

## Technical notes

- The wrapper `plates-shells.js` loads `plates-shells.wasm`, checks each call and turns a status code into a `PlatesShellsError`. The module interface is in [docs/wasm.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/wasm.md).
- The gate runs these checks: `node wasm/tests/check-types.mjs` (types), `node wasm/tests/replay.mjs` (same bits as the native build) and `node --test wasm/tests/readme.mjs` (this page: each example is run and its output compared with the page).

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
