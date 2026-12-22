# Math::RiceMath::PlatesShells, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1721 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

This module is the Perl version of the library. It calls the C library of this repository. It has one function for each calculation, in a double precision form and in a single precision form that ends with `_f32`. Use one consistent system  <<cut 64 chars by kit>>

## Install

The module is on CPAN as `Math::RiceMath::PlatesShells`. Read the [MetaCPAN page](https://metacpan.org/pod/Math::RiceMath::PlatesShells) for the release notes.

You need the C library too. It is not inside the CPAN distribution. Download a prebuilt library from the [releases page](https://github.com/ricemath/ricemath-plates-shells/releases). Then set `RICEMATH_PLATES_SHELLS_LIB` to its full path, o <<cut 44 chars by kit>>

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

The module looks for `target/release/libricemath_plates_shells_capi.so` in the checkout (`.dylib` on macOS). Set the variable `RICEMATH_PLATES_SHELLS_LIB` to the full path of the shared library to use another file. The library loads when yo <<cut 131 chars by kit>>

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

All arguments are positional. `plate` is a hash reference `{ e => E, h => h, nu => nu }`. The library checks the fields and computes the flexural rigidity. `edge` is 0 for a simply supported edge or 1 for a clamped edge. Fixed arrays are ar <<cut 498 chars by kit>>

| Functions | Arguments | Result keys |
|---|---|---|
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

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the unit <<cut 120 chars by kit>>
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `q` is  <<cut 198 chars by kit>>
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

- **Result:** a new hash reference with the keys `w`, `slope`, `mr`, `mt`, `shear`. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the unit <<cut 120 chars by kit>>
- **Errors:** the call throws a `Math::RiceMath::PlatesShells::Error::InvalidInput` object. Its field `field` names the wrong argument, and its field `reason` says why. Cause: `a` is not finite or not more than 0. It also fails when `p` is  <<cut 160 chars by kit>>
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
  | `a` | number | length | The radius of the plate, in a length unit. | It must be finite a
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 45907 bytes)
