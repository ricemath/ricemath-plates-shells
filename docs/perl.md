# Math::RiceMath::PlatesShells, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

## Words to know

- **Plate:** a thin flat slab. Its thickness is small when you compare it with its width.
- **Shell:** a thin curved skin, such as a dome, a cone, a pipe or a tank.
- **Load:** a force that pushes on the part. A pressure is a load that spreads over an area. A point force pushes on one spot.
- **Pressure:** force on each unit of area, for example newtons on each square metre.
- **Deflection:** how far a point of the plate moves out of its flat plane.
- **Slope:** how steeply the plate surface tilts at a point.
- **Bending moment:** the turning effort inside a plate, for each unit of length. It makes the plate curve.
- **Shear force:** the effort inside a plate that tries to cut it across, for each unit of length.
- **Membrane force:** a pull or push that acts along the skin of a thin shell. In this theory the shell does not bend.
- **Meridian force:** the membrane force along a line from the top of a shell to its base.
- **Hoop force:** the membrane force around the shell, like the pull in a barrel hoop.
- **Young's modulus:** a number for the stiffness of a material. A high number means a stiff material.
- **Poisson's ratio:** a number for how much a material gets thinner when you stretch it.
- **Flexural rigidity:** a number for how much a plate resists bending. Thicker and stiffer plates have a higher number.
- **Simply supported edge:** an edge that rests on a support. It cannot move down, but it can turn.
- **Clamped edge:** an edge that is held fixed. It can neither move nor turn.
- **Series:** a long sum of simple terms. More terms give a more exact answer. The library lets you choose how many terms.
- **Radian:** a unit for angles. A half turn is about 3.14159 radians. To change degrees to radians, multiply by 3.14159 and divide by 180.

Use double precision when you can. Use one system of units for all inputs, for example newtons and metres. The results are then in the same system.


## Install

This module is in this repository, not on CPAN. Use Perl 5.20 or later.
FFI::Platypus 2.00 or later is its only runtime dependency.
Install it with `cpanm FFI::Platypus`. Tests also need Test2::V0.
The default loader supports Linux (`.so`) and macOS (`.dylib`).

Install FFI::Platypus and, to run the tests, Test2::V0. Build the C library and run
the example from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-plates-shells-capi
perl -I perl/lib perl/examples/example.pl
```

The loader defaults to `target/release/libricemath_plates_shells_capi.so` under
the repository root, or the `.dylib` name on macOS. Set
`RICEMATH_PLATES_SHELLS_LIB` to the full path of the shared library to select a
different file. For a local Perl installation, keep that override set: the
repository-relative default is intended for use from this checkout. Loading the
public module is lazy; the library is loaded when a numeric function is called.
A missing library raises `Math::RiceMath::PlatesShells::Error::LibraryNotFound`.

To build a local Perl installation, run `perl Makefile.PL` and `make` in `perl/`,
then use the usual local installation prefix with MakeMaker. Building the Perl
distribution does not build or bundle the C library.



Import with `use Math::RiceMath::PlatesShells qw(circular_uniform);`.
Nothing is exported by default. Use the full module name if you do not import a function.

## Quick start

This program gets plate and shell results and catches an input error.

```perl
#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;

use Carp                         qw(croak);
use English                      qw(-no_match_vars);
use Math::RiceMath::PlatesShells qw(
    circular_uniform navier_uniform spherical_dome_weight sphere_pressure_f32
);

my $plate  = { e => 2.0e11, h => 0.02, nu => 0.3 };
my $circle = circular_uniform( $plate, 0, 1, 1000, 0 );
printf "circular: w=%.15g mr=%.15g\n", $circle->{w}, $circle->{mr};
my $rectangle = navier_uniform( $plate, [ 2, 3 ], 1000, [ 1, 1.5 ], 25 );
printf "navier: w=%.15g mx=%.15g\n", $rectangle->{w}, $rectangle->{mx};
my $dome = spherical_dome_weight( 1000, 10, 0.5 );
printf "dome: meridian=%.15g hoop=%.15g\n", $dome->{n_meridian}, $dome->{n_hoop};
my $sphere = sphere_pressure_f32( 1.0e5, 2 );
printf "sphere_f32: meridian=%.6g hoop=%.6g\n", $sphere->{n_meridian}, $sphere->{n_hoop};

