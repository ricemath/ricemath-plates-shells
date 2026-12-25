# MATLAB and Octave: plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

The package is `ricemath.platesshells`.
It uses a MEX file, a compiled function that MATLAB and Octave can load.
Use one unit system throughout a call. The examples use newtons, metres, and pascals.
A pascal (Pa) is one newton per square metre.
A bending moment is turning effort per unit length, in N m/m.
A shear force or membrane force is force per unit length, in N/m.
Deflection is movement out of the plate plane. Slope is the tilt in radians.
A meridian runs from the top of a shell to its base. A hoop runs around it.

## Install

Build from a source checkout. There is no package registry install command.
The Octave package requires Octave 8.0.0 or later.
You need Rust, a C compiler, and the development tools for your Octave installation.
The commands below use a Unix shell and a static library with a `.a` suffix.
Other platforms need the corresponding compiler and library paths.
No minimum MATLAB release or MATLAB platform matrix has been verified.
MATLAB needs its own compatible MEX compiler; an Octave MEX file is not interchangeable.

From the repository root, build the C library and the Octave gateway:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-plates-shells-capi
mkdir -p target/matlab
mkoctfile --mex -Wall -Wextra -Werror -Icapi/include -Imatlab/generated \
  -o target/matlab/ricemath_platesshells_mex \
  matlab/src/mex_core.c target/release/libricemath_plates_shells_capi.a -lm
```

In MATLAB, after you build the C library, compile a MATLAB gateway instead:

```matlab
if ~exist('target/matlab', 'dir')
    mkdir('target/matlab');
end
mex -Icapi/include -Imatlab/generated -outdir target/matlab ...
  -output ricemath_platesshells_mex matlab/src/mex_core.c ...
  target/release/libricemath_plates_shells_capi.a -lm
```

Add the package and gateway folders to the search path. No import statement is needed:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

You can also install the Octave package from a local archive:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_platesshells_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-platesshells-0.1.2.tar.gz
pkg load ricemath-platesshells
```

Run these commands from the repository root. Use a writable folder for the archive.
The archive builder writes outside the source tree.

## Quick start

This steel cover has a radius of 0.5 m and a thickness of 0.01 m.
The fixed rim holds both movement and tilt at zero.
The pressure is 1000 Pa. This program prints the movement at the centre.
Run it from the repository root after installation.

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.circular_uniform(plate, 1, 0.5, 1000, 0);
fprintf('Centre movement = %.9g m\n', r.w);
```

```text
Centre movement = 5.33203125e-05 m
```

Catch an input error with `try` and `catch`. Correct the radius before you try again.

```matlab
try
    r = ricemath.platesshells.sphere_pressure(100000, -2);
catch caught
    fprintf('%s\n', caught.identifier);
