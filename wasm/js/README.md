# @ricemath/plates-shells, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1721 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

In JavaScript and TypeScript, the package `@ricemath/plates-shells` gives you this library as a WebAssembly module (a small program that runs in Node and in the browser). Every number comes from the packaged `.wasm` file. The JavaScript wra <<cut 81 chars by kit>>

## Install

```sh
npm install @ricemath/plates-shells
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

The arguments are positional numbers. The plate arguments `e` (Young's modulus), `h` (thickness) and `nu` (Poisson's ratio) come first. `edge` is 0 for simply supported and 1 for clamped. `terms` is a whole number of series terms. Use one s <<cut 169 chars by kit>>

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
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fa <<cut 128 chars by kit>>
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
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above <<cut 90 chars by kit>>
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
- **Errors:** the call throws `PlatesShellsError` with `code` `invalid_input` when an input breaks a limit above. `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` <<cut 98 chars by kit>>
- **Example:**

```js
console.log(JSON.stringify(m.f64.circularPatch(2.1e11, 0.01, 0.3, 1, 0.5, 10000, 0.2, 0.1)));
```

```text
{"w":0.000214301822913816,"slope":-0.0004647711
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 38588 bytes)
