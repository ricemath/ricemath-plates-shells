# Fortran plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

## In plain words

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library gives you the bending, the slopes, the moments and the forces.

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

Put `use ricemath_platesshells` in your program, with `use, intrinsic :: iso_c_binding` for the number kinds. Use `real(c_double)` for the normal functions. Each function of the C library has the same name in Fortran, with the prefix `rm_platesshells_`. The names that end in `_f32` take `real(c_float)`.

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

## Expanded plate loads

Declare `r5` as `type(rm_platesshells_result5)` and `rm` as
`type(rm_platesshells_result_moments)` for these examples.

### `annular_uniform_edges`

Call `status = rm_platesshells_annular_uniform_edges(plate, edges, a, b, q, r, out)`.
Use `rm_platesshells_annular_uniform_edges_f32` with `real(c_float)` inputs for single precision.
The optional final argument is `detail`. Edges use `integer(c_int32_t)` pairs.

Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns Result5(w, slope, mr, mt, shear). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
Annular results use `rm_platesshells_result5`; Levy results use
`rm_platesshells_result_moments`. Their `_f32` forms use the matching result type.
On failure the output is unchanged and the returned status describes the error.

Example, using `plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)`:

```fortran
status = rm_platesshells_annular_uniform_edges(plate, &
  [1_c_int32_t,3_c_int32_t], 1.0_c_double, 0.2_c_double, 1.0_c_double, 0.5_c_double, r5, detail)
print '(A,F0.10)', 'annular_uniform_edges w=', r5%w
```

```text
annular_uniform_edges w=.0132129412
```

### `annular_ring`

Call `status = rm_platesshells_annular_ring(plate, edges, a, b, p, c, r, out)`.
Use `rm_platesshells_annular_ring_f32` with `real(c_float)` inputs for single precision.
The optional final argument is `detail`. Edges use `integer(c_int32_t)` pairs.

Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns Result5(w, slope, mr, mt, shear). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
Annular results use `rm_platesshells_result5`; Levy results use
`rm_platesshells_result_moments`. Their `_f32` forms use the matching result type.
On failure the output is unchanged and the returned status describes the error.

Example, using `plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)`:

```fortran
status = rm_platesshells_annular_ring(plate, &
  [1_c_int32_t,3_c_int32_t], 1.0_c_double, 0.2_c_double, 1.0_c_double, 0.6_c_double, 0.5_c_double, r5, detail)
print '(A,F0.10)', 'annular_ring w=', r5%w
```

```text
annular_ring w=.0037226879
```

### `levy_edges_uniform`

Call `status = rm_platesshells_levy_edges_uniform(plate, edges, dims, q, at, terms, out)`.
Use `rm_platesshells_levy_edges_uniform_f32` with `real(c_float)` inputs for single precision.
The optional final argument is `detail`. Edges use `integer(c_int32_t)` pairs.

The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns RectangularResult(w, mx, my, mxy). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
Annular results use `rm_platesshells_result5`; Levy results use
`rm_platesshells_result_moments`. Their `_f32` forms use the matching result type.
On failure the output is unchanged and the returned status describes the error.

Example, using `plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)`:

```fortran
status = rm_platesshells_levy_edges_uniform(plate, &
  [1_c_int32_t,2_c_int32_t], [2.0_c_double,3.0_c_double], 1.0_c_double, [1.0_c_double,0.0_c_double], &
    21_c_int32_t, rm, detail)
print '(A,F0.10)', 'levy_edges_uniform w=', rm%w
```

```text
levy_edges_uniform w=.1271466928
```

### `levy_edges_hydrostatic`

Call `status = rm_platesshells_levy_edges_hydrostatic(plate, edges, dims, q, at, terms, out)`.
Use `rm_platesshells_levy_edges_hydrostatic_f32` with `real(c_float)` inputs for single precision.
The optional final argument is `detail`. Edges use `integer(c_int32_t)` pairs.

The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns RectangularResult(w, mx, my, mxy). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
Annular results use `rm_platesshells_result5`; Levy results use
`rm_platesshells_result_moments`. Their `_f32` forms use the matching result type.
On failure the output is unchanged and the returned status describes the error.

