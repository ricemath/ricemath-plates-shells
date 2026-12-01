# ricemath-plates-shells

Thin plates and shells in Rust for `f32` and `f64`: the solid circular plate under a uniform load, a
central point load and a central patch load; the annular plate with a free inner edge; the Navier double
series (uniform, patch and point loads) and the Levy single series (uniform load) of rectangular plates;
the membrane forces of a sphere, cylinder, cone, ellipsoid and torus under pressure and of a spherical dome
and a conical roof under their weight and snow; and the bending of a long cylinder under edge loads. No
allocation, `no_std`, no unsafe code, results bit-identical on every platform (all transcendental math
through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (`Float`, `Error`, `Plate`, `Edge`), the solid circular plate
under a uniform load `circular_uniform`, the oracle fixtures of every planned item and the gate. The
SkyBuild factory writes the other items row by row (`PLAN.md`). Nothing is on crates.io; the crate has
`publish = false`.

Every function is checked against an mpmath oracle at 60 digits with a second, independent mpmath route
(for example the biharmonic general solution with numerical constants and derivatives, or the equilibrium
of a shell cap by quadrature), with bounds of a few units of rounding measured with a float mirror of the
stated method.

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

// Steel plate: E = 210 GPa, h = 10 mm, nu = 0.3; radius 0.5 m; pressure 10 kPa; at the centre.
let p = Plate::new(210e9_f64, 0.01, 0.3).unwrap();
let [w, slope, mr, mt, qr] = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.0).unwrap();
// w: deflection, slope: dw/dr, mr and mt: bending moments per unit length, qr: shear per unit length.
```

The crate is unit-neutral: the caller gives every value in one consistent unit system; angles are in
radians. The series functions take the number of terms from the caller and give that partial sum.

This crate is a calculation library of pure mechanics, not a design tool. It holds no design code factor,
clause or table; check every result that a design depends on.

## Functions

The release row fills this table (item, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
