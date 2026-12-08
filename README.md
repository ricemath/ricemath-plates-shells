# ricemath-plates-shells: thin plate and shell stress and deflection in Rust

Rust functions for the deflection, slope, bending moment and shear force of thin elastic plates (Kirchhoff
plate theory: circular and annular plates, Navier and Levy series for rectangular plates) and for the
membrane forces and edge bending of thin shells of revolution, for `f32` and `f64`.

A pure Go port of every function is in `go/` (package `platesshells`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

Status: release 0.1 is ready for the owner to publish. Nothing is on crates.io yet.

## What you can compute

[Guide index: Which function do I need?](docs/guide/index.md)

- [Circular plate deflection and moments (uniform, point and patch load)](docs/guide/circular-plate-deflection-and-moments.md)
- [Annular plate (plate with a hole) deflection and moments](docs/guide/annular-plate-deflection-and-moments.md)
- [Rectangular plate deflection and moments with the Navier and Levy series](docs/guide/rectangular-plate-navier-and-levy-series.md)
- [Membrane forces of a pressure vessel shell (sphere, cylinder, cone, ellipsoid, torus)](docs/guide/shell-membrane-forces-under-pressure.md)
- [Dome and conical roof forces under dead load and snow](docs/guide/dome-and-conical-roof-forces-under-weight-and-snow.md)
- [Edge bending of a long cylinder](docs/guide/long-cylinder-edge-bending.md)

## Install

```toml
[dependencies]
ricemath-plates-shells = "0.1.0"
```

The package name is `ricemath-plates-shells`; the library name is `ricemath_plates_shells`. The crate is not
published yet (`publish = false` in `Cargo.toml`); the owner publishes release 0.1.

## Compute the centre deflection of a clamped circular plate under uniform pressure

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

// Steel plate: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3; radius 0.5 m; pressure 1e4 N/m^2; at the centre.
let p = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mr, mt, qr] = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.0)?;
// w: deflection, slope: dw/dr, mr and mt: bending moments per unit length, qr: shear per unit length.
assert!(w > 0.0 && w < 1e-3);
```

## Compute a partial sum of the Navier series

```rust
use ricemath_plates_shells::{Plate, navier_uniform};

// Square plate 1 m by 1 m, simply supported on four edges; pressure 1e4 N/m^2; at the centre.
let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// The result is the partial sum of the first `terms` = 25 terms of the double series.
let [w, mx, my, mxy] = navier_uniform(&p, [1.0, 1.0], 1e4, [0.5, 0.5], 25)?;
// w: deflection; mx, my: bending moments per unit length; mxy: twisting moment (0 at the centre).
assert!(w > 0.0);
```

The crate is unit-neutral: give every value in one consistent unit system (for example lengths in m,
pressures in N/m^2, moments per unit length in N m/m). Angles are in radians.

<a id="function-index"></a>

## Functions

All items are at the crate root. `plate` is a `Plate` made with `Plate::new(e, h, nu)`; `edge` is
`Edge::SimplySupported` or `Edge::Clamped`. Every function returns `Result<[T; N], Error>` with `T` = `f32` or `f64`.

The last two columns give the largest route O error of `docs/validation-report.json` for the item (largest
`worst` over its methods), in units of rounding of the type scaled to the row.

| Item | What it gives | Stated range | Largest error f64 | Largest error f32 |
|---|---|---|---|---|
| `Plate::new(e, h, nu)` | `Plate` with flexural rigidity `d = E h^3 / (12 (1 - nu^2))` | `e`, `h` > 0; `nu` in (-1, 0.5]; `d` finite | 0.852 | 0.856 |
| `circular_uniform(plate, edge, a, q, r)` | `[w, slope, mr, mt, qr]` of a solid circular plate, uniform load | `a` > 0; `r` in [0, a] | 2.132 | 2.077 |
| `circular_point(plate, edge, a, p, r)` | `[w, slope, mr, mt, qr]`, central point load | `a` > 0; `r` in (0, a] | 1.587 | 1.546 |
| `circular_patch(plate, edge, a, q, c, r)` | `[w, slope, mr, mt, qr]`, uniform load on a central disk | `a` > 0; `c` in (0, a]; `r` in [0, a] | 1.626 | 1.709 |
| `annular_uniform(plate, edge, a, b, q, r)` | `[w, slope, mr, mt, qr]` of an annular plate, free inner edge, uniform load | `a` > 0; `b` in (0, a); `r` in [b, a] | 7.310 | 2.410 |
| `annular_inner_load(plate, edge, a, b, p, r)` | `[w, slope, mr, mt, qr]`, line load on the free inner edge | `a` > 0; `b` in (0, a); `r` in [b, a] | 1.948 | 1.897 |
| `navier_uniform(plate, size, q, at, terms)` | `[w, mx, my, mxy]`, Navier double series (partial sum), uniform load | `a`, `b` > 0; `at` in the plate; `terms` >= 1 | 4.517 | 4.242 |
| `navier_patch(plate, size, q, patch, at, terms)` | `[w, mx, my, mxy]`, Navier series, uniform load on a rectangle | as above; the patch inside the plate | 0.657 | 0.820 |
| `navier_point(plate, size, p, load, at, terms)` | `[w, mx, my, mxy]`, Navier series, point load | as above; the load point inside the plate | 1.569 | 3.157 |
| `levy_simply_supported(plate, size, q, at, terms)` | `[w, mx, my, mxy]`, Levy single series, all edges simply supported | `a`, `b` > 0; `x` in [0, a]; `y` in [-b/2, b/2]; `terms` >= 1 | 3.840 | 3.691 |
| `levy_clamped(plate, size, q, at, terms)` | `[w, mx, my, mxy]`, Levy series, edges `y = +-b/2` clamped | as `levy_simply_supported` | 2.943 | 3.965 |
| `sphere_pressure(p, radius)` | `[n, n]` membrane forces of a sphere | `radius` > 0 | 0 | 0.242 |
| `cylinder_pressure(p, radius)` | `[axial, hoop]` forces of a closed cylinder | `radius` > 0 | 0 | 0.242 |
| `cone_pressure(p, alpha, r0)` | `[meridian, hoop]` forces of a cone | `alpha` in [0, pi/2); `r0` > 0 | 0 | 0.829 |
| `ellipsoid_pressure(p, a, b, phi)` | `[meridian, hoop]` forces of an ellipsoid of revolution | `a`, `b` > 0; `phi` in [0, pi] | 1.311 | 1.311 |
| `torus_pressure(p, a, r0, phi)` | `[meridian, hoop]` forces of a torus | `a`, `r0` > 0; `r0` > `a` | 2.365 | 5.125 |
| `spherical_dome_weight(g, radius, phi)` | `[meridian, hoop]` forces of a spherical dome under its weight | `radius` > 0; `phi` in [0, pi) | 1.053 | 0.948 |
| `spherical_dome_snow(s, radius, phi)` | `[meridian, hoop]` forces of a spherical dome under snow | `radius` > 0; `phi` in [0, pi/2] | 0.457 | 0.513 |
| `conical_roof_weight(g, alpha, s)` | `[meridian, hoop]` forces of a conical roof under its weight | `alpha` in [0, pi/2); `s` >= 0 | 0.995 | 1.523 |
| `cylinder_edge(plate, radius, loads, x)` | `[w, slope, mx, qx]` of a long thin cylinder under edge loads | `radius` > 0; `x` >= 0 | 80.2 | 58.97 |

Inputs: `size = [a, b]`, `at = [x, y]`, `patch = [xi, eta, u, v]`, `load = [xi, eta]`, `loads = [m0, q0]`.
The series functions give the partial sum of `terms` terms. The types `Float` (the trait of `f32` and `f64`),
`Error`, `Plate`, `Edge` and the constant `VERSION` are also at the root.

## Errors and input rules

Every function returns `Err(Error::InvalidInput { name, reason })` when an input is NaN, infinite or outside
its domain. It checks the inputs in the order of its arguments and names the first one that fails
(for example `"e"`, `"nu"`, `"a"`, `"r"`, `"terms"`). It computes nothing before the checks pass.

```rust
use ricemath_plates_shells::{Error, Plate};