Example, using `plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)`:

```fortran
status = rm_platesshells_levy_edges_hydrostatic(plate, &
  [1_c_int32_t,2_c_int32_t], [2.0_c_double,3.0_c_double], [1.0_c_double,2.0_c_double], [1.0_c_double, &
    0.0_c_double], 21_c_int32_t, rm, detail)
print '(A,F0.10)', 'levy_edges_hydrostatic w=', rm%w
```

```text
levy_edges_hydrostatic w=.2025362161
```

### `levy_edges_point`

Call `status = rm_platesshells_levy_edges_point(plate, edges, dims, p, load_at, at, terms, out)`.
Use `rm_platesshells_levy_edges_point_f32` with `real(c_float)` inputs for single precision.
The optional final argument is `detail`. Edges use `integer(c_int32_t)` pairs.

The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns RectangularResult(w, mx, my, mxy). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
Annular results use `rm_platesshells_result5`; Levy results use
`rm_platesshells_result_moments`. Their `_f32` forms use the matching result type.
On failure the output is unchanged and the returned status describes the error.

Example, using `plate = rm_platesshells_plate(12.0_c_double, 1.0_c_double, 0.3_c_double)`:

```fortran
status = rm_platesshells_levy_edges_point(plate, &
  [1_c_int32_t,2_c_int32_t], [2.0_c_double,3.0_c_double], 1.0_c_double, [1.0_c_double,0.3_c_double], &
    [1.0_c_double,0.0_c_double], 21_c_int32_t, rm, detail)
print '(A,F0.10)', 'levy_edges_point w=', rm%w
```

```text
levy_edges_point w=.0529118730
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
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure on the patch, in force on each area. It must be finite.
- `patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

### `navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

Fortran call: `status = rm_platesshells_navier_point(plate, size, p, load, at, terms, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_navier_point_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `p`: the force, in a force unit. It must be finite. It is a force and not a pressure.
- `load`: the point `[x, y]` where the force acts. It must be inside the plate.
- `at`: the point `[x, y]` where you want the result. It must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

### `levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

Fortran call: `status = rm_platesshells_levy_simply_supported(plate, size, q, at, terms, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_levy_simply_supported_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

### `levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

Fortran call: `status = rm_platesshells_levy_clamped(plate, size, q, at, terms, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_levy_clamped_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the plate, made with `rm_platesshells_plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

### `circular_offcentre`

**In plain words:** Tells you how a round plate bends when one force pushes on it away from the centre.

Fortran call: `status = rm_platesshells_circular_offcentre(plate, edge, a, p, c, at, terms, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_circular_offcentre_f32` with `real(c_float)` values. `out` is `rm_platesshells_result_offcentre` with the fields `w`, `mr`, `mt`, `mrt`.

**Inputs:** `edge` is 0 (simply supported) or 1 (clamped). The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

**Result:** The result is four numbers: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite.

### `sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

Fortran call: `status = rm_platesshells_sphere_pressure(p, radius, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_sphere_pressure_f32` with `real(c_float)` values.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

### `cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

Fortran call: `status = rm_platesshells_cylinder_pressure(p, radius, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_cylinder_pressure_f32` with `real(c_float)` values.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

### `cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

Fortran call: `status = rm_platesshells_cone_pressure(p, alpha, r0, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_cone_pressure_f32` with `real(c_float)` values.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

### `ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

Fortran call: `status = rm_platesshells_ellipsoid_pressure(p, a, b, phi, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_ellipsoid_pressure_f32` with `real(c_float)` values.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

### `torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

Fortran call: `status = rm_platesshells_torus_pressure(p, a, r0, phi, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_torus_pressure_f32` with `real(c_float)` values.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

### `spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

Fortran call: `status = rm_platesshells_spherical_dome_weight(g, radius, phi, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_spherical_dome_weight_f32` with `real(c_float)` values.

**Inputs:**
- `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

### `spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

Fortran call: `status = rm_platesshells_spherical_dome_snow(s, radius, phi, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_spherical_dome_snow_f32` with `real(c_float)` values.