end
```

```text
ricemath:platesshells:invalid_input
```

## Functions

All numeric arguments must be full, real `double` or `single` arrays.
The `series_sum_*` helpers also take a function handle and require scalar controls.
In the tables, **numeric** means either class. Integer and logical classes are not accepted.
The unit `1` means no unit.
An **S** input can be a scalar or an array of any shape.
A scalar expands to the shape of the other S inputs.
All non-scalar S inputs must have the same shape; there is no row-column expansion.
Each output field has that shape. An empty S input gives empty output fields.
Fixed vectors, `edge`, and `terms` do not expand.
Use row vectors for the fixed vectors shown below.
The gateway also accepts another shape with the same number of elements.

`plate = [E h nu]` describes the material and thickness. There is no plate constructor call.
`E` is Young's modulus in Pa; it measures material stiffness.
`h` is thickness in m. Both must be finite and positive.
`nu` is Poisson's ratio, which describes sideways strain. It must be finite and in `(-1, 0.5]`.
The computed bending stiffness must be finite and positive in the selected number type.
`edge = 0` means simply supported: the rim can turn but cannot move.
`edge = 1` means clamped: the rim cannot move or turn.

| Function | Use |
|---|---|
| [`circular_uniform`](#circular_uniform) | Tells you how a solid round plate bends when the same pressure pushes on all of it. |
| [`circular_point`](#circular_point) | Tells you how a solid round plate bends when one force pushes on its centre. |
| [`circular_patch`](#circular_patch) | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. |
| [`annular_uniform`](#annular_uniform) | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`annular_inner_load`](#annular_inner_load) | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`navier_uniform`](#navier_uniform) | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`navier_patch`](#navier_patch) | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`navier_point`](#navier_point) | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`levy_simply_supported`](#levy_simply_supported) | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`levy_clamped`](#levy_clamped) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`sphere_pressure`](#sphere_pressure) | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`cylinder_pressure`](#cylinder_pressure) | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`cone_pressure`](#cone_pressure) | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`ellipsoid_pressure`](#ellipsoid_pressure) | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`torus_pressure`](#torus_pressure) | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`spherical_dome_weight`](#spherical_dome_weight) | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`spherical_dome_snow`](#spherical_dome_snow) | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`conical_roof_weight`](#conical_roof_weight) | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`cylinder_edge`](#cylinder_edge) | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |
| [`series_sum_st`](#series_sum_st) | Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges. |
| [`series_sum_aitken`](#series_sum_aitken) | Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio. |
| [`version`](#version) | Read the library version. |
| [`ricemath_platesshells_call`](#ricemath_platesshells_call) | Call by name and obtain error details. |

| [`annular_uniform_edges`](#annular_uniform_edges) | Expanded plate load with independent edges. |
| [`annular_ring`](#annular_ring) | Expanded plate load with independent edges. |
| [`levy_edges_uniform`](#levy_edges_uniform) | Expanded plate load with independent edges. |
| [`levy_edges_hydrostatic`](#levy_edges_hydrostatic) | Expanded plate load with independent edges. |
| [`levy_edges_point`](#levy_edges_point) | Expanded plate load with independent edges. |
| [`circular_offcentre`](#circular_offcentre) | Round plate under one force away from the centre. |

### `circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Call:** `result = ricemath.platesshells.circular_uniform(plate, edge, a, q, r)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `edge` | numeric scalar | 1 | Rim support code | Integer 0 or 1 |
| `a` | numeric S | m | Plate radius | Finite; > 0 |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `r` | numeric S | m | Distance from the centre | Finite; 0 ≤ r ≤ a |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `slope` (rad),
`mr` (radial moment, N m/m), `mt` (tangential moment, N m/m),
and `shear` (radial shear force, N/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.circular_uniform(plate, 1, 0.5, 1000, 0.25);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 2.99926758e-05 m
```

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Call:** `result = ricemath.platesshells.circular_point(plate, edge, a, p, r)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `edge` | numeric scalar | 1 | Rim support code | Integer 0 or 1 |
| `a` | numeric S | m | Plate radius | Finite; > 0 |
| `p` | numeric S | N | Total applied force | Finite |
| `r` | numeric S | m | Distance from the centre | Finite; 0 < r ≤ a |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `slope` (rad),
`mr` (radial moment, N m/m), `mt` (tangential moment, N m/m),
and `shear` (radial shear force, N/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.circular_point(plate, 1, 0.5, 500, 0.25);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 5.4776859e-05 m
```

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Call:** `result = ricemath.platesshells.circular_patch(plate, edge, a, q, c, r)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `edge` | numeric scalar | 1 | Rim support code | Integer 0 or 1 |
| `a` | numeric S | m | Plate radius | Finite; > 0 |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `c` | numeric S | m | Loaded disk radius | Finite; 0 < c ≤ a |
| `r` | numeric S | m | Distance from the centre | Finite; 0 ≤ r ≤ a |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `slope` (rad),
`mr` (radial moment, N m/m), `mt` (tangential moment, N m/m),
and `shear` (radial shear force, N/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.circular_patch(plate, 1, 0.5, 1000, 0.2, 0.25);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 1.20298426e-05 m
```

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Call:** `result = ricemath.platesshells.annular_uniform(plate, edge, a, b, q, r)`.