my $success = eval { sphere_pressure_f32( 1.0e5, 0 ); 1 };
my $error   = $EVAL_ERROR;
croak 'Expected an invalid radius error'
    if $success || !ref $error || !$error->isa('Math::RiceMath::PlatesShells::Error::InvalidInput');
printf "error: code=%d kind=%d name=%s position=%d field=%s reason=%s\n", $error->status,
    $error->kind, $error->kind_name, $error->position, $error->field, $error->reason;
```

<!-- expected output of perl/examples/example.pl -->

```text
circular: w=0.000434765625 mr=206.25
navier: w=0.000843463518302884 mx=324.664939017533
dome: meridian=-5325.99748366425 hoop=-3449.82813523948
sphere_f32: meridian=100000 hoop=100000
error: code=513 kind=1 name=invalid_input position=1 field=radius reason=must be finite and greater than 0
```

This smaller complete program catches an invalid radius.

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::PlatesShells ();

my $success = eval { Math::RiceMath::PlatesShells::sphere_pressure(100000, 0); 1 };
my $error = $@;
if (!$success) {
    die $error unless ref($error) && $error->isa('Math::RiceMath::PlatesShells::Error::InvalidInput');
    printf "%s: %s\n", $error->field, $error->reason;
}
```

```text
radius: must be finite and greater than 0
```

## Functions

Use one consistent unit system. The tables use newtons (N), metres (m), and pascals (Pa).
Here `π` is pi, the angle of a half turn in radians.
Every numeric input must be finite. NaN and infinity are not valid inputs.
The unit `1` means no unit. A positive deflection follows a positive load.
A positive membrane force is a pull. A negative membrane force is a push.
Series return the requested partial sum. Check convergence by increasing `terms`.
Navier moments near a point load can need many terms.

Not in this language: `Plate::new`

There is no plate constructor. Each plate call takes a hash with `e`, `h` and `nu`.
The core checks these fields and computes the rigidity.
For these fields use finite `e > 0`, `h > 0`, and `-1 < nu ≤ 0.5`.
The computed rigidity must be finite and positive.

