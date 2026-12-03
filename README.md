# ricemath-plates-shells: thin plate and shell stress and deflection in Rust

Rust functions for the deflection, slope, bending moment and shear force of thin elastic plates (Kirchhoff
plate theory: circular and annular plates, Navier and Levy series for rectangular plates) and for the
membrane forces and edge bending of thin shells of revolution, for `f32` and `f64`.

## What you can compute

- [Circular plate deflection and moments (uniform, point and patch load)](docs/guide/circular-plate-deflection-and-moments.md)
- [Annular plate (plate with a hole) deflection and moments](docs/guide/annular-plate-deflection-and-moments.md)
- [Rectangular plate deflection and moments with the Navier and Levy series](docs/guide/rectangular-plate-navier-and-levy-series.md)
- [Membrane forces of a pressure vessel shell (sphere, cylinder, cone, ellipsoid, torus)](docs/guide/shell-membrane-forces-under-pressure.md)
- [Dome and conical roof forces under dead load and snow](docs/guide/dome-and-conical-roof-forces-under-weight-and-snow.md)
- [Edge bending of a long cylinder](docs/guide/long-cylinder-edge-bending.md)

## Install

```toml
[dependencies]
ricemath-plates-shells = "0.0.0"
```

The package name is `ricemath-plates-shells`; the library name is `ricemath_plates_shells`. The crate is not
published yet (`publish = false` in `Cargo.toml`).

## Compute the centre deflection of a clamped circular plate under uniform pressure

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

// Steel plate: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3; radius 0.5 m; pressure 1e4 N/m^2; at the centre.
let p = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mr, mt, qr] = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.0)?;
// w: deflection, slope: dw/dr, mr and mt: bending moments per unit length, qr: shear per unit length.
assert!(w > 0.0 && w < 1e-3);
```

The crate is unit-neutral: give every value in one consistent unit system (for example lengths in m,
pressures in N/m^2, moments per unit length in N m/m). Angles are in radians.

## Function index

All items are at the crate root. `plate` is a `Plate` made with `Plate::new(e, h, nu)`; `edge` is
`Edge::SimplySupported` or `Edge::Clamped`. Every function returns `Result<[T; N], Error>` with `T` = `f32` or `f64`.

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `Plate::new(e, h, nu)` | `Plate` with flexural rigidity `d = E h^3 / (12 (1 - nu^2))` (force x length) | Young's modulus `e` (force/area), thickness `h` (length), Poisson's ratio `nu` in (-1, 0.5] | Checks the inputs once. |
| `circular_uniform(plate, edge, a, q, r)` | `[w, slope, mr, mt, qr]`: deflection (length), slope dw/dr (1), radial and tangential moments per unit length, radial shear per unit length | radius `a`, pressure `q` (force/area), radius `r` of the result point | Solid circular plate, uniform load. |
| `circular_point(plate, edge, a, p, r)` | `[w, slope, mr, mt, qr]` as above | radius `a`, central force `p` (force), result radius `r` | Solid circular plate, central point load. |
| `circular_patch(plate, edge, a, q, c, r)` | `[w, slope, mr, mt, qr]` as above | radius `a`, pressure `q`, load disk radius `c`, result radius `r` | Solid circular plate, uniform load on a central disk. |
| `annular_uniform(plate, edge, a, b, q, r)` | `[w, slope, mr, mt, qr]` as above | outer radius `a`, inner radius `b`, pressure `q`, result radius `r` | Annular plate, free inner edge, uniform load. |
| `annular_inner_load(plate, edge, a, b, p, r)` | `[w, slope, mr, mt, qr]` as above | outer radius `a`, inner radius `b`, total force `p` on the inner edge, result radius `r` | Annular plate, free inner edge, line load on the inner edge. |
| `navier_uniform(plate, size, q, at, terms)` | `[w, mx, my, mxy]`: deflection, two bending moments and the twisting moment per unit length | `size = [a, b]` (lengths), pressure `q`, point `at = [x, y]`, number of terms | Navier double sine series, four simply supported edges. Partial sum. |
| `navier_patch(plate, size, q, patch, at, terms)` | `[w, mx, my, mxy]` as above | `size`, pressure `q`, `patch = [xi, eta, u, v]` (centre and sides, lengths), `at`, `terms` | Navier series, uniform load on a rectangle. |
| `navier_point(plate, size, p, load, at, terms)` | `[w, mx, my, mxy]` as above | `size`, force `p`, `load = [xi, eta]`, `at`, `terms` | Navier series, point load. |
| `levy_simply_supported(plate, size, q, at, terms)` | `[w, mx, my, mxy]` as above | `size = [a, b]`, pressure `q`, `at = [x, y]` with `y` from -b/2 to b/2, `terms` | Levy single series, uniform load, all edges simply supported. |
| `levy_clamped(plate, size, q, at, terms)` | `[w, mx, my, mxy]` as above | as `levy_simply_supported` | Levy single series, edges `y = +-b/2` clamped. |
| `sphere_pressure(p, radius)` | `[n, n]`: membrane force per unit length, both directions | pressure `p`, radius | Sphere under internal pressure. |
| `cylinder_pressure(p, radius)` | `[axial, hoop]` force per unit length | pressure `p`, radius | Closed cylinder under internal pressure. |
| `cone_pressure(p, alpha, r0)` | `[meridian, hoop]` force per unit length | pressure `p`, apex half angle `alpha` (rad), parallel circle radius `r0` | Cone under internal pressure. |
| `ellipsoid_pressure(p, a, b, phi)` | `[meridian, hoop]` force per unit length | pressure `p`, equator semi-axis `a`, polar semi-axis `b`, normal angle `phi` (rad) | Ellipsoid of revolution under internal pressure. |
| `torus_pressure(p, a, r0, phi)` | `[meridian, hoop]` force per unit length | pressure `p`, tube radius `a`, centre distance `r0` > `a`, normal angle `phi` (rad) | Torus under internal pressure. |
| `spherical_dome_weight(g, radius, phi)` | `[meridian, hoop]` force per unit length | weight per unit area `g`, radius, polar angle `phi` (rad) | Spherical dome under its own weight. |
| `spherical_dome_snow(s, radius, phi)` | `[meridian, hoop]` force per unit length | snow load `s` per unit plan area, radius, polar angle `phi` (rad) | Spherical dome under snow. |
| `conical_roof_weight(g, alpha, s)` | `[meridian, hoop]` force per unit length | weight per unit area `g`, half angle `alpha` (rad), slant distance `s` | Conical roof under its own weight. |
| `cylinder_edge(plate, radius, loads, x)` | `[w, slope, mx, qx]`: radial deflection, slope, axial bending moment and shear per unit length | cylinder `radius`, `loads = [m0, q0]` edge moment and shear, distance `x` from the loaded edge | Long thin cylinder, edge loads. |

The types `Float` (the trait of `f32` and `f64`), `Error`, `Plate`, `Edge` and the constant `VERSION` are also at the root.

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
The crate makes no other accuracy claim. It is a calculation library, not a design tool.

## Citations

The methods are those of Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*. The book was not read
for this crate (`read: none`); every formula is written from the mathematics in `spec/*.yaml`. See `PROVENANCE.md`
and `NOTICE`.

Licence: MIT OR Apache-2.0.
