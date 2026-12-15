# MATLAB and Octave

The package `ricemath.platesshells` calls the C library ([docs/c-api.md](c-api.md)) through one MEX
gateway. Every number comes from the C library; the wrappers do no arithmetic.

## Status

Not published. There is no File Exchange upload and no package registry entry. Build it from a checkout.

## Build with Octave

From the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-plates-shells-capi
mkdir -p target/matlab
mkoctfile --mex -Wall -Wextra -Werror -Icapi/include -Imatlab/generated \
  -o target/matlab/ricemath_platesshells_mex \
  matlab/src/mex_core.c target/release/libricemath_plates_shells_capi.a -lm
```

Then in Octave:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
r = ricemath.platesshells.sphere_pressure(2, 3);
```

To install it as an Octave package, build the tarball in a folder outside the tree and install it:

```octave
addpath('matlab/pkg');
tarball = build_pkg('/tmp/ricemath-pkg', 'target/matlab/ricemath_platesshells_mex.mex');
pkg install -local /tmp/ricemath-pkg/ricemath-platesshells-0.1.1.tar.gz
pkg load ricemath-platesshells
```

`build_pkg` never writes into the tree. The package needs Octave 8.0.0 or later.

## Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/generated -output ricemath_platesshells_mex ...
  matlab/src/mex_core.c target/release/libricemath_plates_shells_capi.a
```

The gate does not run this step: it has no MATLAB licence. Running `checkcode` is an owner step (D54).

## API

Real arrays. A scalar argument broadcasts; the shape of an array argument is kept. If every input is
`single`, the call uses the `_f32` export and the result is `single`; otherwise it uses the `double` export.
`plate` is `[E, h, nu]`. The argument `edge` is the edge code of the C API.

| Function | C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|---|
| `circular_uniform` | `rm_platesshells_circular_uniform` (`rm_platesshells_circular_uniform_f32`) | `ricemath.platesshells.circular_uniform(plate, edge, a, q, r)` | plate, edge, a, q, r | w, slope, mr, mt, shear |
| `annular_uniform` | `rm_platesshells_annular_uniform` (`rm_platesshells_annular_uniform_f32`) | `ricemath.platesshells.annular_uniform(plate, edge, a, b, q, r)` | plate, edge, a, b, q, r | w, slope, mr, mt, shear |
| `annular_inner_load` | `rm_platesshells_annular_inner_load` (`rm_platesshells_annular_inner_load_f32`) | `ricemath.platesshells.annular_inner_load(plate, edge, a, b, p, r)` | plate, edge, a, b, p, r | w, slope, mr, mt, shear |
| `circular_point` | `rm_platesshells_circular_point` (`rm_platesshells_circular_point_f32`) | `ricemath.platesshells.circular_point(plate, edge, a, p, r)` | plate, edge, a, p, r | w, slope, mr, mt, shear |
| `circular_patch` | `rm_platesshells_circular_patch` (`rm_platesshells_circular_patch_f32`) | `ricemath.platesshells.circular_patch(plate, edge, a, q, c, r)` | plate, edge, a, q, c, r | w, slope, mr, mt, shear |
| `cylinder_edge` | `rm_platesshells_cylinder_edge` (`rm_platesshells_cylinder_edge_f32`) | `ricemath.platesshells.cylinder_edge(plate, radius, loads, x)` | plate, radius, loads, x | w, slope, mx, qx |
| `spherical_dome_weight` | `rm_platesshells_spherical_dome_weight` (`rm_platesshells_spherical_dome_weight_f32`) | `ricemath.platesshells.spherical_dome_weight(g, radius, phi)` | g, radius, phi | n_meridian, n_hoop |
| `spherical_dome_snow` | `rm_platesshells_spherical_dome_snow` (`rm_platesshells_spherical_dome_snow_f32`) | `ricemath.platesshells.spherical_dome_snow(s, radius, phi)` | s, radius, phi | n_meridian, n_hoop |
| `conical_roof_weight` | `rm_platesshells_conical_roof_weight` (`rm_platesshells_conical_roof_weight_f32`) | `ricemath.platesshells.conical_roof_weight(g, alpha, s)` | g, alpha, s | n_meridian, n_hoop |
| `levy_simply_supported` | `rm_platesshells_levy_simply_supported` (`rm_platesshells_levy_simply_supported_f32`) | `ricemath.platesshells.levy_simply_supported(plate, size, q, at, terms)` | plate, size, q, at, terms | w, mx, my, mxy |
| `levy_clamped` | `rm_platesshells_levy_clamped` (`rm_platesshells_levy_clamped_f32`) | `ricemath.platesshells.levy_clamped(plate, size, q, at, terms)` | plate, size, q, at, terms | w, mx, my, mxy |
| `sphere_pressure` | `rm_platesshells_sphere_pressure` (`rm_platesshells_sphere_pressure_f32`) | `ricemath.platesshells.sphere_pressure(p, radius)` | p, radius | n_meridian, n_hoop |
| `cylinder_pressure` | `rm_platesshells_cylinder_pressure` (`rm_platesshells_cylinder_pressure_f32`) | `ricemath.platesshells.cylinder_pressure(p, radius)` | p, radius | n_meridian, n_hoop |
| `cone_pressure` | `rm_platesshells_cone_pressure` (`rm_platesshells_cone_pressure_f32`) | `ricemath.platesshells.cone_pressure(p, alpha, r0)` | p, alpha, r0 | n_meridian, n_hoop |
| `ellipsoid_pressure` | `rm_platesshells_ellipsoid_pressure` (`rm_platesshells_ellipsoid_pressure_f32`) | `ricemath.platesshells.ellipsoid_pressure(p, a, b, phi)` | p, a, b, phi | n_meridian, n_hoop |
| `torus_pressure` | `rm_platesshells_torus_pressure` (`rm_platesshells_torus_pressure_f32`) | `ricemath.platesshells.torus_pressure(p, a, r0, phi)` | p, a, r0, phi | n_meridian, n_hoop |
| `navier_uniform` | `rm_platesshells_navier_uniform` (`rm_platesshells_navier_uniform_f32`) | `ricemath.platesshells.navier_uniform(plate, size, q, at, terms)` | plate, size, q, at, terms | w, mx, my, mxy |
| `navier_patch` | `rm_platesshells_navier_patch` (`rm_platesshells_navier_patch_f32`) | `ricemath.platesshells.navier_patch(plate, size, q, patch, at, terms)` | plate, size, q, patch, at, terms | w, mx, my, mxy |
| `navier_point` | `rm_platesshells_navier_point` (`rm_platesshells_navier_point_f32`) | `ricemath.platesshells.navier_point(plate, size, p, load, at, terms)` | plate, size, p, load, at, terms | w, mx, my, mxy |
| `version` | `rm_platesshells_version` | `ricemath.platesshells.version()` | none | text |

Two output forms:

- `r = f(...)`: a C status raises an error. The identifier is `ricemath:platesshells:<kind>` with kind
  `invalid_input`, `null_pointer`, `panic` or `unknown_error`. The text is `invalid input <field>: <reason>`.
- `[r, err] = ricemath_platesshells_call('f', ...)`: no error is raised. `r` is `[]` and `err` is a struct
  with `status`, `kind_name`, `message` and the set detail fields `field`, `reason`, `argument_index`.
  On success `err` is `[]`.

## Bits

The results are the same bits as the Rust core. Compare them with `num2hex(r.w)` or
`typecast(r.w, 'uint64')`. The tests replay every fixture row and compare bits, status codes and detail fields.

## Lint and tests

- `miss_hit` checks the `.m` files with `matlab/miss_hit.cfg`.
- The gateway C file is compiled with `-Wall -Wextra -Werror` by the gate.
- The generated files are checked against `tools/matlab/gen_mex.py`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m`, including the fixture replay.
- A MISS_HIT exception uses `% mh:ignore_style` on the affected line, with a reason in a comment.
- Tests are Octave `%!test` blocks inside each `test_*.m` file. A function that a block uses is a
  `%!function` block placed before it.

