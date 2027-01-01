# ricemath-plates-shells C library, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

In C, the library is a thin C99 interface (`capi/`) to the Rust core. It has no formula of its own: its 19 numeric functions call the Rust core and keep the bits of its results. Each has a `double` version and a `float` version (suffix `_f32`). With three fixed helpers, there are 41 exported C functions. The header also works in C++ (C++11, inside `extern "C"`).

## Install

Build the C library from a source checkout, with the default `std` feature:

```sh
cargo build --release -p ricemath-plates-shells-capi
```

- Supported: Linux with a C99 compiler and a Rust toolchain of version 1.85 or later. The commands below use the Linux `.a` and `.so` files. The file names and the link flags depend on the target.
- Include line: `#include "ricemath_platesshells.h"`. The file is [capi/include/ricemath_platesshells.h](https://github.com/ricemath/ricemath-plates-shells/blob/main/capi/include/ricemath_platesshells.h). Do not edit it. It is generated from `capi/src/lib.rs`.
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
The shared library names itself by its install location: a program finds it through the standard library folders or the rpath it was linked with, not through the build folder.
The C archive workflow builds these targets:

| Target | System | Archive |
|---|---|---|
| `x86_64-unknown-linux-gnu` | Linux, x86-64 | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | Linux, ARM64 | `.tar.gz` |
| `x86_64-apple-darwin` | macOS, Intel | `.tar.gz` |
| `aarch64-apple-darwin` | macOS, Apple silicon | `.tar.gz` |
| `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `.zip` |
| `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | `.zip` |

There are 10 archives in all. The normal archive for each target is built for the baseline
processor and is the recommended one. The level archives are for a fixed processor level:

| Kind | Name | Targets |
|---|---|---|
| Normal (recommended) | `ricemath-plates-shells-capi-<version>-<target>` | all 6 targets above |
| x86-64-v3 | `ricemath-plates-shells-capi-<version>-<target>-x86-64-v3` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` |
| x86-64-v4 | `ricemath-plates-shells-capi-<version>-<target>-x86-64-v4` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` |

The level builds turn off fused multiply-add, so the results have the same bits as the normal
archive. A level archive that the build runner could not run says `built and not run` in the
release text.

On Linux, run `/lib64/ld-linux-x86-64.so.2 --help` to see the levels of your processor
(lines `x86-64-v3 (supported, searched)`). A program stops on a processor below the level of its archive.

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
Put all the archives and `SHA256SUMS.txt` in one folder.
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

The program [example.c](https://github.com/ricemath/ricemath-plates-shells/blob/main/capi/examples/example.c) gets four results (circular plate, rectangular plate, dome, and a `float` call) and then shows one failed call with its full error detail. It is built against both libraries, and its output is the block above. Values print with `%.15g` for `double` and `%.6g` for `float`.

<!-- expected output of capi/examples/example.c -->

```text
circular: w=0.0005078125 mr=203.125
navier: w=0.00211242394506621 mx=478.911379731952
dome: meridian=-5325.99748366425 hoop=-3449.82813523948
sphere_f32: meridian=100000 hoop=100000
error: code=513 kind=1 name=invalid_input position=1 field=radius reason=must be finite and greater than 0
```

## Functions

Use one unit system and radians. A numeric C name is `rm_platesshells_` followed by the function name. The unsuffixed function takes `double`. The `_f32` function takes `float`; its plate and result struct names also end in `_f32`. Counts are `uint32_t` and edge codes are `int32_t`. The error detail type is the same for both precisions. Series calls give the partial sum of the `terms` you ask for. They do not converge by themselves.

`RmPlatesshellsPlate` holds `e`, `h`, `nu`. Fixed arrays are pointers to consecutive values: `size = [a, b]`, `at = [x, y]`, `load = [xi, eta]`, `patch = [xi, eta, u, v]`, `loads = [m0, q0]`. The caller gives readable, aligned input objects and writable `out` and `detail` objects. A non-null pointer must be valid: the library can test for null but cannot test an address or an array length. Keep input, output and detail storage apart. No function allocates memory or takes ownership.

Every numeric call returns an `int32_t` code and takes `out, detail` as its last two arguments. The library checks the pointers in argument order. It writes `out` only on success. It then writes `detail` once, if it is not null. On failure `out` stays unchanged.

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
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  RmPlatesshellsResult5 out;
  int32_t code = rm_platesshells_circular_uniform(&plate, 1, 0.5, 10000, 0, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("circular_uniform: w=%.15g slope=%.15g mr=%.15g mt=%.15g shear=%.15g\n", out.w, out.slope, out.mr, out.mt, out.shear);
  }
```

```text
circular_uniform: w=0.0005078125 slope=-0 mr=203.125 mt=203.125 shear=-0
```

- **Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

- **Call:** `rm_platesshells_circular_point` takes `double` and `rm_platesshells_circular_point_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_circular_point(const RmPlatesshellsPlate *plate, int32_t edge, double a, double p, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `edge` | `int32_t` | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | `double` | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `p` | `double` | force | the total force at the centre, in a force unit. | It must be finite. |
| `r` | `double` | length | the distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult5` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  RmPlatesshellsResult5 out;
  int32_t code = rm_platesshells_circular_point(&plate, 0, 0.5, 1000, 0.25, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("circular_point: w=%.15g slope=%.15g mr=%.15g mt=%.15g shear=%.15g\n", out.w, out.slope, out.mr, out.mt, out.shear);
  }
```

```text
circular_point: w=0.000402752392628536 slope=-0.00151284041595559 mr=71.7065700496118 mt=127.410800131775 shear=-636.619772367581
```

- **Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

- **In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

- **Call:** `rm_platesshells_circular_patch` takes `double` and `rm_platesshells_circular_patch_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_circular_patch(const RmPlatesshellsPlate *plate, int32_t edge, double a, double q, double c, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `edge` | `int32_t` | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | `double` | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | `double` | pressure | the pressure on the disk, in force on each area. | It must be finite. |
| `c` | `double` | length | the radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
| `r` | `double` | length | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult5` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  RmPlatesshellsResult5 out;
  int32_t code = rm_platesshells_circular_patch(&plate, 1, 0.5, 10000, 0.2, 0.1, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("circular_patch: w=%.15g slope=%.15g mr=%.15g mt=%.15g shear=%.15g\n", out.w, out.slope, out.mr, out.mt, out.shear);
  }
```

```text
circular_patch: w=0.000214301822913816 slope=-0.000464771180574561 mr=103.69279514364 mt=112.44279514364 shear=-500
```

- **Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

- **In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

- **Call:** `rm_platesshells_annular_uniform` takes `double` and `rm_platesshells_annular_uniform_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_annular_uniform(const RmPlatesshellsPlate *plate, int32_t edge, double a, double b, double q, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `edge` | `int32_t` | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | `double` | length | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | `double` | length | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `q` | `double` | pressure | the pressure, in force on each area. | It must be finite. |
| `r` | `double` | length | the distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult5` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  RmPlatesshellsResult5 out;
  int32_t code = rm_platesshells_annular_uniform(&plate, 0, 0.5, 0.1, 10000, 0.3, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("annular_uniform: w=%.15g slope=%.15g mr=%.15g mt=%.15g shear=%.15g\n", out.w, out.slope, out.mr, out.mt, out.shear);
  }
```

```text
annular_uniform: w=0.00133989762999458 slope=-0.00617399219660591 mr=280.606073313095 mt=444.33136679594 shear=-1333.33333333333
```

- **Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

- **In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

- **Call:** `rm_platesshells_annular_inner_load` takes `double` and `rm_platesshells_annular_inner_load_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_annular_inner_load(const RmPlatesshellsPlate *plate, int32_t edge, double a, double b, double p, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `edge` | `int32_t` | none | How the rim is held: 0 for simply supported, 1 for clamped. | 0 or 1 |
| `a` | `double` | length | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | `double` | length | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `p` | `double` | force | the total force on the whole inner edge, in a force unit. Do not give a force for each length. | It must be finite. |
| `r` | `double` | length | the distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult5` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mr`: radial bending moment, in moment on each length.
  - `mt`: tangential bending moment, in moment on each length.
  - `shear`: shear force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  RmPlatesshellsResult5 out;
  int32_t code = rm_platesshells_annular_inner_load(&plate, 0, 0.5, 0.1, 500, 0.3, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("annular_inner_load: w=%.15g slope=%.15g mr=%.15g mt=%.15g shear=%.15g\n", out.w, out.slope, out.mr, out.mt, out.shear);
  }
```

```text
annular_inner_load: w=0.000206530320746372 slope=-0.00105088977230276 mr=20.2560634423682 mt=67.3787224170381 shear=-265.258238486492
```

- **Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

- **In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

- **Call:** `rm_platesshells_navier_uniform` takes `double` and `rm_platesshells_navier_uniform_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_navier_uniform(const RmPlatesshellsPlate *plate, const double *size, double q, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `size` | `const double *` | length | the two side lengths `[a, b]`, in a length unit. | not null; points to 2 values; Each must be finite and more than 0. |
| `q` | `double` | pressure | the pressure, in force on each area. | It must be finite. |
| `at` | `const double *` | length | the point `[x, y]` where you want the result. The origin is at one corner. | not null; points to 2 values; The point must be inside the plate. |
| `terms` | `uint32_t` | none | How many terms of the series to add. | 1 or more |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResultMoments` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  double size[2] = {1, 0.8};
  double at[2] = {0.5, 0.4};
  RmPlatesshellsResultMoments out;
  int32_t code = rm_platesshells_navier_uniform(&plate, size, 10000, at, 25, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("navier_uniform: w=%.15g mx=%.15g my=%.15g mxy=%.15g\n", out.w, out.mx, out.my, out.mxy);
  }
```

```text
navier_uniform: w=0.00128371248280286 mx=321.729511186883 my=423.069262002033 mxy=-1.02650095864188e-30
```

- **Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

- **In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

- **Call:** `rm_platesshells_navier_patch` takes `double` and `rm_platesshells_navier_patch_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_navier_patch(const RmPlatesshellsPlate *plate, const double *size, double q, const double *patch, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `size` | `const double *` | length | the two side lengths `[a, b]`, in a length unit. | not null; points to 2 values; Each must be finite and more than 0. |
| `q` | `double` | pressure | the pressure on the patch, in force on each area. | It must be finite. |
| `patch` | `const double *` | length | four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. | not null; points to 4 values; The sides must be more than 0. The whole patch must be inside the plate. |
| `at` | `const double *` | length | the point `[x, y]` where you want the result. The origin is at one corner. | not null; points to 2 values; The point must be inside the plate. |
| `terms` | `uint32_t` | none | How many terms of the series to add. | 1 or more |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResultMoments` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  double size[2] = {1, 0.8};
  double patch[4] = {0.5, 0.4, 0.2, 0.2};
  double at[2] = {0.5, 0.4};
  RmPlatesshellsResultMoments out;
  int32_t code = rm_platesshells_navier_patch(&plate, size, 10000, patch, at, 25, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("navier_patch: w=%.15g mx=%.15g my=%.15g mxy=%.15g\n", out.w, out.mx, out.my, out.mxy);
  }
```

```text
navier_patch: w=0.000170960910771729 mx=75.0056655593217 my=83.8470510969298 mxy=3.57288356375504e-31
```

- **Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

- **In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

- **Call:** `rm_platesshells_navier_point` takes `double` and `rm_platesshells_navier_point_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_navier_point(const RmPlatesshellsPlate *plate, const double *size, double p, const double *load, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `size` | `const double *` | length | the two side lengths `[a, b]`, in a length unit. | not null; points to 2 values; Each must be finite and more than 0. |
| `p` | `double` | force | the force, in a force unit. It is a force and not a pressure. | It must be finite. |
| `load` | `const double *` | length | the point `[x, y]` where the force acts. | not null; points to 2 values; It must be inside the plate. |
| `at` | `const double *` | length | the point `[x, y]` where you want the result. | not null; points to 2 values; It must be inside the plate. |
| `terms` | `uint32_t` | none | How many terms of the series to add. | 1 or more |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResultMoments` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  double size[2] = {1, 0.8};
  double load[2] = {0.5, 0.4};
  double at[2] = {0.5, 0.4};
  RmPlatesshellsResultMoments out;
  int32_t code = rm_platesshells_navier_point(&plate, size, 1000, load, at, 25, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("navier_point: w=%.15g mx=%.15g my=%.15g mxy=%.15g\n", out.w, out.mx, out.my, out.mxy);
  }
```

```text
navier_point: w=0.000463433761047494 mx=372.642781942639 my=403.025266884762 mxy=2.57214763149715e-30
```

- **Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

- **Call:** `rm_platesshells_levy_simply_supported` takes `double` and `rm_platesshells_levy_simply_supported_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_levy_simply_supported(const RmPlatesshellsPlate *plate, const double *size, double q, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `size` | `const double *` | length | the two side lengths `[a, b]`, in a length unit. | not null; points to 2 values; Each must be finite and more than 0. |
| `q` | `double` | pressure | the pressure, in force on each area. | It must be finite. |
| `at` | `const double *` | length | the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | not null; points to 2 values; see meaning |
| `terms` | `uint32_t` | none | How many terms of the series to add. | 1 or more |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResultMoments` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  double size[2] = {1, 0.8};
  double at[2] = {0.5, 0};
  RmPlatesshellsResultMoments out;
  int32_t code = rm_platesshells_levy_simply_supported(&plate, size, 10000, at, 25, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("levy_simply_supported: w=%.15g mx=%.15g my=%.15g mxy=%.15g\n", out.w, out.mx, out.my, out.mxy);
  }
```

```text
levy_simply_supported: w=0.00128371236710729 mx=321.722326952531 my=423.045725924199 mxy=0
```

- **Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

- **Call:** `rm_platesshells_levy_clamped` takes `double` and `rm_platesshells_levy_clamped_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_levy_clamped(const RmPlatesshellsPlate *plate, const double *size, double q, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `size` | `const double *` | length | the two side lengths `[a, b]`, in a length unit. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. | not null; points to 2 values; Each must be finite and more than 0. |
| `q` | `double` | pressure | the pressure, in force on each area. | It must be finite. |
| `at` | `const double *` | length | the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | not null; points to 2 values; see meaning |
| `terms` | `uint32_t` | none | How many terms of the series to add. | 1 or more |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResultMoments` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `mx`: bending moment in x, in moment on each length.
  - `my`: bending moment in y, in moment on each length.
  - `mxy`: twisting moment, in moment on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  double size[2] = {1, 0.8};
  double at[2] = {0.5, 0};
  RmPlatesshellsResultMoments out;
  int32_t code = rm_platesshells_levy_clamped(&plate, size, 10000, at, 25, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("levy_clamped: w=%.15g mx=%.15g my=%.15g mxy=%.15g\n", out.w, out.mx, out.my, out.mxy);
  }
```

```text
levy_clamped: w=0.000485834835398383 mx=133.511413969021 my=244.372792782891 mxy=0
```

- **Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

- **Call:** `rm_platesshells_sphere_pressure` takes `double` and `rm_platesshells_sphere_pressure_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_sphere_pressure(double p, double radius, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | pressure | the inner pressure, in force on each area. | It must be finite. |
| `radius` | `double` | length | the radius of the ball, in a length unit. | It must be finite and more than 0. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `p` is not finite. It also fails when `radius` is not finite or not more than 0. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_sphere_pressure(100000, 2, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("sphere_pressure: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
sphere_pressure: n_meridian=100000 n_hoop=100000
```

- **Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

- **In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

- **Call:** `rm_platesshells_cylinder_pressure` takes `double` and `rm_platesshells_cylinder_pressure_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_cylinder_pressure(double p, double radius, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | pressure | the inner pressure, in force on each area. | It must be finite. |
| `radius` | `double` | length | the radius of the cylinder, in a length unit. Do not give the diameter. | It must be finite and more than 0. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `p` is not finite. It also fails when `radius` is not finite or not more than 0. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_cylinder_pressure(100000, 2, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("cylinder_pressure: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
cylinder_pressure: n_meridian=100000 n_hoop=200000
```

- **Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

- **In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

- **Call:** `rm_platesshells_cone_pressure` takes `double` and `rm_platesshells_cone_pressure_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_cone_pressure(double p, double alpha, double r0, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | pressure | the inner pressure, in force on each area. | It must be finite. |
| `alpha` | `double` | radian | the half angle at the tip of the cone, in radians. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
| `r0` | `double` | length | the radius of the ring where you want the result, in a length unit. Do not give the slant length. | It must be finite and more than 0. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_cone_pressure(100000, 0.5, 2, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("cone_pressure: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
cone_pressure: n_meridian=113949.392732455 n_hoop=227898.78546491
```

- **Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

- **In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

- **Call:** `rm_platesshells_ellipsoid_pressure` takes `double` and `rm_platesshells_ellipsoid_pressure_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_ellipsoid_pressure(double p, double a, double b, double phi, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | pressure | the inner pressure, in force on each area. | It must be finite. |
| `a` | `double` | length | the radius at the equator, in a length unit. | It must be finite and more than 0. |
| `b` | `double` | length | the half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
| `phi` | `double` | radian | the angle between the wall normal and the axis, in radians. | It must be from 0 to about 3.14159. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_ellipsoid_pressure(100000, 2, 1, 0.8, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("ellipsoid_pressure: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
ellipsoid_pressure: n_meridian=125397.412544873 n_hoop=-68191.0230886286
```

- **Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

- **Call:** `rm_platesshells_torus_pressure` takes `double` and `rm_platesshells_torus_pressure_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_torus_pressure(double p, double a, double r0, double phi, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` | pressure | the inner pressure, in force on each area. | It must be finite. |
| `a` | `double` | length | the radius of the tube, in a length unit. | It must be finite and more than 0. |
| `r0` | `double` | length | the distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
| `phi` | `double` | radian | the angle round the tube, in radians. | It must be finite. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_torus_pressure(100000, 0.5, 2, 0.8, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("torus_pressure: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
torus_pressure: n_meridian=46198.3149190104 n_hoop=25000
```

- **Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

- **In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

- **Call:** `rm_platesshells_spherical_dome_weight` takes `double` and `rm_platesshells_spherical_dome_weight_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_spherical_dome_weight(double g, double radius, double phi, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `double` | pressure | the weight of the dome skin on each area, in a force unit on each area. A weight that pulls down is positive. | It must be finite. |
| `radius` | `double` | length | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | `double` | radian | the angle from the top of the dome, in radians. | It must be from 0 up to, but not including, 3.14159. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_spherical_dome_weight(2000, 10, 0.6, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("spherical_dome_weight: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
spherical_dome_weight: n_meridian=-10956.8891532255 n_hoop=-5549.8231449681
```

- **Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

- **In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

- **Call:** `rm_platesshells_spherical_dome_snow` takes `double` and `rm_platesshells_spherical_dome_snow_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_spherical_dome_snow(double s, double radius, double phi, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` | length | the load on each area of the ground, in a force unit on each area. | It must be finite. |
| `radius` | `double` | length | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | `double` | radian | the angle from the top of the dome, in radians. | It must be from 0 to 1.5708 (a quarter turn). |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_spherical_dome_snow(800, 10, 0.6, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("spherical_dome_snow: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
spherical_dome_snow: n_meridian=-4000 n_hoop=-1449.43101790669
```

- **Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

- **In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

- **Call:** `rm_platesshells_conical_roof_weight` takes `double` and `rm_platesshells_conical_roof_weight_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_conical_roof_weight(double g, double alpha, double s, RmPlatesshellsResult2 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `double` | pressure | the weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
| `alpha` | `double` | radian | the half angle at the tip of the cone, in radians. It is not the angle to the ground. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
| `s` | `double` | length | the distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult2` to `out` with these `double` fields:
  - `n_meridian`: meridian membrane force, in force on each length.
  - `n_hoop`: hoop membrane force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsResult2 out;
  int32_t code = rm_platesshells_conical_roof_weight(2000, 0.6, 5, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("conical_roof_weight: n_meridian=%.15g n_hoop=%.15g\n", out.n_meridian, out.n_hoop);
  }
```

```text
conical_roof_weight: n_meridian=-6058.14157256158 n_hoop=-3862.92699602638
```

- **Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

- **In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

- **Call:** `rm_platesshells_cylinder_edge` takes `double` and `rm_platesshells_cylinder_edge_f32` takes `float`. The declaration of the `double` version in the header is:

```c
int32_t rm_platesshells_cylinder_edge(const RmPlatesshellsPlate *plate, double radius, const double *loads, double x, RmPlatesshellsResult4 *out, RmPlatesshellsErrorDetail *detail);
```

  The `_f32` version uses `float`, `const float *` and the struct names with the `_f32` suffix.
- **Inputs:** the last two arguments are `out` (not null; the caller owns it; the function writes it only on success) and `detail` (may be `NULL`; if not null the caller owns it). No function takes ownership of a pointer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `const RmPlatesshellsPlate *` | none | The plate: `e` (Young's modulus), `h` (thickness), `nu` (Poisson's ratio). | not null; `e` and `h` finite and more than 0; `nu` more than -1 and not more than 0.5 |
| `radius` | `double` | length | the radius of the pipe, in a length unit. | It must be finite and more than 0. |
| `loads` | `const double *` | moment, force (each on a length) | two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. | not null; points to 2 values; Both must be finite. |
| `x` | `double` | length | the distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

- **Result:** the function returns an `int32_t` code (0 is success). On success it writes `RmPlatesshellsResult4` to `out` with these `double` fields:
  - `w`: deflection, in length.
  - `slope`: slope, in radian.
  - `mx`: bending moment in x, in moment on each length.
  - `qx`: shear force, in force on each length.
- **Errors:** the code is `RM_PLATESSHELLS_INVALID_INPUT` (plus the position of the argument) when an input breaks a limit above, and `RM_PLATESSHELLS_NULL_POINTER` when a required pointer is null. `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Read the code as the section "Status codes" says, correct that argument and call again.
- **Example:**

```c
  RmPlatesshellsPlate plate = {2.1e11, 0.01, 0.3};
  double loads[2] = {100, 50};
  RmPlatesshellsResult4 out;
  int32_t code = rm_platesshells_cylinder_edge(&plate, 1, loads, 0.2, &out, NULL);
  if (code == RM_PLATESSHELLS_OK) {
    printf("cylinder_edge: w=%.15g slope=%.15g mx=%.15g qx=%.15g\n", out.w, out.slope, out.mx, out.qx);
  }
```

```text
cylinder_edge: w=1.70217672935924e-06 slope=-2.62137569836352e-05 mx=-2.142604441318 qx=-111.503143258121
```

- **Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

## Errors

### Status codes

Success is `RM_PLATESSHELLS_OK` (0). A failure with a known faulty argument returns `kind + 256 * (position + 1)`. `position` is the index of the C argument, counted from 0. `rm_platesshells_error_kind(code)` gives `code & 255`. For a failure, `code / 256 - 1` gives the position, or -1 if no position is known. An invalid plate field maps to the `plate` argument. `m0` and `q0` map to `loads`.

| Kind constant | Value | Name from `rm_platesshells_error_kind_name` | Meaning |
|---|---|---|---|
| `RM_PLATESSHELLS_OK` | 0 | `ok` | Success |
| `RM_PLATESSHELLS_INVALID_INPUT` | 1 | `invalid_input` | An input breaks a limit |
| `RM_PLATESSHELLS_NULL_POINTER` | 2 | `null_pointer` | A required pointer is null |
| `RM_PLATESSHELLS_PANIC` | 3 | `panic` | An internal failure was caught (needs `std` and unwinding) |
| `RM_PLATESSHELLS_UNKNOWN_ERROR` | 4 | `unknown_error` | An error that the library does not know |

`rm_platesshells_error_kind_name(code)` takes a full code. For an unknown kind it gives `unknown`. A panic that aborts cannot return a code.

### Error detail

You own the `RmPlatesshellsErrorDetail` struct. Use the layout of the header. Do not copy it with packing directives.

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | The returned code |
| `set` | `uint32_t` | Bits for the number fields |
| `expected`, `found`, `index` | `uint64_t` | Optional counts and index |
| `expected_value`, `found_value` | `double` | Optional values |
| `field` | `char[32]` | Name of the faulty field or argument |
| `reason` | `char[128]` | Short reason |

The bits are `RM_PLATESSHELLS_DETAIL_EXPECTED` (1), `RM_PLATESSHELLS_DETAIL_FOUND` (2), `RM_PLATESSHELLS_DETAIL_INDEX` (4), `RM_PLATESSHELLS_DETAIL_EXPECTED_VALUE` (8) and `RM_PLATESSHELLS_DETAIL_FOUND_VALUE` (16). Read a number field only when its bit is set. The wrappers now leave the bits and the number fields at zero. On success the whole detail is zero. The texts end with a zero byte and are cut at a character boundary to at most 31 and 127 bytes. A null `detail` never causes an error.

Example of a failed call. The radius is negative:

```c
  RmPlatesshellsResult2 out;
  RmPlatesshellsErrorDetail detail;
  int32_t code = rm_platesshells_sphere_pressure(1e5, -2, &out, &detail);
  printf("code=%d kind=%d name=%s position=%d field=%s reason=%s\n", (int)code,
         (int)rm_platesshells_error_kind(code), rm_platesshells_error_kind_name(code),
         (int)(code / 256 - 1), detail.field, detail.reason);
```

```text
code=513 kind=1 name=invalid_input position=1 field=radius reason=must be finite and greater than 0
```

### `annular_uniform_edges`

Call `rm_platesshells_annular_uniform_edges(plate, edges, a, b, q, r, out, detail)`.

The annular edge pair is [inner, outer]: 0 simply supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain deflection. Radii obey a > b > 0 and b <= r <= a; c is the ring radius in [b,a]. Pressure q has force/area units; p is total ring force. At the ring, shear is the outer-side limit.

Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

```c
int32_t rm_platesshells_annular_uniform_edges(const RmPlatesshellsPlate *plate, const int32_t *edges, double a, double b, double q, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
int32_t rm_platesshells_annular_uniform_edges_f32(const RmPlatesshellsPlate_f32 *plate, const int32_t *edges, float a, float b, float q, float r, RmPlatesshellsResult5_f32 *out, RmPlatesshellsErrorDetail *detail);
```

Example:

```c
RmPlatesshellsPlate plate = {12, 1, .3};
int32_t edges[2] = {1, 3};
RmPlatesshellsResult5 result;
int32_t code = rm_platesshells_annular_uniform_edges(&plate, edges, 1, .2, 1, .5, &result, NULL);
if (code != 0) return 1;
printf("%.10f\n", result.w);
```

```text
0.0132129412
```

### `annular_ring`

Call `rm_platesshells_annular_ring(plate, edges, a, b, p, c, r, out, detail)`.

The annular edge pair is [inner, outer]: 0 simply supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain deflection. Radii obey a > b > 0 and b <= r <= a; c is the ring radius in [b,a]. Pressure q has force/area units; p is total ring force. At the ring, shear is the outer-side limit.

Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

```c
int32_t rm_platesshells_annular_ring(const RmPlatesshellsPlate *plate, const int32_t *edges, double a, double b, double p, double c, double r, RmPlatesshellsResult5 *out, RmPlatesshellsErrorDetail *detail);
int32_t rm_platesshells_annular_ring_f32(const RmPlatesshellsPlate_f32 *plate, const int32_t *edges, float a, float b, float p, float c, float r, RmPlatesshellsResult5_f32 *out, RmPlatesshellsErrorDetail *detail);
```

Example:

```c
RmPlatesshellsPlate plate = {12, 1, .3};
int32_t edges[2] = {1, 3};
RmPlatesshellsResult5 result;
int32_t code = rm_platesshells_annular_ring(&plate, edges, 1, .2, 1, .6, .5, &result, NULL);
if (code != 0) return 1;
printf("%.10f\n", result.w);
```

```text
0.0037226879
```

### `levy_edges_uniform`

Call `rm_platesshells_levy_edges_uniform(plate, edges, size, q, at, terms, out, detail)`.

The Levy edge pair is [lower, upper] at y = -b/2 and b/2: 0 simply supported, 1 clamped, 2 free. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

```c
int32_t rm_platesshells_levy_edges_uniform(const RmPlatesshellsPlate *plate, const int32_t *edges, const double *size, double q, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
int32_t rm_platesshells_levy_edges_uniform_f32(const RmPlatesshellsPlate_f32 *plate, const int32_t *edges, const float *size, float q, const float *at, uint32_t terms, RmPlatesshellsResultMoments_f32 *out, RmPlatesshellsErrorDetail *detail);
```

Example:

```c
RmPlatesshellsPlate plate = {12, 1, .3};
int32_t edges[2] = {1, 2};
double size[2] = {2,3}, at[2] = {1,0};
RmPlatesshellsResultMoments result;
int32_t code = rm_platesshells_levy_edges_uniform(&plate, edges, size, 1, at, 21, &result, NULL);
if (code != 0) return 1;
printf("%.10f\n", result.w);
```

```text
0.1271466928
```

### `levy_edges_hydrostatic`

Call `rm_platesshells_levy_edges_hydrostatic(plate, edges, size, q, at, terms, out, detail)`.

The Levy edge pair is [lower, upper] at y = -b/2 and b/2: 0 simply supported, 1 clamped, 2 free. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

```c
int32_t rm_platesshells_levy_edges_hydrostatic(const RmPlatesshellsPlate *plate, const int32_t *edges, const double *size, const double *q, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
int32_t rm_platesshells_levy_edges_hydrostatic_f32(const RmPlatesshellsPlate_f32 *plate, const int32_t *edges, const float *size, const float *q, const float *at, uint32_t terms, RmPlatesshellsResultMoments_f32 *out, RmPlatesshellsErrorDetail *detail);
```

Example:

```c
RmPlatesshellsPlate plate = {12, 1, .3};
int32_t edges[2] = {1, 2};
double size[2] = {2,3}, at[2] = {1,0};
double q[2] = {1,2};
RmPlatesshellsResultMoments result;
int32_t code = rm_platesshells_levy_edges_hydrostatic(&plate, edges, size, q, at, 21, &result, NULL);
if (code != 0) return 1;
printf("%.10f\n", result.w);
```

```text
0.2025362161
```

### `levy_edges_point`

Call `rm_platesshells_levy_edges_point(plate, edges, size, p, load_at, at, terms, out, detail)`.

The Levy edge pair is [lower, upper] at y = -b/2 and b/2: 0 simply supported, 1 clamped, 2 free. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

```c
int32_t rm_platesshells_levy_edges_point(const RmPlatesshellsPlate *plate, const int32_t *edges, const double *size, double p, const double *load_at, const double *at, uint32_t terms, RmPlatesshellsResultMoments *out, RmPlatesshellsErrorDetail *detail);
int32_t rm_platesshells_levy_edges_point_f32(const RmPlatesshellsPlate_f32 *plate, const int32_t *edges, const float *size, float p, const float *load_at, const float *at, uint32_t terms, RmPlatesshellsResultMoments_f32 *out, RmPlatesshellsErrorDetail *detail);
```

Example:

```c
RmPlatesshellsPlate plate = {12, 1, .3};
int32_t edges[2] = {1, 2};
double size[2] = {2,3}, at[2] = {1,0};
double load_at[2] = {1,.3};
RmPlatesshellsResultMoments result;
int32_t code = rm_platesshells_levy_edges_point(&plate, edges, size, 1, load_at, at, 21, &result, NULL);
if (code != 0) return 1;
printf("%.10f\n", result.w);
```

```text
0.0529118730
```

### `circular_offcentre`

Call `rm_platesshells_circular_offcentre(plate, edge, a, p, c, at, terms, out, detail)`.

The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

The result is four numbers: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite. A null pointer or an invalid input gives an error code and detail. The function takes arrays of numbers and a count of terms, so it has no uncertain form.

```c
int32_t rm_platesshells_circular_offcentre(const RmPlatesshellsPlate *plate, int32_t edge, double a, double p, double c, const double *at, uint32_t terms, RmPlatesshellsResultOffcentre *out, RmPlatesshellsErrorDetail *detail);
int32_t rm_platesshells_circular_offcentre_f32(const RmPlatesshellsPlate_f32 *plate, int32_t edge, float a, float p, float c, const float *at, uint32_t terms, RmPlatesshellsResultOffcentre_f32 *out, RmPlatesshellsErrorDetail *detail);
```

Example:

```c
RmPlatesshellsPlate plate = {12, 1, .3};
double at[2] = {.5, 1};
RmPlatesshellsResultOffcentre result;
int32_t code = rm_platesshells_circular_offcentre(&plate, 1, 1, 1, .5, at, 60, &result, NULL);
if (code != 0) return 1;
printf("%.10f\n", result.w);
```

```text
0.0050336094
```

## Number types

The plain functions take and give `double`; `_f32` takes and gives `float`.
The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input, including fields of a plate and elements of a fixed array. Their results
are the same double records as the plain calls: these index entries are rounded
forms, not exact formulas. Each ratio rounds once. A zero denominator or an
integer that double cannot represent is an error, with no output write.
The `_i64` forms take `int64_t` instead and give the same results as `_ratio`.
An `int32_t` enters `_i64` without loss. Use `_i64` because C silently changes
an `int64_t` to double, including integers above 2^53 that double cannot hold.
The library uses no allocation for these conversions. Counts remain `uint32_t`,
and edge codes remain `int32_t`. Angles are in radians.

For example, each call below returns status 0 and prints membrane forces 4 and 4:

```c
RmPlatesshellsResult2 out;
RmPlatesshellsResult2_f32 small;
rm_platesshells_sphere_pressure(4.0, 2.0, &out, NULL);
printf("%.0f %.0f\n", out.n_meridian, out.n_hoop);
rm_platesshells_sphere_pressure_f32(4.0f, 2.0f, &small, NULL);
printf("%.0f %.0f\n", (double)small.n_meridian, (double)small.n_hoop);
rm_platesshells_sphere_pressure_i64(4, 2, &out, NULL);
printf("%.0f %.0f\n", out.n_meridian, out.n_hoop);
rm_ratio pressure = {4, 1}, radius = {2, 1};
rm_platesshells_sphere_pressure_ratio(pressure, radius, &out, NULL);
printf("%.0f %.0f\n", out.n_meridian, out.n_hoop);
```

```text
4 4
4 4
4 4
4 4
```

The integer 9007199254740993 is refused by `_i64` and by `_ratio` with denominator
1. A float input above `FLT_MAX` becomes infinity before the `_f32` call and is
refused by the existing finite-input checks. The existing `_f32` arithmetic and
plain functions retain their results.

<!-- c-number-forms:begin -->
The following index entries have no C number forms because the present C binding
does not carry their inputs or results. This includes variable slices, callbacks
and records with no C layout. Fixed arrays and plate records in the present
binding use caller memory and stack conversion, with no library allocation.

The `_ratio` and `_i64` forms of `levy_edges_hydrostatic` are absent
because the index marks them `-`.

`sphere_pressure_batch`, `cylinder_pressure_batch`, `series_sum_st`, `series_sum_aitken`.
<!-- c-number-forms:end -->

## Threads

The library keeps no error state. Threads can call it at the same time when each has its own `out` and `detail`. Shared inputs must not change during the calls.

## Accuracy

The C functions keep the bits of the Rust core. The core was compared with mpmath at 60 digits and with numpy in `float64`. The worst difference is less than 8 units of rounding of the type in all cases, except `cylinder_edge` (80.2 for `double`, 59.0 for `float`). The library makes no other accuracy claim.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** the library has a C interface. It has 41 exported functions, error details, and an example that you can link in a static or a shared way. It was available from this repository.

## Numbers with an uncertainty

This part is optional. A program that does not use it needs only `ricemath_platesshells.h` and sees none of these names. The optional header `ricemath_platesshells_uncertain.h` includes the plain header and adds a `_u` form of each function for the plate and shell loads (circular, annular and membrane functions). The Rust core gives the rules: the value of an uncertain result has the same bits as the plain result, and the standard deviation follows from the partial derivatives of the plain function.

Each real input becomes one `rm_measured` (`value`, `std_dev`), in the order of the plain function. The `std_dev` has the unit of its input; an exact input has `std_dev` 0. Each output is an `rm_measured_out` (`value`, `std_dev`, `note`). A plate is a `RmPlatesshellsMeasuredPlate` with measured `e`, `h` and `nu`.

| Plain call | Uncertain call |
|---|---|
| `rm_platesshells_sphere_pressure(3.0, 2.0, &out, &detail)` | `rm_platesshells_sphere_pressure_u(p, radius, &out_u, &detail)` |

The plain call has `double` inputs and a `RmPlatesshellsResult2`. In the uncertain call `p` and `radius` are `rm_measured` values, for example `rm_measured p = {3.0, 0.1};`, and `out_u` is a `RmPlatesshellsUncertain2`. Each `_f32_u` function has `float` types (`rm_measured_f32`, `rm_measured_out_f32`).

### How to read note

Read `note` of every output. A note of 0 means nothing to report. Otherwise the note is `kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: an input, plus or minus 2 standard deviations, leaves its range or reaches a seam; the result is valid. Kind 2 is `unavailable`: `value` and `std_dev` are NaN. A call with a warning, or with some outputs unavailable, returns status 0. `rm_platesshells_note_text(note)` gives a static text.

An error returns a nonzero status and writes nothing to the output. The new kinds are 5 (`RM_PLATESSHELLS_BAD_STD_DEV`: a `std_dev` that is negative, infinite or NaN; the detail names it), 6 (`RM_PLATESSHELLS_BAD_CORRELATION`) and 7 (`RM_PLATESSHELLS_UNAVAILABLE`: no output is available). A nominal value outside its range gives the plain error.

### Linked inputs and other languages

The `_propagate` functions take all real inputs in arrays: `value`, `std_dev`, `corr` (n x n, row-major, `NULL` for independent inputs), and write `out_value`, `out_std_dev`, `out_note` and `out_grad` (outputs x inputs, row-major, may be `NULL`). A plate function takes `edge` first, and a plate gives `e`, `h`, `nu` first in the arrays. `out_grad` holds the full partial derivative of every input, also of an exact input. There is only a `double` form.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

### `series_sum_st`

- **In plain words:** Adds up the terms of a series one at a time, and stops when the next term is small against the sum. Use it for a series of terms you can compute one by one. It is not a test that the series converges: a divergent series can also stop this way.

- **Call:** `rm_platesshells_series_sum_st` takes `double` only. The term is a C callback that gives the `k`-th term, counted from 0. The declaration in the header is:

```c
int32_t rm_platesshells_series_sum_st(RmPlatesshellsTermFn term, void *ctx, uint32_t max_terms, double rel_tol, double *out_sum, uint32_t *out_terms, RmPlatesshellsErrorDetail *detail);
```

- **Inputs:** `term` (not null) is called with `k` and the caller's `ctx`, which is passed through unchanged. `max_terms` is at least 1; `rel_tol` is finite and greater than 0. `out_sum` and `out_terms` are not null and are written only on success. `detail` may be `NULL`.

### `series_sum_aitken`

- **In plain words:** Adds up the terms of a series and uses Aitken's delta-squared step to speed up an alternating or slowly settling series. Use it when the plain sum settles slowly.

- **Call:** `rm_platesshells_series_sum_aitken` takes `double` only, with the same term callback as `series_sum_st`. The declaration in the header is:

```c
int32_t rm_platesshells_series_sum_aitken(RmPlatesshellsTermFn term, void *ctx, uint32_t max_terms, double rel_tol, double *out_sum, uint32_t *out_terms, RmPlatesshellsErrorDetail *detail);
```

- **Inputs:** as for `series_sum_st`, but `max_terms` is at least 3. The results agree with the Rust functions `series_sum_st` and `series_sum_aitken` in the module `convergence` of the crate.

## Technical notes

- The header generator is `python3 -I tools/gen_capi.py`. Check it with `python3 -I tools/gen_capi.py --check`. The header supports C99 and C++11.
- The gate builds both libraries on Linux, compares the example output with the block in "Quick start", and runs the examples of the function sections (test `capi/tests/page.rs`).

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Rust uncertainty array forms

The following Rust forms are not exported; the C form comes with its own task.
Their plain C functions remain available.

- `annular_uniform_edges_u`: not exported, the C form comes with its own task.
- `annular_ring_u`: not exported, the C form comes with its own task.
- `circular_offcentre_u`: not exported, the C form comes with its own task.
- `cylinder_edge_u`: not exported, the C form comes with its own task.
- `levy_simply_supported_u`: not exported, the C form comes with its own task.
- `levy_clamped_u`: not exported, the C form comes with its own task.
- `levy_edges_uniform_u`: not exported, the C form comes with its own task.
- `levy_edges_hydrostatic_u`: not exported, the C form comes with its own task.
- `levy_edges_point_u`: not exported, the C form comes with its own task.
- `navier_uniform_u`: not exported, the C form comes with its own task.
- `navier_patch_u`: not exported, the C form comes with its own task.
- `navier_point_u`: not exported, the C form comes with its own task.
