# ricemath-plates-shells C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1721 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

In C, the library is a thin C99 interface (`capi/`) to the Rust core. It has no formula of its own: its 19 numeric functions call the Rust core and keep the bits of its results. Each has a `double` version and a `float` version (suffix `_f3 <<cut 124 chars by kit>>

## Install

The library is in this repository. It is in no package registry. Build it from a checkout, with the default `std` feature:

```sh
cargo build --release -p ricemath-plates-shells-capi
```

- Supported: Linux with a C99 compiler and a Rust toolchain of version 1.85 or later. The commands below use the Linux `.a` and `.so` files. The file names and the link flags depend on the target.
- Include line: `#include "ricemath_platesshells.h"`. The file is [capi/include/ricemath_platesshells.h](https://github.com/ricemath/ricemath-plates-shells/blob/main/capi/include/ricemath_platesshells.h). Do not edit it. It is generated fro <<cut 20 chars by kit>>
- Link with the static archive:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm -o target/example-static
./target/example-static
```

- Or link with the shared library, with an absolute run-time search path:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_plates_shells_capi \
  -Wl,-rpath,"$PWD/target/release" -o target/example-shared
./target/example-shared
```

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-plates-shells/releases).
The C archive workflow builds these targets:

| Target | System | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64 | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux, ARM64 | `.tar.gz` |
| `x86_64-apple-darwin` | macOS, Intel | `.tar.gz` |
| `aarch64-apple-darwin` | macOS, Apple silicon | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `.zip` |

The name is `ricemath-plates-shells-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-plates-shells-capi-<version>-<target>.zip`.
Each archive has one folder with the same base name.
The folder holds the C99 header in `include/` and the libraries in `lib/`.
It also holds `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Unix archives hold a shared library and a static library.
Windows archives hold a DLL, its `.dll.lib` import library, and a `.lib` static library.
Use a compiler and system libraries that match the target.
Linux archives use the system libraries of Ubuntu 24.04.
The macOS deployment target is 11.0.

Download the archives and `SHA256SUMS.txt` from the same release.
Put all five archives and `SHA256SUMS.txt` in one folder.
Run this command in that folder:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK` before you extract it.
A checksum detects a changed download.
It does not prove who made the archive.
Use the header and library from the same archive.
The link commands in Install show the Linux flags.
Use the library path from the extracted folder.

A `v<version>` or `c-v<version>` tag push can attach these files to a release.
The tag version must match both Cargo manifests.
A manual workflow run only builds and checks the archives.
It does not create or update a release.

## Quick start