| Function | Use |
|---|---|
| [`circular_uniform`](#circular_uniform) and [`circular_uniform_f32`](#circular_uniform) | Tells you how a solid round plate bends when the same pressure pushes on all of it. |
| [`circular_point`](#circular_point) and [`circular_point_f32`](#circular_point) | Tells you how a solid round plate bends when one force pushes on its centre. |
| [`circular_patch`](#circular_patch) and [`circular_patch_f32`](#circular_patch) | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. |
| [`annular_uniform`](#annular_uniform) and [`annular_uniform_f32`](#annular_uniform) | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`annular_inner_load`](#annular_inner_load) and [`annular_inner_load_f32`](#annular_inner_load) | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`navier_uniform`](#navier_uniform) and [`navier_uniform_f32`](#navier_uniform) | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`navier_patch`](#navier_patch) and [`navier_patch_f32`](#navier_patch) | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`navier_point`](#navier_point) and [`navier_point_f32`](#navier_point) | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`levy_simply_supported`](#levy_simply_supported) and [`levy_simply_supported_f32`](#levy_simply_supported) | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`levy_clamped`](#levy_clamped) and [`levy_clamped_f32`](#levy_clamped) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`sphere_pressure`](#sphere_pressure) and [`sphere_pressure_f32`](#sphere_pressure) | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`cylinder_pressure`](#cylinder_pressure) and [`cylinder_pressure_f32`](#cylinder_pressure) | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`cone_pressure`](#cone_pressure) and [`cone_pressure_f32`](#cone_pressure) | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`ellipsoid_pressure`](#ellipsoid_pressure) and [`ellipsoid_pressure_f32`](#ellipsoid_pressure) | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`torus_pressure`](#torus_pressure) and [`torus_pressure_f32`](#torus_pressure) | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`spherical_dome_weight`](#spherical_dome_weight) and [`spherical_dome_weight_f32`](#spherical_dome_weight) | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`spherical_dome_snow`](#spherical_dome_snow) and [`spherical_dome_snow_f32`](#spherical_dome_snow) | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`conical_roof_weight`](#conical_roof_weight) and [`conical_roof_weight_f32`](#conical_roof_weight) | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`cylinder_edge`](#cylinder_edge) and [`cylinder_edge_f32`](#cylinder_edge) | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |

### `circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Call:** `Math::RiceMath::PlatesShells::circular_uniform($plate, $edge, $a, $q, $r)`.

Single precision: `Math::RiceMath::PlatesShells::circular_uniform_f32($plate, $edge, $a, $q, $r)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `integer` | 1 | how the rim is held: simply supported or clamped. | 0 (simply supported) or 1 (clamped). |
| `a` | `number` | m | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | `number` | Pa = N/m² | the pressure, in force on each area. | It must be finite. A positive value pushes in the direction of positive deflection. |
| `r` | `number` | m | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `slope` | 1 | slope |
| `mr` | N | radial moment per length |
| `mt` | N | tangential moment per length |
| `shear` | N/m | radial shear force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. A result outside the number type also raises `Error::InvalidInput`. Reduce the load or use double precision. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

An edge code other than 0 or 1 also raises `Error::InvalidInput`; select one of these codes.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::circular_uniform($plate, 0, 1.5, 10000, 0);
printf "%.10g %.10g %.10g %.10g %.10g\n", $v->{w}, $v->{slope}, $v->{mr}, $v->{mt}, $v->{shear};
```

```text
0.02096191406 -0 4640.625 4640.625 -0
```

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Call:** `Math::RiceMath::PlatesShells::circular_point($plate, $edge, $a, $p, $r)`.

Single precision: `Math::RiceMath::PlatesShells::circular_point_f32($plate, $edge, $a, $p, $r)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `integer` | 1 | how the rim is held: simply supported or clamped. | 0 (simply supported) or 1 (clamped). |
| `a` | `number` | m | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `p` | `number` | N | the total force at the centre, in a force unit. | It must be finite. |
| `r` | `number` | m | the distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `slope` | 1 | slope |
| `mr` | N | radial moment per length |
| `mt` | N | tangential moment per length |
| `shear` | N/m | radial shear force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

An edge code other than 0 or 1 also raises `Error::InvalidInput`; select one of these codes.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::circular_point($plate, 0, 1.5, 1000, 0.5);
printf "%.10g %.10g %.10g %.10g %.10g\n", $v->{w}, $v->{slope}, $v->{mr}, $v->{mt}, $v->{shear};
```

```text
0.0005854814999 -0.0004830742403 113.6522246 169.3564547 -318.3098862
```

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Call:** `Math::RiceMath::PlatesShells::circular_patch($plate, $edge, $a, $q, $c, $r)`.

Single precision: `Math::RiceMath::PlatesShells::circular_patch_f32($plate, $edge, $a, $q, $c, $r)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `integer` | 1 | how the rim is held: simply supported or clamped. | 0 (simply supported) or 1 (clamped). |
| `a` | `number` | m | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | `number` | Pa = N/m² | the pressure on the disk, in force on each area. | It must be finite. |
| `c` | `number` | m | the radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
| `r` | `number` | m | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `slope` | 1 | slope |
| `mr` | N | radial moment per length |
| `mt` | N | tangential moment per length |
| `shear` | N/m | radial shear force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

An edge code other than 0 or 1 also raises `Error::InvalidInput`; select one of these codes.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::circular_patch($plate, 0, 1.5, 10000, 0.5, 0.25);
printf "%.10g %.10g %.10g %.10g %.10g\n", $v->{w}, $v->{slope}, $v->{mr}, $v->{mt}, $v->{shear};
```

```text
0.00490483218 -0.001818360571 1376.563457 1431.250957 -1250
```

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Call:** `Math::RiceMath::PlatesShells::annular_uniform($plate, $edge, $a, $b, $q, $r)`.

Single precision: `Math::RiceMath::PlatesShells::annular_uniform_f32($plate, $edge, $a, $b, $q, $r)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `integer` | 1 | how the outer rim is held: simply supported or clamped. | 0 (simply supported) or 1 (clamped). |
| `a` | `number` | m | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | `number` | m | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `q` | `number` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `r` | `number` | m | the distance from the centre where you want the result. | It must be from `b` to `a`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `slope` | 1 | slope |
| `mr` | N | radial moment per length |
| `mt` | N | tangential moment per length |
| `shear` | N/m | radial shear force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

An edge code other than 0 or 1 also raises `Error::InvalidInput`; select one of these codes.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::annular_uniform($plate, 0, 1.5, 0.3, 10000, 0.8);
printf "%.10g %.10g %.10g %.10g %.10g\n", $v->{w}, $v->{slope}, $v->{mr}, $v->{mt}, $v->{shear};
```

```text
0.01560129236 -0.01984659615 2719.138123 4288.895762 -3437.5
```

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Call:** `Math::RiceMath::PlatesShells::annular_inner_load($plate, $edge, $a, $b, $p, $r)`.

Single precision: `Math::RiceMath::PlatesShells::annular_inner_load_f32($plate, $edge, $a, $b, $p, $r)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `integer` | 1 | how the outer rim is held: simply supported or clamped. | 0 (simply supported) or 1 (clamped). |
| `a` | `number` | m | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | `number` | m | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `p` | `number` | N | the total force on the whole inner edge, in a force unit. | It must be finite. Do not give a force for each length. |
| `r` | `number` | m | the distance from the centre where you want the result. | It must be from `b` to `a`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `slope` | 1 | slope |
| `mr` | N | radial moment per length |
| `mt` | N | tangential moment per length |
| `shear` | N/m | radial shear force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

An edge code other than 0 or 1 also raises `Error::InvalidInput`; select one of these codes.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::annular_inner_load($plate, 0, 1.5, 0.3, 1000, 0.8);
printf "%.10g %.10g %.10g %.10g %.10g\n", $v->{w}, $v->{slope}, $v->{mr}, $v->{mt}, $v->{shear};
```

```text
0.0005434806873 -0.0007873570502 47.57812767 152.0609221 -198.9436789
```

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Call:** `Math::RiceMath::PlatesShells::navier_uniform($plate, $size, $q, $at, $terms)`.

Single precision: `Math::RiceMath::PlatesShells::navier_uniform_f32($plate, $size, $q, $at, $terms)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `array reference (2)` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `q` | `number` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `at` | `array reference (2)` | m | the point `[x, y]` where you want the result. The origin is at one corner. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `terms` | `unsigned 32-bit integer` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `mx` | N | x moment per length |
| `my` | N | y moment per length |
| `mxy` | N | twisting moment per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::navier_uniform($plate, [2, 3], 1000, [1, 1.5], 25);
printf "%.10g %.10g %.10g %.10g\n", $v->{w}, $v->{mx}, $v->{my}, $v->{mxy};
```

```text
0.0008032985889 324.664939 199.4080644 -8.248835494e-31
```

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Call:** `Math::RiceMath::PlatesShells::navier_patch($plate, $size, $q, $patch, $at, $terms)`.

Single precision: `Math::RiceMath::PlatesShells::navier_patch_f32($plate, $size, $q, $patch, $at, $terms)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `array reference (2)` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `q` | `number` | Pa = N/m² | the pressure on the patch, in force on each area. | It must be finite. |
| `patch` | `array reference (4)` | m | four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. | The sides must be more than 0. The whole patch must be inside the plate. |
| `at` | `array reference (2)` | m | the point `[x, y]` where you want the result. The origin is at one corner. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `terms` | `unsigned 32-bit integer` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `mx` | N | x moment per length |
| `my` | N | y moment per length |
| `mxy` | N | twisting moment per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::navier_patch($plate, [2, 3], 1000, [1, 1.5, 0.5, 0.5], [1, 1.5], 25);
printf "%.10g %.10g %.10g %.10g\n", $v->{w}, $v->{mx}, $v->{my}, $v->{mxy};
```

```text
9.24296988e-05 55.24704403 46.04323734 -2.767323654e-31
```

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Call:** `Math::RiceMath::PlatesShells::navier_point($plate, $size, $p, $load, $at, $terms)`.

Single precision: `Math::RiceMath::PlatesShells::navier_point_f32($plate, $size, $p, $load, $at, $terms)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `array reference (2)` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `p` | `number` | N | the force, in a force unit. | It must be finite. It is a force and not a pressure. |
| `load` | `array reference (2)` | m | the point `[x, y]` where the force acts. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `at` | `array reference (2)` | m | the point `[x, y]` where you want the result. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `terms` | `unsigned 32-bit integer` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `mx` | N | x moment per length |
| `my` | N | y moment per length |
| `mxy` | N | twisting moment per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::navier_point($plate, [2, 3], 1000, [0.5, 1], [1, 1.5], 25);
printf "%.10g %.10g %.10g %.10g\n", $v->{w}, $v->{mx}, $v->{my}, $v->{mxy};
```

```text
0.0002015882381 71.98034708 44.53757426 -17.32167972
```

**Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Call:** `Math::RiceMath::PlatesShells::levy_simply_supported($plate, $size, $q, $at, $terms)`.

Single precision: `Math::RiceMath::PlatesShells::levy_simply_supported_f32($plate, $size, $q, $at, $terms)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `array reference (2)` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `q` | `number` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `at` | `array reference (2)` | m | the point `[x, y]` where you want the result. | The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. |
| `terms` | `unsigned 32-bit integer` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `mx` | N | x moment per length |
| `my` | N | y moment per length |
| `mxy` | N | twisting moment per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::levy_simply_supported($plate, [2, 3], 1000, [1, 0], 25);
printf "%.10g %.10g %.10g %.10g\n", $v->{w}, $v->{mx}, $v->{my}, $v->{mxy};
```

```text
0.0008032983048 324.6549226 199.3751956 0
```

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Call:** `Math::RiceMath::PlatesShells::levy_clamped($plate, $size, $q, $at, $terms)`.

Single precision: `Math::RiceMath::PlatesShells::levy_clamped_f32($plate, $size, $q, $at, $terms)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `array reference (2)` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. |
| `q` | `number` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `at` | `array reference (2)` | m | the point `[x, y]` where you want the result. | The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. |
| `terms` | `unsigned 32-bit integer` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `mx` | N | x moment per length |
| `my` | N | y moment per length |
| `mxy` | N | twisting moment per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::levy_clamped($plate, [2, 3], 1000, [1, 0], 25);
printf "%.10g %.10g %.10g %.10g\n", $v->{w}, $v->{mx}, $v->{my}, $v->{mxy};
```

```text
0.0005539506394 233.9359709 183.7819685 0
```

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Call:** `Math::RiceMath::PlatesShells::sphere_pressure($p, $radius)`.

Single precision: `Math::RiceMath::PlatesShells::sphere_pressure_f32($p, $radius)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `radius` | `number` | m | the radius of the ball, in a length unit. | It must be finite and more than 0. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::sphere_pressure(100000.0, 2.0);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
100000 100000
```

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Call:** `Math::RiceMath::PlatesShells::cylinder_pressure($p, $radius)`.

Single precision: `Math::RiceMath::PlatesShells::cylinder_pressure_f32($p, $radius)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `radius` | `number` | m | the radius of the cylinder, in a length unit. | It must be finite and more than 0. Do not give the diameter. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | axial force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::cylinder_pressure(100000.0, 2.0);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
100000 200000
```

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Call:** `Math::RiceMath::PlatesShells::cone_pressure($p, $alpha, $r0)`.

Single precision: `Math::RiceMath::PlatesShells::cone_pressure_f32($p, $alpha, $r0)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `alpha` | `number` | rad | the half angle at the tip of the cone, in radians. | It must be in `0 ≤ alpha < π/2`. |
| `r0` | `number` | m | the radius of the ring where you want the result, in a length unit. | It must be finite and more than 0. Do not give the slant length. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::cone_pressure(100000.0, 0.5, 2.0);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
113949.3927 227898.7855
```

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Call:** `Math::RiceMath::PlatesShells::ellipsoid_pressure($p, $a, $b, $phi)`.

Single precision: `Math::RiceMath::PlatesShells::ellipsoid_pressure_f32($p, $a, $b, $phi)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `a` | `number` | m | the radius at the equator, in a length unit. | It must be finite and more than 0. |
| `b` | `number` | m | the half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
| `phi` | `number` | rad | the angle between the wall normal and the axis, in radians. | It must be in `0 ≤ phi ≤ π`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::ellipsoid_pressure(100000.0, 2.0, 3.0, 0.5);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
71379.62504 80494.36089
```

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Call:** `Math::RiceMath::PlatesShells::torus_pressure($p, $a, $r0, $phi)`.

Single precision: `Math::RiceMath::PlatesShells::torus_pressure_f32($p, $a, $r0, $phi)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `a` | `number` | m | the radius of the tube, in a length unit. | It must be finite and more than 0. |
| `r0` | `number` | m | the distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
| `phi` | `number` | rad | the angle round the tube, in radians. | It must be finite. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::torus_pressure(100000.0, 1.0, 3.0, 0.5);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
93110.56476 50000
```

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Call:** `Math::RiceMath::PlatesShells::spherical_dome_weight($g, $radius, $phi)`.

Single precision: `Math::RiceMath::PlatesShells::spherical_dome_weight_f32($g, $radius, $phi)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `number` | Pa = N/m² | the weight of the dome skin on each area, in a force unit on each area. | It must be finite. A weight that pulls down is positive. |
| `radius` | `number` | m | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | `number` | rad | the angle from the top of the dome, in radians. | It must be in `0 ≤ phi < π`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::spherical_dome_weight(1000.0, 10.0, 0.5);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
-5325.997484 -3449.828135
```

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Call:** `Math::RiceMath::PlatesShells::spherical_dome_snow($s, $radius, $phi)`.

Single precision: `Math::RiceMath::PlatesShells::spherical_dome_snow_f32($s, $radius, $phi)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | Pa = N/m² | the load on each area of the ground, in a force unit on each area. | It must be finite. |
| `radius` | `number` | m | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | `number` | rad | the angle from the top of the dome, in radians. | It must be in `0 ≤ phi ≤ π/2`. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::spherical_dome_snow(1000.0, 10.0, 0.5);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
-5000 -2701.511529
```

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Call:** `Math::RiceMath::PlatesShells::conical_roof_weight($g, $alpha, $s)`.

Single precision: `Math::RiceMath::PlatesShells::conical_roof_weight_f32($g, $alpha, $s)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `number` | Pa = N/m² | the weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
| `alpha` | `number` | rad | the half angle at the tip of the cone, in radians. | It must be in `0 ≤ alpha < π/2`. It is not the angle to the ground. |
| `s` | `number` | m | the distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `n_meridian` | N/m | meridian force per length |
| `n_hoop` | N/m | hoop force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Correct the input named by `field` to the limits above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $v = Math::RiceMath::PlatesShells::conical_roof_weight(1000.0, 0.5, 3.0);
printf "%.10g %.10g\n", $v->{n_meridian}, $v->{n_hoop};
```

```text
-1709.240891 -785.7340963
```

**Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Call:** `Math::RiceMath::PlatesShells::cylinder_edge($plate, $radius, $loads, $x)`.

Single precision: `Math::RiceMath::PlatesShells::cylinder_edge_f32($plate, $radius, $loads, $x)`. It has the same inputs and result fields.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `hash reference` | E: Pa; h: m; nu: 1 | Material: `{ e => E, h => h, nu => nu }`. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `radius` | `number` | m | the radius of the pipe, in a length unit. | It must be finite and more than 0. |
| `loads` | `array reference (2)` | [N, N/m] | two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. | Both numbers finite. |
| `x` | `number` | m | the distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

**Result:** A new hash reference. Each field is a numeric scalar. Hash order is not specified.

| Field | Unit | Meaning |
|---|---|---|
| `w` | m | deflection |
| `slope` | 1 | slope |
| `mx` | N | axial moment per length |
| `qx` | N/m | axial shear force per length |

**Errors:** `Math::RiceMath::PlatesShells::Error::InvalidInput`. It fails when `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Correct the input named by `field` to the limits above.

The plate must also pass the material checks described above.

A missing shared library raises `Error::LibraryNotFound`; build it or set its path.
An incorrect argument count raises a Perl usage error; supply the listed arguments.
Other C failure objects are described under [Errors](#errors).

**Example:** Load with `use Math::RiceMath::PlatesShells ();` first.

```perl
my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $v = Math::RiceMath::PlatesShells::cylinder_edge($plate, 2, [100, 200], 0.5);
printf "%.10g %.10g %.10g %.10g\n", $v->{w}, $v->{slope}, $v->{mx}, $v->{qx};
```

```text
3.91060445e-07 -4.733288954e-06 -4.390020441 -3.729422501
```

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

Nonzero C statuses throw objects derived from
`Math::RiceMath::PlatesShells::Error`. The numeric failure subclasses are
`InvalidInput`, `NullPointer`, `Panic` and `UnknownError` under that namespace.
Catch a call with `eval`, save `$@` immediately, and use `->isa` to select the
subclass, as in the example. Stringification gives a short message.
A wrong argument count raises a Perl usage error once the binding is loaded.

Numeric error objects have these accessors:

| Accessors | Meaning |
|---|---|
| `status` | Full C status code |
| `kind`, `kind_name` | Low-byte kind and its textual name |
| `field`, `reason` | Invalid core field or argument and the explanation |
| `position` | C argument index starting at zero; -1 if unknown |
| `expected`, `found`, `index`, `expected_value`, `found_value` | Optional C detail values; `undef` when not set |

The wrapper copies the C detail into each error object; it keeps no shared error
state. An invalid plate field maps to the `plate` argument position; `m0` and
`q0` map to `loads`. See [C error details](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md#codes-and-error-details) for
the code encoding. `LibraryNotFound` has a loader message rather than numeric
C details.

## Number types

Unsuffixed functions use C double (64 bits). Functions with `_f32` use C float (32 bits).
Inputs are rounded to the chosen C type. Results become ordinary Perl numeric scalars.
Counts and edge codes keep their integer types. Both precisions preserve the C result bits.

## Accuracy

Tests compare every numeric function with high-precision reference values.
The reference arithmetic uses 60 decimal digits. Rectangular Navier sums also
have a separate double-precision comparison. Tests compare the same partial
sum, so these bounds measure arithmetic error, not the terms left out of a series.

Perl tests compare result bits and errors with a Rust core run through the C library.
The largest recorded core error is 80.20 times machine precision times the result scale
for double precision, and 58.97 for single precision, both for cylinder edge bending.
The scale is the sum of absolute contributions in the formula. It avoids a misleading
relative error when large terms nearly cancel. These are measured values, not a guarantee
for every possible input.

## Release notes

### 0.1.1 (2026-12-08)

The Perl module is available in this repository. Build from a checkout.
It is not on CPAN. It calls the C interface, which supplies error details.

The 0.1.0 Rust release introduced the plate, shell, dome and cylinder formulas
available through this API. It supports both number types.

See the [full release notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

## Technical notes

FFI::Platypus 2.00 or later is the only runtime dependency. It calls the C library
in [capi/](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md), which calls the Rust core. The Perl binding contains no
mechanics formulas. Both precisions preserve the C results; `perl/t/10-replay.t`
replays every fixture row and compares result bits, status codes and error details
with a Rust core run supplied by the gate.

Use consistent units and radians. The scope, input domains and sign conventions
are those of the [Rust function index](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md#function-index) and
[guides](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/index.md). Series return the requested partial sum; the caller
chooses `terms` and checks convergence.



From the repository root, run `nice -n 10 tools/gate.sh`. Its Perl steps run
`perl -c`, `podchecker` on modules, `perlcritic` at severity 3 using
`perl/.perlcriticrc`, `perltidy -st` with `perl/.perltidyrc` and no differences,
then `prove -I perl/lib -r perl/t`. The gate supplies the built C library and
Rust reference results to the tests. Optional tools or test dependencies that
are absent are reported as skipped. The final successful line is `GATE GREEN`.

A lint exception uses `## no critic (Policy::Name) -- reason` on the smallest
applicable scope. Unnamed exceptions or exceptions without a reason fail the
gate. This example and its tests need no exceptions.

`perl/t/20-docs.t` checks the example's source and output against this document
and checks complete function sections for every optional export. An output mismatch
reports the document line. `perl/t/21-dist.t` copies `perl/` to a temporary
directory, checks the manifest and runs `perl Makefile.PL`, `make distcheck`
and `make dist`. It verifies a nonempty tarball and cleans up the temporary
copy, leaving no distribution files in the checkout. If `make` is absent,
that test skips with a reason.



---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
