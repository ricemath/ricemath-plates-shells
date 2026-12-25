# Math::RiceMath::PlatesShells, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

This module is the Perl version of the library. It calls the C library of this repository. The plate and shell calculations have double precision forms and single precision forms that end with `_f32`. The series convergence helpers use double because the C library has only double callbacks and no `_f32` exports for these helpers. Use one consistent system of units, for example newtons and metres. Angles are in radians.

## Install

The module is on CPAN as `Math::RiceMath::PlatesShells`. Read the [MetaCPAN page](https://metacpan.org/pod/Math::RiceMath::PlatesShells) for the release notes.

You need the C library too. It is not inside the CPAN distribution. Download a prebuilt library from the [releases page](https://github.com/ricemath/ricemath-plates-shells/releases). Then set `RICEMATH_PLATES_SHELLS_LIB` to its full path, or install the library in a system directory:

```sh
cpanm Math::RiceMath::PlatesShells
```

You need Perl 5.20 or later on Linux or macOS and the Perl module FFI::Platypus 2.00 or later. `cpanm` installs FFI::Platypus for you.

To build from source, you need the Rust tools (`cargo`) too. To run the tests you need Test2::V0 too. Build the C library and run the example from the root of the checkout:

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
cd ricemath-plates-shells
cargo build --release -p ricemath-plates-shells-capi
perl -I perl/lib perl/examples/example.pl
```

The module looks for `target/release/libricemath_plates_shells_capi.so` in the checkout (`.dylib` on macOS). Set the variable `RICEMATH_PLATES_SHELLS_LIB` to the full path of the shared library to use another file. The library loads when you call a numeric function. If the file is missing, the call throws a `Math::RiceMath::PlatesShells::Error::LibraryNotFound` object.

Import the functions that you need. Nothing is exported by default:

```perl
use Math::RiceMath::PlatesShells qw(circular_uniform);
```

## Quick start

This program calculates a round plate and a few other parts, and it also shows an error:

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

This shorter program shows an error. The radius is negative, so the call throws an object, and `eval` catches it:

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(sphere_pressure);

my $ok = eval { sphere_pressure( 1.0e5, -2 ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::PlatesShells::Error::InvalidInput') ) {
    print 'field=', $error->field, ' reason=', $error->reason, "\n";
}
```

```text
field=radius reason=must be finite and greater than 0
```

## Functions

All arguments are positional. `plate` is a hash reference `{ e => E, h => h, nu => nu }`. The library checks the fields and computes the flexural rigidity. `edge` is 0 for a simply supported edge or 1 for a clamped edge. Fixed arrays are array references: `size = [a, b]`, `at = [x, y]`, `load = [xi, eta]`, `patch = [xi, eta, u, v]` (the centre and the side lengths), and `loads = [m0, q0]`. `terms` is a positive unsigned 32-bit integer. A Navier plate uses `y` in `[0, b]`, and a Levy plate uses `y` in `[-b/2, b/2]`. A plate series gives the sum of the first `terms` terms. You choose `terms` and check that the result has settled. Every call returns a new hash reference. A call with the wrong number of arguments gives a Perl usage error.

| Functions | Arguments | Result keys |
|---|---|---|
| [`series_sum_st`](#series_sum_st) | `max_terms, rel_tol, term` | `sum, terms` |
| [`series_sum_aitken`](#series_sum_aitken) | `max_terms, rel_tol, term` | `sum, terms` |
| [`circular_uniform`](#circular_uniform), `circular_uniform_f32` | `plate, edge, a, q, r` | `w, slope, mr, mt, shear` |
| [`annular_uniform`](#annular_uniform), `annular_uniform_f32` | `plate, edge, a, b, q, r` | `w, slope, mr, mt, shear` |
| [`annular_inner_load`](#annular_inner_load), `annular_inner_load_f32` | `plate, edge, a, b, p, r` | `w, slope, mr, mt, shear` |
| [`circular_point`](#circular_point), `circular_point_f32` | `plate, edge, a, p, r` | `w, slope, mr, mt, shear` |
| [`circular_patch`](#circular_patch), `circular_patch_f32` | `plate, edge, a, q, c, r` | `w, slope, mr, mt, shear` |
| [`cylinder_edge`](#cylinder_edge), `cylinder_edge_f32` | `plate, radius, loads, x` | `w, slope, mx, qx` |
| [`spherical_dome_weight`](#spherical_dome_weight), `spherical_dome_weight_f32` | `g, radius, phi` | `n_meridian, n_hoop` |
| [`spherical_dome_snow`](#spherical_dome_snow), `spherical_dome_snow_f32` | `s, radius, phi` | `n_meridian, n_hoop` |
| [`conical_roof_weight`](#conical_roof_weight), `conical_roof_weight_f32` | `g, alpha, s` | `n_meridian, n_hoop` |
| [`levy_simply_supported`](#levy_simply_supported), `levy_simply_supported_f32` | `plate, size, q, at, terms` | `w, mx, my, mxy` |
| [`levy_clamped`](#levy_clamped), `levy_clamped_f32` | `plate, size, q, at, terms` | `w, mx, my, mxy` |
| [`sphere_pressure`](#sphere_pressure), `sphere_pressure_f32` | `p, radius` | `n_meridian, n_hoop` |
| [`cylinder_pressure`](#cylinder_pressure), `cylinder_pressure_f32` | `p, radius` | `n_meridian, n_hoop` |
| [`cone_pressure`](#cone_pressure), `cone_pressure_f32` | `p, alpha, r0` | `n_meridian, n_hoop` |
| [`ellipsoid_pressure`](#ellipsoid_pressure), `ellipsoid_pressure_f32` | `p, a, b, phi` | `n_meridian, n_hoop` |
| [`torus_pressure`](#torus_pressure), `torus_pressure_f32` | `p, a, r0, phi` | `n_meridian, n_hoop` |
| [`navier_uniform`](#navier_uniform), `navier_uniform_f32` | `plate, size, q, at, terms` | `w, mx, my, mxy` |
| [`navier_patch`](#navier_patch), `navier_patch_f32` | `plate, size, q, patch, at, terms` | `w, mx, my, mxy` |
| [`navier_point`](#navier_point), `navier_point_f32` | `plate, size, p, load, at, terms` | `w, mx, my, mxy` |

### `circular_uniform`

- **In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

- **Call:** `circular_uniform( plate, edge, a, q, r )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `circular_uniform_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | integer, 0 or 1 | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | number | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `q` | number | force per area | The pressure, in force on each area. A positive value pushes in the direction of positive deflection. | It must be finite. |
  | `r` | number | length | The distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(circular_uniform);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = circular_uniform( $plate, 0, 1.5, 10000, 0.5 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w slope mr mt shear) ), "\n";
```

```text
w=0.018125 slope=-0.01109375 mr=4125 mt=4343.75 shear=-2500
```

### `circular_point`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

- **Call:** `circular_point( plate, edge, a, p, r )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `circular_point_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | integer, 0 or 1 | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | number | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `p` | number | force | The total force at the centre, in a force unit. | It must be finite. |
  | `r` | number | length | The distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the closed formulas for a force at the centre of a round plate.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(circular_point);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = circular_point( $plate, 0, 1.5, 5000, 0.5 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w slope mr mt shear) ), "\n";
```

```text
w=0.002927407499 slope=-0.002415371202 mr=568.2611229 mt=846.7822733 shear=-1591.549431
```

### `circular_patch`

- **In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

- **Call:** `circular_patch( plate, edge, a, q, c, r )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `circular_patch_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | integer, 0 or 1 | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | number | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `q` | number | force per area | The pressure on the disk, in force on each area. | It must be finite. |
  | `c` | number | length | The radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
  | `r` | number | length | The distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(circular_patch);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = circular_patch( $plate, 1, 1.5, 10000, 0.4, 0.5 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w slope mr mt shear) ), "\n";
```

```text
w=0.0008749175504 slope=-0.001243307086 mr=225.3228346 mt=415.7228346 shear=-1600
```

### `annular_uniform`

- **In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

- **Call:** `annular_uniform( plate, edge, a, b, q, r )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `annular_uniform_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | integer, 0 or 1 | none | How the outer rim is held: simply supported or clamped. | Finite number. |
  | `a` | number | length | The outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | number | length | The inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `q` | number | force per area | The pressure, in force on each area. | It must be finite. |
  | `r` | number | same system as the other inputs | The distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the closed formulas of a ring plate with a free inner edge.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(annular_uniform);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = annular_uniform( $plate, 0, 1.5, 0.3, 10000, 0.8 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w slope mr mt shear) ), "\n";
```

```text
w=0.01560129236 slope=-0.01984659615 mr=2719.138123 mt=4288.895762 shear=-3437.5
```

### `annular_inner_load`

- **In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

- **Call:** `annular_inner_load( plate, edge, a, b, p, r )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `annular_inner_load_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | integer, 0 or 1 | none | How the outer rim is held: simply supported or clamped. | Finite number. |
  | `a` | number | length | The outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | number | length | The inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `p` | number | force | The total force on the whole inner edge, in a force unit. Do not give a force for each length. | It must be finite. |
  | `r` | number | same system as the other inputs | The distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(annular_inner_load);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = annular_inner_load( $plate, 0, 1.5, 0.3, 500, 0.8 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w slope mr mt shear) ), "\n";
```

```text
w=0.0002717403437 slope=-0.0003936785251 mr=23.78906384 mt=76.03046104 shear=-99.47183943
```

### `navier_uniform`

- **In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

- **Call:** `navier_uniform( plate, size, q, at, terms )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `navier_uniform_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `size` | array reference, 2 numbers | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | number | force per area | The pressure, in force on each area. | It must be finite. |
  | `at` | array reference, 2 numbers | same system as the other inputs | The point `[x, y]` where you want the result. The origin is at one corner. | The point must be inside the plate. |
  | `terms` | unsigned integer | none | How many terms of the series to add. More terms give a better answer. | It must be 1 or more. |

- **Result:** a new hash reference with the keys `w`, `mx`, `my`, `mxy`. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(navier_uniform);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = navier_uniform( $plate, [ 2, 3 ], 1000, [ 1, 1.5 ], 25 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w mx my mxy) ), "\n";
```

```text
w=0.0008032985889 mx=324.664939 my=199.4080644 mxy=-8.248835494e-31
```

### `navier_patch`

- **In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

- **Call:** `navier_patch( plate, size, q, patch, at, terms )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `navier_patch_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `size` | array reference, 2 numbers | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | number | force per area | The pressure on the patch, in force on each area. | It must be finite. |
  | `patch` | array reference, 4 numbers | same system as the other inputs | Four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. | The sides must be more than 0. The whole patch must be inside the plate. |
  | `at` | array reference, 2 numbers | same system as the other inputs | The point `[x, y]` where you want the result. The origin is at one corner. | The point must be inside the plate. |
  | `terms` | unsigned integer | none | How many terms of the series to add. | It must be 1 or more. |

- **Result:** a new hash reference with the keys `w`, `mx`, `my`, `mxy`. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It adds the terms of a double sine series with the load of the patch.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(navier_patch);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = navier_patch( $plate, [ 2, 3 ], 1000, [ 1, 1.5, 0.5, 0.4 ], [ 1, 1.5 ], 25 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w mx my mxy) ), "\n";
```

```text
w=7.46891626e-05 mx=45.69491759 my=39.68448569 mxy=-2.653132205e-31
```

### `navier_point`

- **In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

- **Call:** `navier_point( plate, size, p, load, at, terms )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `navier_point_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `size` | array reference, 2 numbers | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `p` | number | force per area | The force, in a force unit. It is a force and not a pressure. | It must be finite. |
  | `load` | array reference, 2 numbers | force | The point `[x, y]` where the force acts. | It must be inside the plate. |
  | `at` | array reference, 2 numbers | same system as the other inputs | The point `[x, y]` where you want the result. | It must be inside the plate. |
  | `terms` | unsigned integer | none | How many terms of the series to add. Use many terms near the load. | It must be 1 or more. |

- **Result:** a new hash reference with the keys `w`, `mx`, `my`, `mxy`. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It adds the terms of a double sine series with the load of one force.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(navier_point);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = navier_point( $plate, [ 2, 3 ], 5000, [ 1, 1.5 ], [ 0.8, 1.2 ], 25 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w mx my mxy) ), "\n";
```

```text
w=0.001641107353 mx=776.4293717 my=505.5985272 mxy=-140.2556742
```

### `levy_simply_supported`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

- **Call:** `levy_simply_supported( plate, size, q, at, terms )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `levy_simply_supported_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `size` | array reference, 2 numbers | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | number | force per area | The pressure, in force on each area. | It must be finite. |
  | `at` | array reference, 2 numbers | same system as the other inputs | The point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | Finite number. |
  | `terms` | unsigned integer | none | How many terms of the series to add. | It must be 1 or more. |

- **Result:** a new hash reference with the keys `w`, `mx`, `my`, `mxy`. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(levy_simply_supported);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = levy_simply_supported( $plate, [ 2, 3 ], 1000, [ 1, 0.5 ], 25 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w mx my mxy) ), "\n";
```

```text
w=0.000711715684 mx=291.1876596 my=192.1125632 mxy=3.759590963e-15
```

### `levy_clamped`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

- **Call:** `levy_clamped( plate, size, q, at, terms )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `levy_clamped_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The plate from `Plate::new`. | Finite number. |
  | `size` | array reference, 2 numbers | length | The two side lengths `[a, b]`, in a length unit. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. | Each must be finite and more than 0. |
  | `q` | number | force per area | The pressure, in force on each area. | It must be finite. |
  | `at` | array reference, 2 numbers | same system as the other inputs | The point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | Finite number. |
  | `terms` | unsigned integer | none | How many terms of the series to add. | It must be 1 or more. |

- **Result:** a new hash reference with the keys `w`, `mx`, `my`, `mxy`. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(levy_clamped);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = levy_clamped( $plate, [ 2, 3 ], 1000, [ 1, 0.5 ], 25 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w mx my mxy) ), "\n";
```

```text
w=0.0004550220557 mx=190.7722621 my=151.8730891 mxy=3.898191245e-15
```

### `sphere_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

- **Call:** `sphere_pressure( p, radius )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `sphere_pressure_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `radius` | number | length | The radius of the ball, in a length unit. | It must be finite and more than 0. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(sphere_pressure);

my $result = sphere_pressure( 100000.0, 2 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=100000 n_hoop=100000
```

### `cylinder_pressure`

- **In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

- **Call:** `cylinder_pressure( p, radius )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `cylinder_pressure_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `radius` | number | length | The radius of the cylinder, in a length unit. Do not give the diameter. | It must be finite and more than 0. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin cylinder with closed ends.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(cylinder_pressure);

my $result = cylinder_pressure( 100000.0, 2 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=100000 n_hoop=200000
```

### `cone_pressure`

- **In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

- **Call:** `cone_pressure( p, alpha, r0 )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `cone_pressure_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `alpha` | number | radians | The half angle at the tip of the cone, in radians. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
  | `r0` | number | length | The radius of the ring where you want the result, in a length unit. Do not give the slant length. | It must be finite and more than 0. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(cone_pressure);

my $result = cone_pressure( 100000.0, 0.5, 1.2 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=68369.63564 n_hoop=136739.2713
```

### `ellipsoid_pressure`

- **In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

- **Call:** `ellipsoid_pressure( p, a, b, phi )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `ellipsoid_pressure_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `a` | number | length | The radius at the equator, in a length unit. | It must be finite and more than 0. |
  | `b` | number | length | The half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
  | `phi` | number | radians | The angle between the wall normal and the axis, in radians. | It must be from 0 to about 3.14159. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(ellipsoid_pressure);

my $result = ellipsoid_pressure( 100000.0, 2, 1, 0.7 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=133480.2637 n_hoop=-32709.24326
```

### `torus_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

- **Call:** `torus_pressure( p, a, r0, phi )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `torus_pressure_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `a` | number | length | The radius of the tube, in a length unit. | It must be finite and more than 0. |
  | `r0` | number | length | The distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
  | `phi` | number | radians | The angle round the tube, in radians. | It must be finite. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(torus_pressure);

my $result = torus_pressure( 100000.0, 0.5, 2, 0.7 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=46532.15175 n_hoop=25000
```

### `spherical_dome_weight`

- **In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

- **Call:** `spherical_dome_weight( g, radius, phi )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `spherical_dome_weight_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | force | The weight of the dome skin on each area, in a force unit on each area. A weight that pulls down is positive. | It must be finite. |
  | `radius` | number | length | The radius of the sphere, in a length unit. | It must be finite and more than 0. |
  | `phi` | number | radians | The angle from the top of the dome, in radians. | It must be from 0 up to, but not including, 3.14159. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(spherical_dome_weight);

my $result = spherical_dome_weight( 1000, 10, 0.5 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=-5325.997484 n_hoop=-3449.828135
```

### `spherical_dome_snow`

- **In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

- **Call:** `spherical_dome_snow( s, radius, phi )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `spherical_dome_snow_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | number | force | The load on each area of the ground, in a force unit on each area. | It must be finite. |
  | `radius` | number | length | The radius of the sphere, in a length unit. | It must be finite and more than 0. |
  | `phi` | number | radians | The angle from the top of the dome, in radians. | It must be from 0 to 1.5708 (a quarter turn). |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(spherical_dome_snow);

my $result = spherical_dome_snow( 800, 10, 0.5 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=-4000 n_hoop=-2161.209223
```

### `conical_roof_weight`

- **In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

- **Call:** `conical_roof_weight( g, alpha, s )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `conical_roof_weight_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | number | force | The weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
  | `alpha` | number | radians | The half angle at the tip of the cone, in radians. It is not the angle to the ground. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
  | `s` | number | length | The distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

- **Result:** a new hash reference with the keys `n_meridian`, `n_hoop`. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin cone with no bending.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(conical_roof_weight);

my $result = conical_roof_weight( 1000, 0.5, 4 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(n_meridian n_hoop) ), "\n";
```

```text
n_meridian=-2278.987855 n_hoop=-1047.645462
```

### `cylinder_edge`

- **In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

- **Call:** `cylinder_edge( plate, radius, loads, x )`, from the module `Math::RiceMath::PlatesShells`. For single precision, call `cylinder_edge_f32` with the same arguments. Perl gives ordinary numbers in both cases.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | hash reference | none | The wall material and thickness, from `Plate::new`. | Its thickness must be the thickness of the shell. |
  | `radius` | number | length | The radius of the pipe, in a length unit. | It must be finite and more than 0. |
  | `loads` | array reference, 2 numbers | force | Two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. | Both must be finite. |
  | `x` | number | length | The distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

- **Result:** a new hash reference with the keys `w`, `slope`, `mx`, `qx`. `w` is the deflection, `slope` is the slope, `mx` is the bending moment, `qx` is the shear force. The units follow the units of the inputs. four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Correct the argument that `field` names, so that it follows the limits in the table.
- **Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

- **Example:**

```perl example
use 5.020;
use strict;
use warnings;

use Math::RiceMath::PlatesShells qw(cylinder_edge);

my $plate = { e => 210e9, h => 0.02, nu => 0.3 };
my $result = cylinder_edge( $plate, 1, [ 100, 50 ], 0.2 );
print join( q{ }, map { $_ . '=' . sprintf '%.10g', $result->{$_} } qw(w slope mx qx) ), "\n";
```

```text
w=7.841907449e-07 slope=-2.6080074e-06 mx=12.64002667 qx=-296.0698541
```

## Expanded plate loads

Use `$plate = { e => 12, h => 1, nu => 0.3 }` for these examples.
Import each function from `Math::RiceMath::PlatesShells` before calling it.

### `annular_uniform_edges`

Call `annular_uniform_edges($plate, edges, a, b, q, r)`. Use `annular_uniform_edges_f32` for single precision. Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `Result5(w, slope, mr, mt, shear)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `annular_uniform_edges($plate, [1,3], 1, .2, 1, .5)->{w}` prints `0.0132129412` with `printf "%.10f", ...`.

### `annular_ring`

Call `annular_ring($plate, edges, a, b, p, c, r)`. Use `annular_ring_f32` for single precision. Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `Result5(w, slope, mr, mt, shear)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `annular_ring($plate, [1,3], 1, .2, 1, .6, .5)->{w}` prints `0.0037226879` with `printf "%.10f", ...`.

### `levy_edges_uniform`

Call `levy_edges_uniform($plate, edges, size, q, at, terms)`. Use `levy_edges_uniform_f32` for single precision. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_uniform($plate, [1,2], [2,3], 1, [1,0], 21)->{w}` prints `0.1271466928` with `printf "%.10f", ...`.

### `levy_edges_hydrostatic`

Call `levy_edges_hydrostatic($plate, edges, size, q, at, terms)`. Use `levy_edges_hydrostatic_f32` for single precision. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_hydrostatic($plate, [1,2], [2,3], [1,2], [1,0], 21)->{w}` prints `0.2025362161` with `printf "%.10f", ...`.

### `levy_edges_point`

Call `levy_edges_point($plate, edges, size, p, load_at, at, terms)`. Use `levy_edges_point_f32` for single precision. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_point($plate, [1,2], [2,3], 1, [1,.3], [1,0], 21)->{w}` prints `0.0529118730` with `printf "%.10f", ...`.

### `circular_offcentre`

Call `circular_offcentre($plate, edge, a, p, c, at, terms)`. Use `circular_offcentre_f32` for single precision. The edge is 0 (simply supported) or 1 (clamped). The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

The result is four numbers: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite. Perl raises the usual `die` with the name of the input.

Example: `circular_offcentre([12,1,.3], 1, 1, 1, .5, [.5,1], 60)->{w}` prints `0.0050336094` with `printf "%.10f", ...`.

## Series convergence helpers

These helpers use double because the C library has only double callbacks and no `_f32` exports for these helpers.
A callback exception is caught inside the callback and rethrown after the C call returns.

### `series_sum_st`

- **In plain words:** Adds terms in order. Stops when the term magnitude is at most `rel_tol` times the sum magnitude. This rule does not prove convergence.
- **Inputs:** `series_sum_st(max_terms, rel_tol, term)`. `max_terms` is an integer from 1 to 4294967295. `rel_tol` is finite and positive. `term` is a code reference that takes the index `k`, counted from zero, and returns a finite term.
- **Units:** Terms, the sum and `rel_tol` are dimensionless. The caller scales the result. `max_terms` and `terms` are counts.
- **Result:** A new hash reference with `sum` and `terms`, the sum and number of terms used.
- **Errors:** Throws `Math::RiceMath::PlatesShells::Error::InvalidInput` for invalid inputs, nonfinite terms or sums, or no stop within `max_terms`. The `field` names `rel_tol`, `max_terms`, `term` or `sum` (or `extrapolated sum` for Aitken). Callback exceptions are rethrown after C returns.
- **Method:** Adds terms in order. Stops when the term magnitude is at most `rel_tol` times the sum magnitude. This rule does not prove convergence.

```perl example
use 5.020;
use strict;
use warnings;
use Math::RiceMath::PlatesShells qw(series_sum_st);

my $result = series_sum_st(500, 1e-12, sub { my ($k) = @_; return 0.5 ** $k; });
printf "sum=%.10g terms=%d\n", $result->{sum}, $result->{terms};
```

```text
sum=2 terms=40
```

### `series_sum_aitken`

- **In plain words:** Applies Aitken delta-squared to three partial sums. Stops when two successive estimates agree within `rel_tol` times the newer estimate magnitude.
- **Inputs:** `series_sum_aitken(max_terms, rel_tol, term)`. `max_terms` is an integer from 3 to 4294967295. `rel_tol` is finite and positive. `term` is a code reference that takes the index `k`, counted from zero, and returns a finite term.
- **Units:** Terms, the sum and `rel_tol` are dimensionless. The caller scales the result. `max_terms` and `terms` are counts.
- **Result:** A new hash reference with `sum` and `terms`, the sum and number of terms used.
- **Errors:** Throws `Math::RiceMath::PlatesShells::Error::InvalidInput` for invalid inputs, nonfinite terms or sums, or no stop within `max_terms`. The `field` names `rel_tol`, `max_terms`, `term` or `sum` (or `extrapolated sum` for Aitken). Callback exceptions are rethrown after C returns.
- **Method:** Applies Aitken delta-squared to three partial sums. Stops when two successive estimates agree within `rel_tol` times the newer estimate magnitude.

```perl example
use 5.020;
use strict;
use warnings;
use Math::RiceMath::PlatesShells qw(series_sum_aitken);

my $result = series_sum_aitken(500, 1e-12, sub { my ($k) = @_; return 0.5 ** $k; });
printf "sum=%.10g terms=%d\n", $result->{sum}, $result->{terms};
```

```text
sum=2 terms=4
```

## Errors

A call that fails throws an object of the class `Math::RiceMath::PlatesShells::Error` or one of its subclasses: `InvalidInput`, `NullPointer`, `Panic` and `UnknownError`. `LibraryNotFound` is thrown when the C library cannot load. Catch the call with `eval`, save `$@` at once, and use `->isa` to select the subclass. The text of the object is a short message.

| Field | Meaning |
|---|---|
| `status` | The full status code of the C library. |
| `kind`, `kind_name` | The kind of error and its name. |
| `field`, `reason` | The argument that is wrong, and why. |
| `position` | The index of the argument, from zero. It is -1 if not known. |
| `expected`, `found`, `index`, `expected_value`, `found_value` | More details. They are `undef` when not set. |

An invalid plate field gives the position of the argument `plate`. The fields `m0` and `q0` give the position of `loads`. `LibraryNotFound` has a message and no numeric details.

## Number types

A name without a suffix uses the C type `double`. A name that ends with `_f32` uses the C type `float` for the numbers. Perl gives and takes ordinary numbers in both cases. Counts (`terms`) and edge codes stay integers. Use the double form when you can.

## Accuracy

The tests compare every result with reference values that come from a high-precision calculation of the same formulas. The reference was made with 60 digits. The largest difference is 80.20 units of rounding for `float64` and 58.97 units of rounding for `float32`. A unit of rounding is the size of the last digit that the number type keeps. The tests of this module also hold every result inside a limit for each test row. The limit is `|y - o| <= k * eps * scale`, where `eps` is the rounding unit of the type. The Perl module gives the same numbers as the C library, bit for bit, in both precisions. The tests replay each reference row through the module.

## Release notes

Newest first. This list shows only what a Perl user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** The Perl module is in the repository. Install it with `cpanm Math::RiceMath::PlatesShells`, or build it from a checkout, as the Install section shows. It was not yet on CPAN in 0.1.1.
- **0.1.0 (2026-12-08):** First release of the Rust crate. The Perl module wraps its 19 functions through the C library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

## Technical notes

The Perl binding has no mechanics formulas. FFI::Platypus calls the C library in [capi/](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md), which calls the Rust core. Both precisions keep the C results. The test `perl/t/10-replay.t` replays every reference row and compares the result bits, the status codes and the error details with a run of the Rust core that the gate gives.

To build a local Perl installation, run `perl Makefile.PL` and `make` in `perl/`, and then use the usual MakeMaker prefix. This does not build or bundle the C library. For a local installation, keep `RICEMATH_PLATES_SHELLS_LIB` set, because the default path is for use from the checkout. See [the C error details](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md#codes-and-error-details) for the code of the status.

From the root of the checkout, run `nice -n 10 tools/gate.sh`. Its Perl steps run `perl -c`, `podchecker`, `perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy -st` with `perl/.perltidyrc`, and then `prove -I perl/lib -r perl/t`. The gate gives the built C library and the Rust reference results to the tests. A tool that is not installed is reported as skipped. The last line is `GATE GREEN`.

A lint exception uses `## no critic (Policy::Name) -- reason` on the smallest scope. An exception with no name or no reason fails the gate.

`perl/t/20-docs.t` checks the example program and its output against this page. It runs each `perl example` block of this page and compares its output with the text block after it. It also checks that the function index names every export. `perl/t/21-dist.t` copies `perl/` to a temporary folder, checks the manifest, and runs `perl Makefile.PL`, `make distcheck` and `make dist`.

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
