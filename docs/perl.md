# Perl binding

## Status

`Math::RiceMath::PlatesShells` in `perl/` is not on CPAN. The distribution is not
published. It runs from this repository or from a local installation with a
separately built C library. Perl 5.20 or later is required.

## Why this route

FFI::Platypus 2.00 or later is the only runtime dependency. It calls the C library
in [capi/](c-api.md), which calls the Rust core. The Perl binding contains no
mechanics formulas. Both precisions preserve the C results; `perl/t/10-replay.t`
replays every fixture row and compares result bits, status codes and error details
with a Rust core run supplied by the gate.

Use consistent units and radians. The scope, input domains and sign conventions
are those of the [Rust function index](../README.md#function-index) and
[guides](guide/index.md). Series return the requested partial sum; the caller
chooses `terms` and checks convergence.

## Setup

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

## API

Nothing is exported by default. Import the desired names explicitly with
`use Math::RiceMath::PlatesShells qw(circular_uniform);`. All arguments are
positional. Unsuffixed names use C `double`; names ending in `_f32` use C `float`
for numeric inputs and outputs. Perl receives ordinary numeric scalars in both
cases. Counts and edge codes keep their integer types.

`plate` is a hash reference `{ e => E, h => h, nu => nu }`; the C core validates
its fields and computes its rigidity. `edge` is 0 for simply supported or 1 for
clamped. Fixed arrays are array references: `size = [a, b]`, `at = [x, y]`,
`load = [xi, eta]`, `patch = [xi, eta, u, v]` (centre and side lengths), and
`loads = [m0, q0]`. `terms` is a positive unsigned 32-bit integer.
Navier uses `y` in `[0, b]`; Levy uses `y` in `[-b/2, b/2]`.

Every call returns a new hash reference. The result column lists its keys in
mechanical order; hash iteration order is not specified. Each table row names
both available functions and their shared argument list.

| Functions | Arguments | Result keys |
|---|---|---|
| `circular_uniform`, `circular_uniform_f32` | `plate, edge, a, q, r` | `w, slope, mr, mt, shear` |
| `annular_uniform`, `annular_uniform_f32` | `plate, edge, a, b, q, r` | `w, slope, mr, mt, shear` |
| `annular_inner_load`, `annular_inner_load_f32` | `plate, edge, a, b, p, r` | `w, slope, mr, mt, shear` |
| `circular_point`, `circular_point_f32` | `plate, edge, a, p, r` | `w, slope, mr, mt, shear` |
| `circular_patch`, `circular_patch_f32` | `plate, edge, a, q, c, r` | `w, slope, mr, mt, shear` |
| `cylinder_edge`, `cylinder_edge_f32` | `plate, radius, loads, x` | `w, slope, mx, qx` |
| `spherical_dome_weight`, `spherical_dome_weight_f32` | `g, radius, phi` | `n_meridian, n_hoop` |
| `spherical_dome_snow`, `spherical_dome_snow_f32` | `s, radius, phi` | `n_meridian, n_hoop` |
| `conical_roof_weight`, `conical_roof_weight_f32` | `g, alpha, s` | `n_meridian, n_hoop` |
| `levy_simply_supported`, `levy_simply_supported_f32` | `plate, size, q, at, terms` | `w, mx, my, mxy` |
| `levy_clamped`, `levy_clamped_f32` | `plate, size, q, at, terms` | `w, mx, my, mxy` |
| `sphere_pressure`, `sphere_pressure_f32` | `p, radius` | `n_meridian, n_hoop` |
| `cylinder_pressure`, `cylinder_pressure_f32` | `p, radius` | `n_meridian, n_hoop` |
| `cone_pressure`, `cone_pressure_f32` | `p, alpha, r0` | `n_meridian, n_hoop` |
| `ellipsoid_pressure`, `ellipsoid_pressure_f32` | `p, a, b, phi` | `n_meridian, n_hoop` |
| `torus_pressure`, `torus_pressure_f32` | `p, a, r0, phi` | `n_meridian, n_hoop` |
| `navier_uniform`, `navier_uniform_f32` | `plate, size, q, at, terms` | `w, mx, my, mxy` |
| `navier_patch`, `navier_patch_f32` | `plate, size, q, patch, at, terms` | `w, mx, my, mxy` |
| `navier_point`, `navier_point_f32` | `plate, size, p, load, at, terms` | `w, mx, my, mxy` |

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
`q0` map to `loads`. See [C error details](c-api.md#codes-and-error-details) for
the code encoding. `LibraryNotFound` has a loader message rather than numeric
C details.

## Lint and tests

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
and checks that the API table names every optional export. An output mismatch
reports the document line. `perl/t/21-dist.t` copies `perl/` to a temporary
directory, checks the manifest and runs `perl Makefile.PL`, `make distcheck`
and `make dist`. It verifies a nonempty tarball and cleans up the temporary
copy, leaving no distribution files in the checkout. If `make` is absent,
that test skips with a reason.

## Example

[example.pl](../perl/examples/example.pl) calls circular, Navier, dome and
membrane modules, including a float call and an invalid radius caught by class.
Double results use `%.15g`; float results use `%.6g`.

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
