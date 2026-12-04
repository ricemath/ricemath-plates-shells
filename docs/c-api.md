# C library

`capi/` is a thin C99 interface to `ricemath-plates-shells`. It has no formula of its
own: its 19 numeric functions call the Rust core and preserve the bits of its
results. Each has a `double` and a `float` version; with three fixed helpers, there
are 41 exported C functions. The library is not published.

Use a consistent unit system and radians. The physical scope, input domains and
sign conventions are those of the [Rust function index](../README.md#function-index)
and the [guides](guide/index.md). Series calls return the partial sum requested by
`terms`, not an automatically converged result.

## Build and link

From the repository root, build with the default `std` feature:

```sh
cargo build --release -p ricemath-plates-shells-capi
```

The header is [ricemath_platesshells.h](../capi/include/ricemath_platesshells.h).
It is generated from `capi/src/lib.rs`, without a separate binding dependency:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

Do not edit the generated header. It supports C99 and C++11 (with `extern "C"`).
On Linux, link the [example](../capi/examples/example.c) with the static archive:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm -o target/example-static
./target/example-static
```

Or link with the shared library, using an absolute runtime search path:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_plates_shells_capi \
  -Wl,-rpath,"$PWD/target/release" -o target/example-shared
./target/example-shared
```

These commands use the Linux `.a` and `.so` artifacts; native library suffixes
and system link flags depend on the target. The gate builds both forms on Linux
and compares their output to the block below.

## Names, arguments and results

A numeric C name is `rm_platesshells_` followed by the Rust function name. The
unsuffixed function takes `double`; the `_f32` function takes `float`. Its plate
and result struct names also gain `_f32`. Counts remain `uint32_t`, edge codes
remain `int32_t`, and the error detail type is the same for both precisions.

`RmPlatesshellsPlate` contains `e`, `h`, `nu`. The wrapper constructs and validates
Rust `Plate::new(e, h, nu)` on each call, including its computed rigidity.
`edge = 0` means simply supported; `edge = 1` means clamped.
Fixed arrays are pointers to consecutive elements: `size = [a, b]`, `at = [x, y]`,
`load = [xi, eta]`, `patch = [xi, eta, u, v]`, `loads = [m0, q0]`.

The caller supplies readable, properly aligned input objects and writable output
and detail objects of the declared types. Array pointers must cover the complete
array. Keep input, output and detail storage separate. A non-null pointer must
be valid; the library can check null but cannot check arbitrary addresses or
array lengths. There is no allocation or ownership transfer.

Every numeric call returns an `int32_t` code and takes `out, detail` as its last
two arguments. The wrapper checks non-detail pointers in argument order before
calling the core. It writes `out` only on success and then writes `detail` once,
if provided. On failure the output is unchanged. `detail = NULL` is permitted.

The result structs contain these fields in order:

| Struct (also available with `_f32`) | Fields | Rust result |
|---|---|---|
| `RmPlatesshellsResult5` | `w, slope, mr, mt, shear` | `[w, slope, mr, mt, qr]` |
| `RmPlatesshellsResultMoments` | `w, mx, my, mxy` | `[w, mx, my, mxy]` |
| `RmPlatesshellsResult2` | `n_meridian, n_hoop` | `[n_meridian, n_hoop]` |
| `RmPlatesshellsResult4` | `w, slope, mx, qx` | `[w, slope, mx, qx]` |

## Codes and error details

Success is `RM_PLATESSHELLS_OK` (0). A failure with a known faulty argument
returns `kind + 256 * (position + 1)`, where `position` is its C argument index,
counted from zero. `rm_platesshells_error_kind(code)` gives `code & 255`.
For a failure, `code / 256 - 1` gives the position, or -1 if no position is known.
An invalid plate field maps to the `plate` argument; `m0` and `q0` map to `loads`.
A core error whose field does not match a C argument has no encoded position.

| Kind constant (`RM_PLATESSHELLS_` prefix) | Value | Name returned by `error_kind_name(code)` | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Core input validation failed |
| `NULL_POINTER` | 2 | `null_pointer` | Required pointer is null |
| `PANIC` | 3 | `panic` | Internal panic caught with `std` and unwinding |
| `UNKNOWN_ERROR` | 4 | `unknown_error` | Unrecognized core error |

`rm_platesshells_error_kind_name(code)` accepts a full code and returns a static,
zero-terminated string; an unrecognized kind gives `unknown`. Do not free or
modify it. Panic recovery requires unwinding; an aborting panic cannot return a
code.

The caller-owned `RmPlatesshellsErrorDetail` has the following fields. Use the
header's layout rather than reproducing it with packing directives.

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | The returned code |
| `set` | `uint32_t` | Presence bits for numeric detail fields |
| `expected`, `found`, `index` | `uint64_t` | Optional counts and index |
| `expected_value`, `found_value` | `double` | Optional numeric values |
| `field` | `char[32]` | Core field name or C argument name |
| `reason` | `char[128]` | Short explanation |

The presence bits are `RM_PLATESSHELLS_DETAIL_EXPECTED` (1), `_FOUND` (2),
`_INDEX` (4), `_EXPECTED_VALUE` (8), and `_FOUND_VALUE` (16), each with the same
`RM_PLATESSHELLS_DETAIL` prefix. Read a numeric field only when its bit is set.
The current wrappers leave these bits and numeric fields zero. On success the
entire detail is zero. Error texts are zero-terminated and cut at a character
boundary to at most 31 and 127 bytes, respectively. A null detail never causes an
error and is not an argument position reported by a null-pointer check.

## Threads

The library keeps no error state: no thread-local error, mutable static error or
stored result. Threads can call it concurrently with separate caller-owned
outputs and details. Shared inputs must remain unchanged during the calls.
`rm_platesshells_version()` returns a static, zero-terminated version string;
do not free or modify it.

## Function table

Each numeric row describes both `rm_platesshells_<name>` and
`rm_platesshells_<name>_f32`; the C function column omits only that common prefix
and the precision suffix. Arguments are in C order, followed by `out, detail`.
`plate`, fixed arrays and `out` are pointers. The output column names the
unsuffixed struct; use its `_f32` twin for the float call. Rust functions are
exported at the `ricemath_plates_shells` crate root.

| C function name after `rm_platesshells_` | Input arguments | Output struct | Rust function |
|---|---|---|---|
| `circular_uniform` | `plate, edge, a, q, r` | `RmPlatesshellsResult5` | `circular_uniform` |
| `circular_point` | `plate, edge, a, p, r` | `RmPlatesshellsResult5` | `circular_point` |
| `circular_patch` | `plate, edge, a, q, c, r` | `RmPlatesshellsResult5` | `circular_patch` |
| `annular_uniform` | `plate, edge, a, b, q, r` | `RmPlatesshellsResult5` | `annular_uniform` |
| `annular_inner_load` | `plate, edge, a, b, p, r` | `RmPlatesshellsResult5` | `annular_inner_load` |
| `navier_uniform` | `plate, size, q, at, terms` | `RmPlatesshellsResultMoments` | `navier_uniform` |
| `navier_patch` | `plate, size, q, patch, at, terms` | `RmPlatesshellsResultMoments` | `navier_patch` |
| `navier_point` | `plate, size, p, load, at, terms` | `RmPlatesshellsResultMoments` | `navier_point` |
| `levy_simply_supported` | `plate, size, q, at, terms` | `RmPlatesshellsResultMoments` | `levy_simply_supported` |
| `levy_clamped` | `plate, size, q, at, terms` | `RmPlatesshellsResultMoments` | `levy_clamped` |
| `sphere_pressure` | `p, radius` | `RmPlatesshellsResult2` | `sphere_pressure` |
| `cylinder_pressure` | `p, radius` | `RmPlatesshellsResult2` | `cylinder_pressure` |
| `cone_pressure` | `p, alpha, r0` | `RmPlatesshellsResult2` | `cone_pressure` |
| `ellipsoid_pressure` | `p, a, b, phi` | `RmPlatesshellsResult2` | `ellipsoid_pressure` |
| `torus_pressure` | `p, a, r0, phi` | `RmPlatesshellsResult2` | `torus_pressure` |
| `spherical_dome_weight` | `g, radius, phi` | `RmPlatesshellsResult2` | `spherical_dome_weight` |
| `spherical_dome_snow` | `s, radius, phi` | `RmPlatesshellsResult2` | `spherical_dome_snow` |
| `conical_roof_weight` | `g, alpha, s` | `RmPlatesshellsResult2` | `conical_roof_weight` |
| `cylinder_edge` | `plate, radius, loads, x` | `RmPlatesshellsResult4` | `cylinder_edge` |

The three fixed C helpers have no `out` or `detail` argument and no `_f32` twin:

| C function | Arguments | Direct return | Rust C wrapper |
|---|---|---|---|
| `rm_platesshells_error_kind` | `int32_t code` | `int32_t` kind | `rm_platesshells_error_kind` |
| `rm_platesshells_error_kind_name` | `int32_t code` | `const char *` name | `rm_platesshells_error_kind_name` |
| `rm_platesshells_version` | none | `const char *` version | `rm_platesshells_version` |

## Example

[example.c](../capi/examples/example.c) calls circular, Navier, dome and membrane
modules, including a float call and a failed call with its full error detail.
The gate compiles the C99 program against both libraries and compares their
output to this block. Values use `%.15g` for double and `%.6g` for float.

<!-- expected output of capi/examples/example.c -->

```text
circular: w=0.0005078125 mr=203.125
navier: w=0.00211242394506621 mx=478.911379731952
dome: meridian=-5325.99748366425 hoop=-3449.82813523948
sphere_f32: meridian=100000 hoop=100000
error: code=513 kind=1 name=invalid_input position=1 field=radius reason=must be finite and greater than 0
```
