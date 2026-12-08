# @ricemath/plates-shells

Plate and shell formulas of the Rust crate `ricemath-plates-shells`, compiled to one WebAssembly
module with a small JavaScript wrapper. All calculation is in the WebAssembly module; the wrapper
only names the calls. The module has no imports and needs no network access.

```sh
npm install @ricemath/plates-shells
```

Node 22 or later:

```js
import {load, PlatesShellsError} from '@ricemath/plates-shells';

const m = await load(); // no argument: loads plates-shells.wasm of the package
const plate = m.f64.circularUniform(210e9, 0.01, 0.3, 1, 0.5, 1e4, 0);
console.log(m.version, plate.w, plate.mr);
try {
  m.f64.spherePressure(2, -3);
} catch (error) {
  if (error instanceof PlatesShellsError) console.log(error.code, error.input);
}
```

`load(bytes)` takes your own bytes or a compiled `WebAssembly.Module`. In a browser, `load()` fetches
`plates-shells.wasm` next to `plates-shells.js`.

The functions, arguments, results and error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-plates-shells-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
