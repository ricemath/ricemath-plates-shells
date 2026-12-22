# Fortran plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1675 chars by kit>>

## In plain words

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 94 chars by kit>>

The Fortran package is a module named `ricemath_platesshells`. It calls the C library of this project through `iso_c_binding`. It never stops your program for a bad input: each function returns a status number, and 0 means all is well.

## Install

You need a Fortran 2018 compiler such as `gfortran`, the `fpm` build tool, and the C library of this project.

Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
cd ricemath-plates-shells
cargo build --release -p ricemath-plates-shells-capi
```

Add the Fortran folder to the `fpm.toml` of your own project:

```toml
[dependencies]
ricemath-platesshells = { path = "ricemath-plates-shells/fortran" }
```

Then build your project and tell the linker which folder holds the C library. The second part of the flag lets the program find the library when it runs.

```sh
lib="$PWD/ricemath-plates-shells/target/release"
fpm run --link-flag "-L$lib -Wl,-rpath,$lib"
```

## How to use it

Put `use ricemath_platesshells` in your program, with `use, intrinsic :: iso_c_binding` for the number kinds. Use `real(c_double)` for the normal functions. Each function of the C library has the same name in Fortran, with the prefix `rm_pl <<cut 64 chars by kit>>

Every function returns a status of kind `c_int32_t`. The last argument, `detail`, is optional. If you leave it out, you only get the status.

### A complete example

This program finds the bending of a thin ball under an inner pressure, then calls the function again with a radius that is not valid.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_platesshells
  implicit none
  type(rm_platesshells_result2) :: res
  type(rm_platesshells_error_detail) :: detail
  integer(c_int32_t) :: status

  ! A ball of radius 2 metres with an inner pressure of 1000.
  status = rm_platesshells_sphere_pressure(1000.0_c_double, 2.0_c_double, res, detail)
  if (status /= RM_PLATESSHELLS_OK) stop 1
  print '(A,F8.1)', 'meridian force: ', res%n_meridian
  print '(A,F8.1)', 'hoop force:     ', res%n_hoop

  ! A radius that is not more than 0 is refused.
  status = rm_platesshells_sphere_pressure(1000.0_c_double, -2.0_c_double, res, detail)
  if (rm_platesshells_error_kind(status) == RM_PLATESSHELLS_INVALID_INPUT) then
    print '(A)', 'the radius is not valid'
  end if
end program example
```

The output is:

```text
meridian force:   1000.0
hoop force:       1000.0
the radius is not valid
```

## Errors

A function that fails returns a status that is not 0. It leaves your result variable as it was, and your program goes on.

- `rm_platesshells_error_kind(status)` gives the kind of the error. The kinds are `RM_PLATESSHELLS_OK`, `RM_PLATESSHELLS_INVALID_INPUT`, `RM_PLATESSHELLS_NULL_POINTER`, `RM_PLATESSHELLS_PANIC` and `RM_PLATESSHELLS_UNKNOWN_ERROR`.
- `rm_platesshells_text(rm_platesshells_error_kind_name(status))` gives the name of the kind as a Fortran string.
- If you pass the `detail` argument, its field `code` holds the same status.
- A bad input, such as a radius that is not more than 0, gives `RM_PLATESSHELLS_INVALID_INPUT`. The "It fails when" line of each function below says which inputs are refused.
- `rm_platesshells_text(rm_platesshells_version())` gives the version of the C library.

## Functions

Each function gives the units of its inputs below. Use one set of units everywhere, for example metres and pascals, and the result is in the same set.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

### `circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

Fortran call: `status = rm_platesshells_circular_uniform(plate, edge, a, q, r, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_circular_uniform_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `edge`: how the rim is held, as an `integer(c_int32_t)`: 0 is simply supported and 1 is clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

### `circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

Fortran call: `status = rm_platesshells_circular_point(plate, edge, a, p, r, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_circular_point_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `edge`: how the rim is held, as an `integer(c_int32_t)`: 0 is simply supported and 1 is clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `p`: the total force at the centre, in a force unit. It must be finite.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

### `circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

Fortran call: `status = rm_platesshells_circular_patch(plate, edge, a, q, c, r, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_circular_patch_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `edge`: how the rim is held, as an `integer(c_int32_t)`: 0 is simply supported and 1 is clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure on the disk, in force on each area. It must be finite.
- `c`: the radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

### `annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

Fortran call: `status = rm_platesshells_annular_uniform(plate, edge, a, b, q, r, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_annular_uniform_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `q`: the pressure, in force on each area. It must be finite.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

### `annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

Fortran call: `status = rm_platesshells_annular_inner_load(plate, edge, a, b, p, r, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_annular_inner_load_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `p`: the total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

### `navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

Fortran call: `status = rm_platesshells_navier_uniform(plate, size, q, at, terms, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_navier_uniform_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

### `navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

Fortran call: `status = rm_platesshells_navier_patch(plate, size, q, patch, at, terms, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_navier_patch_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_p
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 16667 bytes)