The inner edge is free. `edge` controls the outer rim.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `edge` | numeric scalar | 1 | Rim support code | Integer 0 or 1 |
| `a` | numeric S | m | Outer plate radius | Finite; > 0 |
| `b` | numeric S | m | Inner radius | Finite; 0 < b < a |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `r` | numeric S | m | Distance from the centre | Finite; b ≤ r ≤ a |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `slope` (rad),
`mr` (radial moment, N m/m), `mt` (tangential moment, N m/m),
and `shear` (radial shear force, N/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.annular_uniform(plate, 1, 0.5, 0.1, 1000, 0.25);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 3.01358336e-05 m
```

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Call:** `result = ricemath.platesshells.annular_inner_load(plate, edge, a, b, p, r)`.

Give the total force on the inner edge, not force per length.
The inner edge is free. `edge` controls the outer rim.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `edge` | numeric scalar | 1 | Rim support code | Integer 0 or 1 |
| `a` | numeric S | m | Outer plate radius | Finite; > 0 |
| `b` | numeric S | m | Inner radius | Finite; 0 < b < a |
| `p` | numeric S | N | Total applied force | Finite |
| `r` | numeric S | m | Distance from the centre | Finite; b ≤ r ≤ a |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `slope` (rad),
`mr` (radial moment, N m/m), `mt` (tangential moment, N m/m),
and `shear` (radial shear force, N/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.annular_inner_load(plate, 1, 0.5, 0.1, 500, 0.25);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 6.48159119e-05 m
```

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Call:** `result = ricemath.platesshells.navier_uniform(plate, size, q, at, terms)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `size` | numeric 1×2 | m | Side lengths `[a b]` | Finite; each > 0 |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `at` | numeric 1×2 | m | Result point `[x y]` | Finite; 0 ≤ x ≤ a; 0 ≤ y ≤ b |
| `terms` | numeric scalar | 1 | Number of odd terms per series direction | Integer; 1 to 4294967295 |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `mx` and `my`
(bending moments in x and y, N m/m), and `mxy` (twisting moment, N m/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.navier_uniform(plate, [1 0.8], 1000, [0.4 0.3], 10);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 0.000119664433 m
```

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Call:** `result = ricemath.platesshells.navier_patch(plate, size, q, patch, at, terms)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `size` | numeric 1×2 | m | Side lengths `[a b]` | Finite; each > 0 |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `patch` | numeric 1×4 | m | Centre and full sides `[x y u v]` | Finite; u, v > 0; whole patch inside plate |
| `at` | numeric 1×2 | m | Result point `[x y]` | Finite; 0 ≤ x ≤ a; 0 ≤ y ≤ b |
| `terms` | numeric scalar | 1 | Number of odd terms per series direction | Integer; 1 to 4294967295 |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `mx` and `my`
(bending moments in x and y, N m/m), and `mxy` (twisting moment, N m/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.navier_patch(plate, [1 0.8], 1000, [0.5 0.4 0.2 0.2], [0.4 0.3], 10);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 1.49762148e-05 m
```

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Call:** `result = ricemath.platesshells.navier_point(plate, size, p, load, at, terms)`.

The point-load bending moment is singular at the force position.
A finite partial sum there is not a converged moment.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `size` | numeric 1×2 | m | Side lengths `[a b]` | Finite; each > 0 |
| `p` | numeric S | N | Total applied force | Finite |
| `load` | numeric 1×2 | m | Force position `[x y]` | Finite; 0 ≤ x ≤ a; 0 ≤ y ≤ b |
| `at` | numeric 1×2 | m | Result point `[x y]` | Finite; 0 ≤ x ≤ a; 0 ≤ y ≤ b |
| `terms` | numeric scalar | 1 | Number of odd terms per series direction | Integer; 1 to 4294967295 |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `mx` and `my`
(bending moments in x and y, N m/m), and `mxy` (twisting moment, N m/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.navier_point(plate, [1 0.8], 500, [0.5 0.4], [0.4 0.3], 10);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 0.000195905761 m
```

**Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Call:** `result = ricemath.platesshells.levy_simply_supported(plate, size, q, at, terms)`.

The x edges rest on supports. The y origin is at the middle of the plate.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `size` | numeric 1×2 | m | Side lengths `[a b]` | Finite; each > 0 |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `at` | numeric 1×2 | m | Result point `[x y]` | Finite; 0 ≤ x ≤ a; -b/2 ≤ y ≤ b/2 |
| `terms` | numeric scalar | 1 | Number of odd terms per series direction | Integer; 1 to 4294967295 |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `mx` and `my`
(bending moments in x and y, N m/m), and `mxy` (twisting moment, N m/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.levy_simply_supported(plate, [1 0.8], 1000, [0.4 0.1], 10);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 0.000119665192 m
```

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Call:** `result = ricemath.platesshells.levy_clamped(plate, size, q, at, terms)`.

The x edges rest on supports. The y origin is at the middle of the plate.
The edges at `y = -b/2` and `y = b/2` are fixed.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `size` | numeric 1×2 | m | Side lengths `[a b]` | Finite; each > 0 |
| `q` | numeric S | Pa | Applied pressure | Finite |
| `at` | numeric 1×2 | m | Result point `[x y]` | Finite; 0 ≤ x ≤ a; -b/2 ≤ y ≤ b/2 |
| `terms` | numeric scalar | 1 | Number of odd terms per series direction | Integer; 1 to 4294967295 |

**Result:** A scalar struct. Its fields are `w` (deflection, m), `mx` and `my`
(bending moments in x and y, N m/m), and `mxy` (twisting moment, N m/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.levy_clamped(plate, [1 0.8], 1000, [0.4 0.1], 10);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 4.34587147e-05 m
```

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Call:** `result = ricemath.platesshells.sphere_pressure(p, radius)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric S | Pa | Internal pressure | Finite |
| `radius` | numeric S | m | Shell radius | Finite; > 0 |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `p` is not finite. It also fails when `radius` is not finite or not more than 0.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.sphere_pressure(100000, 2);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = 100000 N/m
```

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Call:** `result = ricemath.platesshells.cylinder_pressure(p, radius)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric S | Pa | Internal pressure | Finite |
| `radius` | numeric S | m | Shell radius | Finite; > 0 |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression. The meridian direction is along the cylinder.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `p` is not finite. It also fails when `radius` is not finite or not more than 0.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.cylinder_pressure(100000, 2);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = 100000 N/m
```

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Call:** `result = ricemath.platesshells.cone_pressure(p, alpha, r0)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric S | Pa | Internal pressure | Finite |
| `alpha` | numeric S | rad | Cone half angle to its axis | Finite; 0 ≤ alpha < pi/2 |
| `r0` | numeric S | m | Ring radius at the result point | Finite; > 0 |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.cone_pressure(100000, pi/6, 2);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = 115470.054 N/m
```

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Call:** `result = ricemath.platesshells.ellipsoid_pressure(p, a, b, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric S | Pa | Internal pressure | Finite |
| `a` | numeric S | m | Radius at the equator | Finite; > 0 |
| `b` | numeric S | m | Half height from equator to pole | Finite; > 0 |
| `phi` | numeric S | rad | Angle from the shell axis to its normal | Finite; 0 ≤ phi ≤ pi |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.ellipsoid_pressure(100000, 2, 1.5, pi/3);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = 105962.589 N/m
```

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Call:** `result = ricemath.platesshells.torus_pressure(p, a, r0, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | numeric S | Pa | Internal pressure | Finite |
| `a` | numeric S | m | Tube radius | Finite; > 0 |
| `r0` | numeric S | m | Distance from ring axis to tube centre | Finite; r0 > a |
| `phi` | numeric S | rad | Angle around the tube | Finite |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.torus_pressure(100000, 0.2, 1, pi/3);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = 18523.659 N/m
```

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Call:** `result = ricemath.platesshells.spherical_dome_weight(g, radius, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | numeric S | Pa | Weight per shell surface area; downward positive | Finite |
| `radius` | numeric S | m | Shell radius | Finite; > 0 |
| `phi` | numeric S | rad | Angle from the top of the dome | Finite; 0 ≤ phi < pi |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.spherical_dome_weight(500, 4, pi/3);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = -1333.33333 N/m
```

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Call:** `result = ricemath.platesshells.spherical_dome_snow(s, radius, phi)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | numeric S | Pa | Load per horizontal area | Finite |
| `radius` | numeric S | m | Shell radius | Finite; > 0 |
| `phi` | numeric S | rad | Angle from the top of the dome | Finite; 0 ≤ phi ≤ pi/2 |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.spherical_dome_snow(750, 4, pi/3);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = -1500 N/m
```

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Call:** `result = ricemath.platesshells.conical_roof_weight(g, alpha, s)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | numeric S | Pa | Weight per shell surface area; downward positive | Finite |
| `alpha` | numeric S | rad | Cone half angle to its axis | Finite; 0 ≤ alpha < pi/2 |
| `s` | numeric S | m | Distance from tip along roof surface | Finite; ≥ 0 |

**Result:** A scalar struct with `n_meridian` and `n_hoop`, both in N/m.
They are forces along the shell and around it. Positive means tension.
Negative means compression.
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.
Use finite inputs within the limits in the table. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
r = ricemath.platesshells.conical_roof_weight(500, pi/6, 3);
fprintf('n_meridian = %.9g N/m\n', r.n_meridian);
```

```text
n_meridian = -866.025404 N/m
```

**Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Call:** `result = ricemath.platesshells.cylinder_edge(plate, radius, loads, x)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `radius` | numeric S | m | Shell radius | Finite; > 0 |
| `loads` | numeric 1×2 | N m/m, N/m | End moment and shear `[m0 q0]` | Both finite |
| `x` | numeric S | m | Distance along cylinder from its loaded end | Finite; ≥ 0 |

**Result:** A scalar struct. Its fields are `w` (radial deflection, m), `slope`
(rad), `mx` (axial bending moment, N m/m), and `qx` (axial shear force, N/m).
Each field uses the numeric class and shape described above.

**Errors:** `ricemath:platesshells:invalid_input`. `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.
Use finite inputs within the limits in the table. Check `E`, `h`, and `nu` and the computed stiffness. Use the stated argument count, classes, and shapes.
Reduce the load or change the geometry if a result overflows.
The identifiers `ricemath:platesshells:null_pointer`,
`ricemath:platesshells:panic`, and `ricemath:platesshells:unknown_error`
signal library failures; see [Errors](#errors). Catch these with `try`/`catch`.

**Example:**

```matlab
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.cylinder_edge(plate, 1, [100 200], 0.1);
fprintf('w = %.9g m\n', r.w);
```

```text
w = 2.897837e-06 m
```

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

### `series_sum_st`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**Call:** `result = ricemath.platesshells.series_sum_st(max_terms, rel_tol, term)`.

**Inputs:** These helpers take scalar controls and a function handle. They do not expand arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `term` | function handle | 1 | `term(k)`, with double index `k` counted from zero | Returns one full, real, finite numeric scalar |
| `max_terms` | numeric scalar | 1 | Maximum number of terms | Integer; 1 to 2^32-1 |
| `rel_tol` | numeric scalar | 1 | Relative tolerance | Finite; > 0 |

**Result:** A scalar struct with double fields `sum` (dimensionless) and `terms`
(the integer count used). Numeric single inputs and callback values are converted to double.
These helpers use the double precision C exports; there is no single precision C export.

**Errors:** `ricemath:platesshells:invalid_input` names `rel_tol` for an invalid tolerance,
`max_terms` for an invalid limit or failure to stop, `term` for an invalid handle or result,
and `sum` for a non-finite running sum.
Correct the named input or increase the limit when the series is known to converge.
A function handle exception is raised after the C call returns, with its original identifier
and message. This also applies to the two-output dispatcher form. Handles may call these
helpers again; each call keeps its own callback context.

**Example:**

```matlab
r = ricemath.platesshells.series_sum_st(100, 1e-12, @(k) 0.5 ^ k);
fprintf('sum = %.9g\n', r.sum);
```

```text
sum = 2
```

**Method:** ST adds terms in order. It stops when `abs(term(k)) <= rel_tol * abs(sum)`. A small term does not bound the tail of a slowly converging series. Check convergence separately.

### `series_sum_aitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**Call:** `result = ricemath.platesshells.series_sum_aitken(max_terms, rel_tol, term)`.

**Inputs:** These helpers take scalar controls and a function handle. They do not expand arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `term` | function handle | 1 | `term(k)`, with double index `k` counted from zero | Returns one full, real, finite numeric scalar |
| `max_terms` | numeric scalar | 1 | Maximum number of terms | Integer; 3 to 2^32-1 |
| `rel_tol` | numeric scalar | 1 | Relative tolerance | Finite; > 0 |

**Result:** A scalar struct with double fields `sum` (dimensionless) and `terms`
(the integer count used). Numeric single inputs and callback values are converted to double.
These helpers use the double precision C exports; there is no single precision C export.

**Errors:** `ricemath:platesshells:invalid_input` names `rel_tol` for an invalid tolerance,
`max_terms` for an invalid limit or failure to stop, `term` for an invalid handle or result,
and `sum` for a non-finite running sum. A non-finite estimate names `extrapolated sum`.
Correct the named input or increase the limit when the series is known to converge.
A function handle exception is raised after the C call returns, with its original identifier
and message. This also applies to the two-output dispatcher form. Handles may call these
helpers again; each call keeps its own callback context.

**Example:**

```matlab
r = ricemath.platesshells.series_sum_aitken(100, 1e-12, @(k) 0.5 ^ k);
fprintf('sum = %.9g\n', r.sum);
```

```text
sum = 2
```

**Method:** A2 uses Aitken delta-squared on the last three partial sums. It stops when two successive estimates differ by at most `rel_tol` times the newer magnitude. A zero denominator uses the partial sum. A geometric series stops after four terms.

### `version`

**In plain words:** Gives the version of the loaded library.

**Call:** `text = ricemath.platesshells.version()`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | — | — | No inputs | Call with no arguments |

**Result:** A character row vector with the version. It has no unit.

**Errors:** No input or calculation errors with this signature.
If the MEX file cannot load, check its search path and rebuild it for your application.

**Example:**

```matlab
fprintf('%s\n', ricemath.platesshells.version());
```

```text
0.1.2
```

**Method:** Reads the version string from the C library.

### `ricemath_platesshells_call`

**In plain words:** Calls a function by name and lets you inspect an error as a value.

**Call:** `[r, err] = ricemath_platesshells_call(name, args...)`.
Use one output to raise an error, or two outputs to return an error struct.
This helper is outside the `ricemath.platesshells` package.
Use `name = 'functions'` to list the numeric functions or `'version'` to read the version.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | Character row vector | — | Function or command name | A numeric function name, `version`, or `functions` |
| `args...` | Numeric arguments | As above | Inputs for the named function | Its argument count and limits apply |

**Result:** `r` is the named function's result and `err` is `[]` on success.
On a library error, `r` is `[]`. The scalar error struct has `status` (numeric code),
`kind_name` (error kind), and `message` (text).
When available, it also has `field` and `reason` (text), and `argument_index`
(a zero-based numeric position in the C argument list). These fields have no units.
The `functions` command returns a cell row vector of character vectors.

**Errors:** With one output, raises `ricemath:platesshells:invalid_input`,
`ricemath:platesshells:null_pointer`, `ricemath:platesshells:panic`, or
`ricemath:platesshells:unknown_error`. With two outputs, returns those errors in `err`.
Use a valid name and the named function's valid inputs.
Errors outside this identifier group, such as a missing MEX file, still raise an error.
See [Errors](#errors) for recovery steps.

**Example:**

```matlab
[r, err] = ricemath_platesshells_call('sphere_pressure', 100000, -2);
fprintf('status = %d, kind = %s, field = %s\n', err.status, err.kind_name, err.field);
```

```text
status = 513, kind = invalid_input, field = radius
```

**Method:** Dispatches to the MEX gateway and converts a caught library error into a struct.

## Numbers with an uncertainty

Plain calls do not change: same arguments, same result, same speed. This section is
for a reader who knows the standard deviation of an input.

For an input, give a scalar struct with the fields `value` and `std_dev` instead of a
number. A plain number in the same call counts as exact (`std_dev` 0). A plate is one
struct whose two fields hold 1x3 vectors, in the order [E, h, nu]. The edge code stays a
plain integer.

```text
% plain call
r = ricemath.platesshells.sphere_pressure(2.0, 3.0);
% uncertain call: one struct for each measured number, in the same order
m = struct('value', 2.0, 'std_dev', 0.01);
r = ricemath.platesshells.sphere_pressure(m, 3.0);
r.n_meridian.value    % 3, the same bits as the plain result
r.n_meridian.std_dev  % 0.015
r.gradient            % outputs x inputs, partial derivatives
```

The inputs count as independent. When they are not, use `gradient` with your own
correlation matrix: the variance of output i is the sum over j and k of
`g(i,j) g(i,k) u(j) u(k) r(j,k)`.

The result has one struct (`value`, `std_dev`) for each output, the matrix `gradient`
and the struct `unavailable`. An output that is unavailable has NaN in both fields, and
`unavailable` maps its name to the reason. When an input plus or minus 2 standard
deviations leaves its range, the call returns the full result and calls `warning` with
the identifier `ricemath:platesshells:near_limit`. A `std_dev` that is negative, infinite
or NaN gives an error that names `std_dev`. An array of structs is not supported and gives
an error. Functions that take arrays or a function handle have no uncertain form.

An `Uncertain` value of the RiceMath uncertain library is a handle in a plain double.
MATLAB cannot recognize it, so its correlations are lost without a message. Pass `value`
and `std_dev` instead.

## Errors

Use `try`/`catch` as in Quick start. Read `caught.identifier` to select a response.
The package functions return one result. Use `ricemath_platesshells_call` for the two-output form.

| Identifier suffix | Cause | Action |
|---|---|---|
| `invalid_input` | A limit, class, shape, name, or argument count is wrong; or a calculation overflows | Correct the input named in the message. Check the function table and use moderate finite values. |
| `null_pointer` | The C library reports a missing pointer | Rebuild matching gateway and C library versions. Report it if it persists. Numeric calls do not accept pointers. |
| `panic` | The C library catches an internal failure | Stop the calculation and report the call and version. |
| `unknown_error` | An error code has no known kind | Rebuild matching versions and report the code. |

Each suffix has the prefix `ricemath:platesshells:`.
A detailed status is `kind + 256 * (argument_index + 1)`.
Kinds are 1 for invalid input, 2 for a null pointer, 3 for panic, and 4 for an unknown error.
A gateway input error without argument detail has status 1.
MATLAB and Octave can add different prefixes to error message text.
Use the identifier and detail fields rather than matching the full message.

## Number types

The `series_sum_st` and `series_sum_aitken` helpers always use double precision.
Their scalar single inputs are converted to double.

For the plate and shell functions, use `double` for normal calculations. If any numeric input is `single`, the call
uses single precision and the result fields are `single`.
Material, geometry, and load values then use single precision.
A `single` input in a fixed vector, `edge`, or `terms` also selects this precision.
The gateway reads `edge` and `terms` as integer controls.
Use `double` for all inputs if you need double precision.
The `terms` value must also be representable as the intended integer in its input class.
Do not use complex, sparse, integer-class, or logical arrays.
MATLAB and Octave use the same package calls and output fields.

## Accuracy

The functions use linear elastic thin-plate and thin-shell theory.
The material is isotropic: it has the same properties in each direction.
Deflections must be small. The pressure functions use membrane theory, which omits bending.
The cylinder edge function includes local bending near the end of a long cylinder.
These functions do not check whether a real structure meets these assumptions.

A series call returns the partial sum for the requested `terms`.
Navier uses that many odd terms in each direction. Levy uses one series.
Repeat a call with more terms and compare the results, especially the moments.
These plate functions have no automatic convergence check. More terms cost more calculation time.
For a caller-supplied term sequence, `series_sum_st` and `series_sum_aitken` offer stop rules.
A point force has a singular local moment; do not treat a finite sum there as an exact value.
Displayed examples round their output to nine significant digits.

## Release notes

Added `series_sum_st` and `series_sum_aitken` for function handles.

Version 0.1.1 provides the numeric functions listed above, array expansion from scalars,
and single and double precision through the C library.
Build from a checkout. The owner controls package distribution.

## Help

Use `help ricemath.platesshells.circular_uniform` for the installed call description.
See the [shared function guide](pages/functions.md) for the mechanics terms,
and the [C interface](c-api.md) for the underlying library interface.
Report problems at the [project issue tracker](https://github.com/ricemath/ricemath-plates-shells/issues).
Include the library version, application version, call, input classes, and error identifier.

## Technical notes

The package wrappers call one MEX gateway. That gateway calls the C library.
The wrapper does no plate or shell arithmetic.
The numeric results use the same computation as the Rust library at the selected precision.
You can inspect the stored representation with `num2hex`.
MATLAB requires a gateway built with MATLAB; Octave requires one built with Octave.
The examples on this page are checked with Octave. MATLAB execution has not been verified.

The batch functions are in the Rust library only.

Not in this language: `spherepressurebatch`, `cylinderpressurebatch`, `batchkernel`

## Expanded plate loads

### `annular_uniform_edges`

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**Call:** `result = ricemath.platesshells.annular_uniform_edges(plate, edges, a, b, q, r)`. Single inputs select float precision; other inputs select double.

**Inputs:** Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| plate | numeric 1x3 | force/area, length, 1 | [E,h,nu] | E,h positive; -1 < nu <= .5 |
| edges | numeric 1x2 | 1 | independent edge codes | Integer codes above |
| remaining | numeric | consistent units | a, b, q, r | Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit. |

**Result:** A struct with w, slope, mr, mt, shear. Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length).

**Errors:** Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths.

**Example:**

```matlab
p = [12,1,.3];
r = ricemath.platesshells.annular_uniform_edges(p, [1,3], 1, .2, 1, .5);
fprintf('%.10f\n', r.w);
```

```text
0.0132129412
```

**Method:** The C wrapper calls the corresponding Rust expansion function.

### `annular_ring`

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Call:** `result = ricemath.platesshells.annular_ring(plate, edges, a, b, p, c, r)`. Single inputs select float precision; other inputs select double.

**Inputs:** Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| plate | numeric 1x3 | force/area, length, 1 | [E,h,nu] | E,h positive; -1 < nu <= .5 |
| edges | numeric 1x2 | 1 | independent edge codes | Integer codes above |
| remaining | numeric | consistent units | a, b, p, c, r | Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit. |

**Result:** A struct with w, slope, mr, mt, shear. Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length).

**Errors:** Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths.

**Example:**

```matlab
p = [12,1,.3];
r = ricemath.platesshells.annular_ring(p, [1,3], 1, .2, 1, .6, .5);
fprintf('%.10f\n', r.w);
```

```text
0.0037226879
```

**Method:** The C wrapper calls the corresponding Rust expansion function.

### `levy_edges_uniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**Call:** `result = ricemath.platesshells.levy_edges_uniform(plate, edges, size, q, at, terms)`. Single inputs select float precision; other inputs select double.

**Inputs:** The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| plate | numeric 1x3 | force/area, length, 1 | [E,h,nu] | E,h positive; -1 < nu <= .5 |
| edges | numeric 1x2 | 1 | independent edge codes | Integer codes above |
| remaining | numeric | consistent units | size, q, at, terms | The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit. |

**Result:** A struct with w, mx, my, mxy. Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length).

**Errors:** Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths.

**Example:**

```matlab
p = [12,1,.3];
r = ricemath.platesshells.levy_edges_uniform(p, [1,2], [2,3], 1, [1,0], 21);
fprintf('%.10f\n', r.w);
```

```text
0.1271466928
```

**Method:** The C wrapper calls the corresponding Rust expansion function.

### `levy_edges_hydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Call:** `result = ricemath.platesshells.levy_edges_hydrostatic(plate, edges, size, q, at, terms)`. Single inputs select float precision; other inputs select double.

**Inputs:** The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| plate | numeric 1x3 | force/area, length, 1 | [E,h,nu] | E,h positive; -1 < nu <= .5 |
| edges | numeric 1x2 | 1 | independent edge codes | Integer codes above |
| remaining | numeric | consistent units | size, q, at, terms | The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit. |

**Result:** A struct with w, mx, my, mxy. Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length).

**Errors:** Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths.

**Example:**

```matlab
p = [12,1,.3];
r = ricemath.platesshells.levy_edges_hydrostatic(p, [1,2], [2,3], [1,2], [1,0], 21);
fprintf('%.10f\n', r.w);
```

```text
0.2025362161
```

**Method:** The C wrapper calls the corresponding Rust expansion function.

### `levy_edges_point`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Call:** `result = ricemath.platesshells.levy_edges_point(plate, edges, size, p, load_at, at, terms)`. Single inputs select float precision; other inputs select double.

**Inputs:** The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| plate | numeric 1x3 | force/area, length, 1 | [E,h,nu] | E,h positive; -1 < nu <= .5 |
| edges | numeric 1x2 | 1 | independent edge codes | Integer codes above |
| remaining | numeric | consistent units | size, p, load_at, at, terms | The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit. |

**Result:** A struct with w, mx, my, mxy. Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length).

**Errors:** Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths.

**Example:**

```matlab
p = [12,1,.3];
r = ricemath.platesshells.levy_edges_point(p, [1,2], [2,3], 1, [1,.3], [1,0], 21);
fprintf('%.10f\n', r.w);
```

```text
0.0529118730
```

**Method:** The C wrapper calls the corresponding Rust expansion function.

### `circular_offcentre`

**In plain words:** Tells you how a round plate bends when one force pushes on it away from the centre.

**Call:** `result = ricemath.platesshells.circular_offcentre(plate, edge, a, p, c, at, terms)`. Single inputs select float precision; other inputs select double. The edge is 0 (simply supported) or 1 (clamped).

**Inputs:** Use one consistent unit system. The edge is simply supported (0) or clamped (1). `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | numeric 1×3 | Pa, m, 1 | Material and thickness `[E h nu]` | See material limits above |
| `edge` | numeric scalar | 1 | Rim support code | Integer 0 or 1 |
| `a` | numeric S | m | Plate radius | Finite; > 0 |
| `p` | numeric S | N | Concentrated force | Finite |
| `c` | numeric S | m | Load circle radius | Finite; 0 ≤ c < a |
| `at` | numeric 1×2 | m, rad | Evaluation point `[r theta]` | Finite; 0 < r ≤ a; not load point |
| `terms` | numeric scalar | 1 | Last harmonic | Integer ≥ 1 |

**Result:** A struct with `w`, `mr`, `mt`, `mrt`: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`.

**Errors:** `ricemath:platesshells:invalid_input`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite.

**Example:**

```matlab
r = ricemath.platesshells.circular_offcentre([12,1,.3], 1, 1, 1, .5, [.5,1], 60);
fprintf('%.10f\n', r.w);
```

```text
0.0050336094
```

**Method:** The C wrapper calls the Rust Fourier-series formula.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