The program [example.c](https://github.com/ricemath/ricemath-plates-shells/blob/main/capi/examples/example.c) gets four results (circular plate, rectangular plate, dome, and a `float` call) and then shows one failed call with its full error <<cut 154 chars by kit>>

<!-- expected output of capi/examples/example.c -->

```text
circular: w=0.0005078125 mr=203.125
navier: w=0.00211242394506621 mx=478.911379731952
dome: meridian=-5325.99748366425 hoop=-3449.82813523948
sphere_f32: meridian=100000 hoop=100000
error: code=513 kind=1 name=invalid_input position=1 field=radius reason=must be finite and greater than 0
```

## Functions

Use one unit system and radians. A numeric C name is `rm_platesshells_` followed by the function name. The unsuffixed function takes `double`. The `_f32` function takes `float`; its plate and result struct names also end in `_f32`. Counts a <<cut 196 chars by kit>>

`RmPlatesshellsPlate` holds `e`, `h`, `nu`. Fixed arrays are pointers to consecutive values: `size = [a, b]`, `at = [x, y]`, `load = [xi, eta]`, `patch = [xi, eta, u, v]`, `loads = [m0, q0]`. The caller gives readable, aligned input objects <<cut 246 chars by kit>>

Every numeric call returns an `int32_t` code and takes `out, detail` as its last two arguments. The library checks the pointers in argument order. It writes `out` only on success. It then writes `detail` once, if it is not null. On failure  <<cut 22 chars by kit>>

| Function | Result struct | What it gives |
|---|---|---|
| [`rm_platesshells_circular_uniform`](#circular_uniform) | `RmPlatesshellsResult5` | Tells you how a solid round plate bends when the same pressure pushes on all of it. |
| [`rm_platesshells_circular_point`](#circular_point) | `RmPlatesshellsResult5` | Tells you how a solid round plate bends when one force pushes on its centre. |
| [`rm_platesshells_circular_patch`](#circular_patch) | `RmPlatesshellsResult5` | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. |
| [`rm_platesshells_annular_uniform`](#annular_uniform) | `RmPlatesshellsResult5` | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`rm_platesshells_annular_inner_load`](#annular_inner_load) | `RmPlatesshellsResult5` | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`rm_platesshells_navier_uniform`](#navier_uniform) | `RmPlatesshellsResultMoments` | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`rm_platesshells_navier_patch`](#navier_patch) | `RmPlatesshellsResultMoments` | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`rm_platesshells_navier_point`](#navier_point) | `RmPlatesshellsResultMoments` | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`rm_platesshells_levy_simply_supported`](#levy_simply_supported) | `RmPlatesshellsResultMoments` | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`rm_platesshells_levy_clamped`](#levy_clamped) | `RmPlatesshellsResultMoments` | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`rm_platesshells_sphere_pressure`](#sphere_pressure) | `RmPlatesshellsResult2` | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`rm_platesshells_cylinder_pressure`](#cylinder_pressure) | `RmPlatesshellsResult2` | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`rm_platesshells_cone_pressure`](#cone_pressure) | `RmPlatesshellsResult2` | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`rm_platesshells_ellipsoid_pressure`](#ellipsoid_pressure) | `RmPlatesshellsResult2` | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`rm_platesshells_torus_pressure`](#torus_pressure) | `RmPlatesshellsResult2` | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`rm_platesshells_spherical_dome_weight`](#spherical_dome_weight) | `RmPlatesshellsResult2` | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`rm_platesshells_spherical_dome_snow`](#spherical_dome_snow) | `RmPlatesshellsResult2` | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`rm_platesshells_conical_roof_weight`](#conical_roof_weight) | `RmPlatesshellsResult2` | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`rm_platesshells_cylinder_edge`](#cylinder_edge) | `RmPlatesshellsResult4` | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |

The four result structs have these fields, in this order:

| Struct (the `_f32` twin has `float` fields) | Fields |
|---|---|
| `RmPlatesshellsResult5` | `w, slope, mr, mt, shear` |
| `RmPlatesshellsResultMoments` | `w, mx, my, mxy` |
| `RmPlatesshellsResult2` | `n_meridian, n_hoop` |
| `RmPlatesshellsResult4` | `w, slope, mx, qx` |

The three fixed helpers have no `out` or `detail` and no `_f32` twin:

| C function | Arguments | Return |
|---|---|---|
| `rm_platesshells_error_kind` | `int32_t code` | `int32_t` kind (`code & 255`) |
| `rm_platesshells_error_kind_name` | `int32_t code` | `const char *`, a static text. Do not free or change it. |
| `rm_platesshells_version` | none | `const char *`, a static version text. Do not free or change it. |

### `circular_uniform`

- **In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

- **Call:** `rm_platesshells_circular_uniform` takes `double` and `rm_platesshells_circular_uniform_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_circular_uniform(const RmPlatesshellsPlate *plate, int32_t edge, double a, double q, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `edge` | `int32_t` | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | `double` | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | `double` | pressure | the pressure, in force on each area. A positive value pushes in the direction of positive deflection. | It must be finite. |
| `r` | `double` | length | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult5` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `a` is not finite or not more than 0. It a <<cut 223 chars by kit>>
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  RmPlatesshellsResult5 out;
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 61631 bytes)
