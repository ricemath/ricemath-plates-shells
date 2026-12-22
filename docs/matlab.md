# MATLAB and Octave: plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1675 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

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
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 44814 bytes)