## Example

```matlab
% Example of ricemath.platesshells: five calls and one error in the two-output form.
%
% Copyright (c) 2026 Kevin J. Rice
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.circular_uniform(plate, 1, 0.5, 1000, [0 0.25 0.5]);
fprintf('circular_uniform w = %.12g %.12g %.12g\n', r.w);
s = ricemath.platesshells.sphere_pressure(2, 3);
fprintf('sphere_pressure n_meridian = %.12g, n_hoop = %.12g\n', s.n_meridian, s.n_hoop);
c = ricemath.platesshells.cylinder_pressure(2, 3);
fprintf('cylinder_pressure fields: %s\n', strjoin(fieldnames(c)', ' '));
n = ricemath.platesshells.navier_uniform(plate, [1 1], 1000, [0.5 0.5], 10);
fprintf('navier_uniform mx = %.12g\n', n.mx);
fprintf('version = %s\n', ricemath.platesshells.version());
[~, err] = ricemath_platesshells_call('sphere_pressure', 1, -1);
fprintf('error: status %d, kind %s, field %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
circular_uniform w = 5.33203125e-05 2.99926757812e-05 0
sphere_pressure n_meridian = 3, n_hoop = 3
cylinder_pressure fields: n_meridian n_hoop
navier_uniform mx = 47.9669956094
version = 0.1.1
error: status 513, kind invalid_input, field radius
```
