# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: workspace member, numbered calls, module ABI | done |
| 2: JavaScript wrapper | done |
| 3: gate types check and fixture replay | done |
| 4: wrapper guide and example | done |

`wasm/` is a plain C ABI over the Rust core, with no formulas or binding framework.
The JavaScript wrapper provides named calls in both precisions.

## Install from npm

```sh
npm install @ricemath/plates-shells
```

Use Node 22 or later. The package is an ES module only. The npm page is
https://www.npmjs.com/package/@ricemath/plates-shells.
The package holds the module and the JavaScript wrapper, so no build is needed.

## Build

To build from source, follow the steps below.

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module with the already installed target:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-plates-shells-wasm
```

The output is
`target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm`.
No binding generator or package installation is needed.

## Rules

- Use one instance per thread or worker. Each instance owns its argument, result
  and error buffers; calls on that instance must be sequential.
- The module import list is empty (`[]`); no WASI or JavaScript imports are needed.
  The wrapper has no imports or network access; the Node example uses the standard
  library to read the module bytes.
- `f32` rounds floating inputs to f32 in the module and widens the computed f32
  results to JavaScript numbers. Integer arguments retain their integer checks.
- The argument buffer limit is 16,777,216 f64 values. Larger lists fail with
  `BAD_CALL`; each function also requires its exact argument count.
- A panic traps as a `WebAssembly.RuntimeError`; it cannot be recovered as a
  `PlatesShellsError` status.
- The JavaScript package is private (`private: true`) and the Rust package has
  `publish = false`. Neither package is published.

## Tests and proof of equal bits

`tools/gate.sh` builds the release module when Node and `wasm32-unknown-unknown`
are installed. Otherwise this step prints `SKIPPED:`. Its Node scripts use only
the standard library, with no package installation.

`wasm/tests/check-types.mjs` compares JavaScript value exports with the module's
runtime exports and declarations, then compares `Functions` with both precision
objects. It checks that the package is private and has no dependencies.

`wasm/examples/fixture_results.rs` embeds both generated fixture files. It calls
the native numbered dispatcher once per row and checks the expected success or
error field. The 13 `plate` rows per precision use `circular_uniform` with
`edge,a,q,r = 0,1,1,0`, since the ABI has no standalone plate constructor.
Their output tests the constructed plate through bending, rather than exposing D.
Other edge arguments come from the fixture's method column.

The native output has eight tab-separated columns: `R`, precision, function
number, original function/method/case/index, comma-separated argument bits,
comma-separated result bits (or `-`), status, and detail field (or `-`). Bits
are 16 lowercase hex digits of f64, including widened f32 values. A final
`END <count>` records all 11,130 rows, including repeated component rows.
The file is written to `target/wasm/fixture_results.tsv` for reuse by other replays.

`wasm/tests/replay.mjs` rejects module imports, compares every status, field,
and result bit (including NaN and signed zero), checks the final count and
coverage of every function in both precisions, then compares three named
members with `call`. It prints at most 20 differences and fails on any difference.

## Module ABI

All names below have prefix `rm_platesshells_wasm_`. Addresses are unsigned byte offsets in exported `memory`; integer arguments and returns are 32 bits.

| Export suffix | Inputs | Return |
|---|---|---|
| `args` | count | address of zeroed f64 input buffer; 0 above 16777216 |
| `call` | function number | status; evaluates in f64 |
| `call_f32` | function number | status; rounds float inputs to f32, widens outputs to f64 |
| `result_ptr`, `result_len` | none | result address, number of f64 values |
| `error_ptr` | none | address of error record |
| `function_count` | none | 19 |
| `function_name` | function number | static zero terminated text address; 0 if unknown |
| `status_name` | status | static zero terminated kind name address |
| `version` | none | static zero terminated version address |

Call `args(count)`, create a `Float64Array` view and write the inputs, then call `call(number)` or `call_f32(number)`. Read results only on status 0. Each call clears old results; errors leave an empty result list. Obtain views again after an export that can allocate, because memory growth invalidates old views. Input and output buffers live until the next `args` or call; do not free them. Counts must be exact u32 integers in either precision. Edge is exactly 0 (simply supported) or 1 (clamped). Lists longer than 16777216 are refused.

Status is 0, a [C core error code](c-api.md#codes-and-error-details), or 100 (`RM_PLATESSHELLS_WASM_BAD_CALL`, `bad_call`) for unknown functions, wrong lengths, invalid counts or oversized lists. Core errors retain C argument positions, including grouped plate and array arguments. On success the detail is zero. The error record is the C `RmPlatesshellsErrorDetail`, little endian, 208 bytes: `code: i32` at 0, `set: u32` at 4, `expected/found/index: u64` at 8/16/24, `expected_value/found_value: f64` at 32/40, zero terminated `field: char[32]` at 48, and `reason: char[128]` at 80. Numeric presence bits follow the C ABI.

Arguments below are flattened left to right: `plate = e,h,nu`, `size = a,b`, `at = x,y`, `loads = m0,q0`, `patch = xi,eta,u,v`, `load = xi,eta`. All stored arguments and results are f64; no current function has a variable slice. Results: A = `w,slope,mr,mt,qr`; B = `w,slope,mx,qx`; C = `n_meridian,n_hoop`; D = `w,mx,my,mxy`. Numbers follow C export declaration order, starting at zero.

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | `circular_uniform` | plate,edge,a,q,r | A |
| 1 | `annular_uniform` | plate,edge,a,b,q,r | A |
| 2 | `annular_inner_load` | plate,edge,a,b,p,r | A |
| 3 | `circular_point` | plate,edge,a,p,r | A |
| 4 | `circular_patch` | plate,edge,a,q,c,r | A |
| 5 | `cylinder_edge` | plate,radius,loads,x | B |
| 6 | `spherical_dome_weight` | g,radius,phi | C |
| 7 | `spherical_dome_snow` | s,radius,phi | C |
| 8 | `conical_roof_weight` | g,alpha,s | C |
| 9 | `levy_simply_supported` | plate,size,q,at,terms | D |
| 10 | `levy_clamped` | plate,size,q,at,terms | D |
| 11 | `sphere_pressure` | p,radius | C |
| 12 | `cylinder_pressure` | p,radius | C |
| 13 | `cone_pressure` | p,alpha,r0 | C |
| 14 | `ellipsoid_pressure` | p,a,b,phi | C |
| 15 | `torus_pressure` | p,a,r0,phi | C |
| 16 | `navier_uniform` | plate,size,q,at,terms | D |
| 17 | `navier_patch` | plate,size,q,patch,at,terms | D |
| 18 | `navier_point` | plate,size,p,load,at,terms | D |

## JavaScript wrapper

`wasm/js/plates-shells.js` is an ES module for Node 22 and browsers. It exports
`STATUS`, `PlatesShellsError`, and `load`. It has no imports, dependencies, or network
access. The adjacent hand-written `plates-shells.d.ts` declares the API and the
read-only `RoundResult`, `CylinderResult`, `MembraneResult`, and `MomentsResult` types.

`await load(source)` accepts an `ArrayBuffer`, a typed array (including a Node
`Buffer`), a `DataView`, or a compiled `WebAssembly.Module`. Each load creates its own
instance. The returned object has exactly `version` (text), `exports` (the raw module
exports), `functionNames` (a frozen list in module order), `f64`, and `f32`.
Both precision objects have the same members. `f32` rounds inputs in the module and
widens results to JavaScript numbers. Every numerical result comes from the module.

Each member takes positional numbers in the order below. `edge` is 0 for simply
supported and 1 for clamped; `terms` is a u32 integer. Units must be consistent and
angles are radians. Argument groups in the ABI table above are flattened here.

| Member | Module function | Arguments | Result type |
|---|---|---|---|
| `circularUniform` | `circular_uniform` | e,h,nu,edge,a,q,r | RoundResult |
| `annularUniform` | `annular_uniform` | e,h,nu,edge,a,b,q,r | RoundResult |
| `annularInnerLoad` | `annular_inner_load` | e,h,nu,edge,a,b,p,r | RoundResult |
| `circularPoint` | `circular_point` | e,h,nu,edge,a,p,r | RoundResult |
| `circularPatch` | `circular_patch` | e,h,nu,edge,a,q,c,r | RoundResult |
| `cylinderEdge` | `cylinder_edge` | e,h,nu,radius,m0,q0,x | CylinderResult |
| `sphericalDomeWeight` | `spherical_dome_weight` | g,radius,phi | MembraneResult |
| `sphericalDomeSnow` | `spherical_dome_snow` | s,radius,phi | MembraneResult |
| `conicalRoofWeight` | `conical_roof_weight` | g,alpha,s | MembraneResult |
| `levySimplySupported` | `levy_simply_supported` | e,h,nu,a,b,q,x,y,terms | MomentsResult |
| `levyClamped` | `levy_clamped` | e,h,nu,a,b,q,x,y,terms | MomentsResult |
| `spherePressure` | `sphere_pressure` | p,radius | MembraneResult |
| `cylinderPressure` | `cylinder_pressure` | p,radius | MembraneResult |
| `conePressure` | `cone_pressure` | p,alpha,r0 | MembraneResult |
| `ellipsoidPressure` | `ellipsoid_pressure` | p,a,b,phi | MembraneResult |
| `torusPressure` | `torus_pressure` | p,a,r0,phi | MembraneResult |
| `navierUniform` | `navier_uniform` | e,h,nu,a,b,q,x,y,terms | MomentsResult |
| `navierPatch` | `navier_patch` | e,h,nu,a,b,q,xi,eta,u,v,x,y,terms | MomentsResult |
| `navierPoint` | `navier_point` | e,h,nu,a,b,p,xi,eta,x,y,terms | MomentsResult |

`call(name, args)` takes a module function name and a flat array of numbers, for
example `m.f64.call('sphere_pressure', [2, 3])`. Function numbers are discovered
from `functionNames` at load time. Named members come from a single metadata table.
Both forms return frozen result objects with the C Rust struct fields:
`w,slope,mr,mt,shear`, `w,slope,mx,qx`, `n_meridian,n_hoop`, or `w,mx,my,mxy`.
Views of exported memory are made after export calls so memory growth is supported.

`PlatesShellsError` extends `Error`: `status` retains the full C code (including
argument position), `code` is the module's kind name, `input` is the detail's field,
and `reason` is the detail's reason. Compare `status & 255` with the frozen `STATUS`
kinds `OK`, `INVALID_INPUT`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, or `BAD_CALL`.
An unknown function name throws `BAD_CALL` (100), with code `bad_call` and an empty
input, before any module export is called. Other validation is performed by Rust.
The raw exports share the instance's buffers; use wrapper calls sequentially.

## Use from Node

Use Node 22 and run from the repository root. Read the built module as bytes,
then pass them to `load`:

```js
import { readFile } from 'node:fs/promises';
import { load, PlatesShellsError } from './wasm/js/plates-shells.js';
const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm'));
console.log(m.version, m.f64.spherePressure(2, 3));
console.log(m.f32.cylinderPressure(2, 3));
try { m.f64.spherePressure(2, -3); }
catch (error) {
  if (!(error instanceof PlatesShellsError)) throw error;
  console.log(error.status, error.code, error.input, error.reason);
}
```

After building, a Node check for two members is:

```sh
node --input-type=module -e "import {readFileSync} from 'node:fs'; import {load} from './wasm/js/plates-shells.js'; const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm')); console.log(m.f64.spherePressure(2,3), m.f32.cylinderPressure(2,3));"
```

To check declaration member parity, load the module as above, read the declarations
with `readFileSync`, and compare the names matched by
`/interface Functions \{([\s\S]*?)\n\}/` and `/^  (\w+)\(/gm` against
`Object.keys(m.f64)`. The list includes `call` and all 19 named members.

This Node assertion check covers the two named calls, errors, and declaration parity
against a built module (each check completes in under a minute):

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, PlatesShellsError, STATUS} from './wasm/js/plates-shells.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm'));
for (const [precision, member, name] of [
  ['f64', 'spherePressure', 'sphere_pressure'],
  ['f32', 'cylinderPressure', 'cylinder_pressure'],
]) {
  const result = m[precision][member](2, 3);
  assert.ok(Object.isFrozen(result));
  const e = m.exports, prefix = 'rm_platesshells_wasm_';
  const pointer = e[prefix + 'args'](2) >>> 0;
  new Float64Array(e.memory.buffer, pointer, 2).set([2, 3]);
  assert.equal(e[prefix + (precision === 'f64' ? 'call' : 'call_f32')](m.functionNames.indexOf(name)), 0);
  const output = e[prefix + 'result_ptr']() >>> 0;
  const count = e[prefix + 'result_len']();
  assert.deepEqual(Object.values(result), [...new Float64Array(e.memory.buffer, output, count)]);
  console.log(member, result);
}
assert.throws(() => m.f64.spherePressure(2, -3), e =>
  e instanceof PlatesShellsError && e.status === 513 && e.code === 'invalid_input' && e.input === 'radius' && e.reason.length > 0);
assert.throws(() => m.f64.call('unknown', []), e =>
  e instanceof PlatesShellsError && e.status === STATUS.BAD_CALL && e.code === 'bad_call');
const text = readFileSync('wasm/js/plates-shells.d.ts', 'utf8');
const body = text.match(/interface Functions \{([\s\S]*?)\n\}/)[1];
const declared = [...body.matchAll(/^  (\w+)\(/gm)].map(m => m[1]);
assert.deepEqual(declared.sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32), Object.keys(m.f64));
console.log('PASS: core outputs, errors, declaration parity');
JS
```

## Example

[example.mjs](../wasm/js/example.mjs) calls circular, Navier, dome, membrane and
cylinder-edge members, including an f32 call and an invalid radius with all four
error fields. Every printed number comes from the module. Run it from the
repository root after building:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm
```

The gate runs this example and compares its output exactly with the block below.

<!-- expected output of wasm/js/example.mjs -->

```text
circular: w=0.0005078124999999999 mr=203.12499999999997
navier: w=0.002112423945066211 mx=478.91137973195174
dome: meridian=-5325.99748366425 hoop=-3449.828135239478
sphere_f32: meridian=100000 hoop=100000
cylinder_edge: w=-0.00006609735583716728 mx=100
error: status=513 code=invalid_input input=radius reason=must be finite and greater than 0
```

Expanded plate methods are `annularUniformEdges`, `annularRing`, `levyEdgesUniform`, `levyEdgesHydrostatic` and `levyEdgesPoint`, in both `f64` and `f32`. The method `circularOffcentre` (a round plate under one force away from the centre) is also in both. See the [checked JavaScript calls and outputs](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md#functions).

Not offered in JavaScript: `series_sum_aitken` and `series_sum_st`, because a term is a function, and a JavaScript callback across the wasm boundary has no standing design.
