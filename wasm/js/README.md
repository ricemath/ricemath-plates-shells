# @ricemath/plates-shells

This package calculates the bending of circular, annular and rectangular plates, the stress of shells of revolution under pressure, and membrane forces of domes and cones.
Every number comes from the packaged `.wasm` file. The JavaScript wrapper only names the calls.
The module has no imports and needs no network access.

## Install

```sh
npm install @ricemath/plates-shells
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import {load, PlatesShellsError} from '@ricemath/plates-shells';

const m = await load(); // no argument: loads plates-shells.wasm of the package
const plate = m.f64.circularUniform(210e9, 0.01, 0.3, 1, 0.5, 1e4, 0);
console.log(plate.w, plate.mr);
// > 0.0005078124999999999 203.12499999999997
const sphere = m.f64.spherePressure(2, 3);
console.log(sphere.n_meridian, sphere.n_hoop);
// > 3 3
try {
  m.f64.spherePressure(2, -3);
} catch (error) {
  if (error instanceof PlatesShellsError) console.log(error.code, error.input);
}
// > invalid_input radius
```

## Example (browser)

`load()` with no argument fetches `plates-shells.wasm` from the folder of `plates-shells.js`.
If a bundler moves the file, give the bytes or a compiled module to `load`.

```js
import {load} from '@ricemath/plates-shells';

const bytes = await (await fetch('/assets/plates-shells.wasm')).arrayBuffer();
const m = await load(bytes);
// or: const m = await load(await WebAssembly.compileStreaming(fetch('/assets/plates-shells.wasm')));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Both `f64` and `f32` have the same functions. The arguments are positional numbers.
`edge` is 0 for simply supported and 1 for clamped. `terms` is a whole number of series terms.

| Function | What it gives |
|---|---|
| `call(name, args)` | Calls a function by its name with a list of numbers. |
| `circularUniform` | Circular plate under uniform load: `w`, `slope`, `mr`, `mt`, `shear`. |
| `annularUniform` | Annular plate under uniform load: same result fields. |
| `annularInnerLoad` | Annular plate under a load on the inner edge: same result fields. |
| `circularPoint` | Circular plate under a point load at the centre: same result fields. |
| `circularPatch` | Circular plate under a load on a central circle: same result fields. |
| `cylinderEdge` | Cylinder with a load on the edge: `w`, `slope`, `mx`, `qx`. |
| `sphericalDomeWeight`, `sphericalDomeSnow`, `conicalRoofWeight` | Membrane forces of a roof: `n_meridian`, `n_hoop`. |
| `spherePressure`, `cylinderPressure`, `conePressure`, `ellipsoidPressure`, `torusPressure` | Membrane forces of a shell under pressure: `n_meridian`, `n_hoop`. |
| `navierUniform`, `navierPatch`, `navierPoint` | Rectangular plate, simply supported, by the Navier series: `w`, `mx`, `my`, `mxy`. |
| `levySimplySupported`, `levyClamped` | Rectangular plate by the Levy series: `w`, `mx`, `my`, `mxy`. |

The names of the arguments of each function are in `plates-shells.d.ts`.

## Errors

A call with a bad input throws `PlatesShellsError`. It has these fields: `status`, `code`, `input` and `reason`.
`input` names the first argument that fails. `reason` tells why, for example `must be finite and greater than 0`.
The export `STATUS` gives the status kinds: `OK` 0, `INVALID_INPUT` 1, `NULL_POINTER` 2, `PANIC` 3, `UNKNOWN_ERROR` 4 and `BAD_CALL` 100.
An unknown function name, a wrong argument count or a list that is too long gives `BAD_CALL`.
A panic in the module traps as a `WebAssembly.RuntimeError`. It is not a `PlatesShellsError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers. Use one consistent unit system. Angles are in radians.
`f64` uses double precision. `f32` rounds the inputs to single precision in the module and widens the results to JavaScript numbers.
The worst difference to the reference values is less than 8 units of rounding of the type in all cases, except `cylinderEdge` (80.2 for `f64`, 59.0 for `f32`).
The references are mpmath at 60 digits and numpy in `float64`. No reference calls this package.
The package makes no other accuracy claim.

## Documentation

The functions, the arguments, the results and the module interface are in
[docs/wasm.md](https://github.com/ricemath/ricemath-plates-shells/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