**Inputs:**
- `s`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

### `conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

Fortran call: `status = rm_platesshells_conical_roof_weight(g, alpha, s, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_conical_roof_weight_f32` with `real(c_float)` values.

**Inputs:**
- `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

### `cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

Fortran call: `status = rm_platesshells_cylinder_edge(plate, radius, loads, x, out, detail)`. Leave out `detail` if you do not need it. For single precision use `rm_platesshells_cylinder_edge_f32` with `real(c_float)` values.

**Inputs:**
- `plate`: the wall material and thickness, from `Plate::new`. Its thickness must be the thickness of the shell.
- `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite.
- `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

### `series_sum_st`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

Fortran call: `status = rm_platesshells_series_sum_st(term, ctx, max_terms, rel_tol, out_sum, out_terms, detail)`. Leave out `detail` if you do not need it. There is no single precision form: the C library has only double callbacks for this function.

**Inputs:**
- `term`: a function with `bind(c)` that gets `k` (`integer(c_int32_t), value`, counted from 0) and `ctx` (`type(c_ptr), value`) and gives a finite dimensionless `real(c_double)` term. Write it as a module procedure (an internal procedure needs an executable stack). An error must not leave this function.
- `ctx`: a pointer that is given back to `term` as it is. Use `c_null_ptr` if you need none.
- `max_terms`: how many terms at most, at least 1.
- `rel_tol`: a finite positive dimensionless relative tolerance.

**Result:** `out_sum`, the dimensionless sum, and `out_terms`, the number of terms used.

**It fails when:** `max_terms` is less than 1, `rel_tol` is not finite or not more than 0, a term or the sum is not finite, or the stop rule does not hold within `max_terms`. On failure `out_sum` and `out_terms` stay as they were.

**Method:** ST adds terms in order and stops when the last term magnitude is at most `rel_tol` times the sum magnitude.

**Example:** the terms `0.5**k` (call `term` as `geometric`), `max_terms` 500 and `rel_tol` 1e-12 for ST, and `max_terms` 100 for Aitken.

```text
series_sum_st status=0 sum= 1.999999999998181E+00 terms=40
```

### `series_sum_aitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

Fortran call: `status = rm_platesshells_series_sum_aitken(term, ctx, max_terms, rel_tol, out_sum, out_terms, detail)`. Leave out `detail` if you do not need it. There is no single precision form: the C library has only double callbacks for this function.

**Inputs:**
- `term`: a function with `bind(c)` that gets `k` (`integer(c_int32_t), value`, counted from 0) and `ctx` (`type(c_ptr), value`) and gives a finite dimensionless `real(c_double)` term. Write it as a module procedure (an internal procedure needs an executable stack). An error must not leave this function.
- `ctx`: a pointer that is given back to `term` as it is. Use `c_null_ptr` if you need none.
- `max_terms`: how many terms at most, at least 3.
- `rel_tol`: a finite positive dimensionless relative tolerance.

**Result:** `out_sum`, the dimensionless sum, and `out_terms`, the number of terms used.

**It fails when:** `max_terms` is less than 3, `rel_tol` is not finite or not more than 0, a term or the sum is not finite, or the stop rule does not hold within `max_terms`. On failure `out_sum` and `out_terms` stay as they were.

**Method:** Aitken delta-squared on the partial sums; it stops when two successive estimates agree to `rel_tol`.

**Example:** the terms `0.5**k` (call `term` as `geometric`), `max_terms` 500 and `rel_tol` 1e-12 for ST, and `max_terms` 100 for Aitken.

```text
series_sum_aitken status=0 sum= 2.000000000000000E+00 terms=4
```

## Tests

The folder `fortran/test` holds the test programs; `check_series` runs the two series functions against the closed forms of `tests/convergence.rs` and checks bad input. One calls each function through the module and compares the result with the result of the C library for the same input. The other checks that a bad input gives a status and does not stop the program. Run them with `fpm test` and the same `--link-flag` as above.

Source: https://github.com/ricemath/ricemath-plates-shells/tree/main/fortran

## Release notes

- 0.1.1: the first Fortran module. It has every plate and shell function of the C library, in double and single precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
