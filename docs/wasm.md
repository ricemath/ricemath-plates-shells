# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: workspace member, numbered calls, module ABI | Implemented; native tests pass |
| 2: JavaScript wrapper | Pending |
| 3: gate types check and fixture replay | Pending |
| 4: wrapper guide and example | Pending |

`wasm/` is a plain C ABI over the Rust core, with no formulas or binding framework. It is not published. Build with: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-plates-shells-wasm`. The target must be installed. The intended import list is `[]`; this session could not inspect imports or measure size because that target was unavailable.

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