let bad = Plate::new(-1.0_f64, 0.01, 0.3);
assert!(matches!(bad, Err(Error::InvalidInput { name: "e", .. })));
```

All functions work with `f32` and `f64`; the type of the inputs picks the type of the result.

```rust
use ricemath_plates_shells::sphere_pressure;

let [n, _] = sphere_pressure(1.0e5_f32, 2.0)?;
assert!((n - 1.0e5).abs() < 1.0);
```

Series functions (`navier_*`, `levy_*`) take the number of `terms` from the caller and return that partial
sum; `terms` must be at least 1. The crate is `no_std` when the default feature `std` is off, allocates nothing and
uses `libm` for all transcendental math.

## Accuracy and validation

`docs/validation-report.json` has 50 lines: 25 function and method cases, each for `f64` and `f32`.
Each line gives the number of fixture rows, the rows that test an error, the rows also checked by route X, and the
`worst` difference to the reference, in units of rounding of the type scaled to the row. The references are
mpmath at 60 digits (routes O and S) and numpy in `float64` (route X, Navier series); none calls this crate.
The worst difference is below 8 units in all cases except `cylinder_edge` (80.2 for `f64`, 59.0 for `f32`).
The crate makes no other accuracy claim. It is a calculation library of pure mechanics, not a design tool.

## Citations

The methods are those of Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*. The book was not read
for this crate (`read: none`); every formula is written from the mathematics in `spec/*.yaml`. See `PROVENANCE.md`
and `NOTICE`.

## C library

The C99 library in `capi/` has 41 exported functions: 19 numeric functions in both
precisions and three error/version helpers. It is not published; see
[docs/c-api.md](docs/c-api.md) for build, linking and calling instructions.

## JavaScript and WebAssembly

The private JavaScript wrapper in `wasm/js/` calls the WebAssembly module in both
precisions from Node or a browser. Neither package is published; see
[docs/wasm.md](docs/wasm.md) for build instructions, calling rules and the checked example.

## Python

The package `pyrmathplatesshells` in `python/` calls the C library through `ctypes`; see
[docs/python.md](docs/python.md) for install, setup, the API, threads and the checked example.
The PyPI package is `pyrmathplatesshells` (platform wheels that hold the C library).
The Perl binding `Math::RiceMath::PlatesShells` uses FFI::Platypus; see [docs/perl.md](docs/perl.md).

Licence: MIT OR Apache-2.0.
