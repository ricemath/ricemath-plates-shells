# Circular plate deflection and moments (uniform, point and patch load)

Use `circular_uniform`, `circular_point` and `circular_patch` to get the deflection, slope, radial and tangential bending moments and radial shear of a thin solid circular plate (Kirchhoff plate theory, Timoshenko and Woinowsky-Krieger) with a simply supported or clamped edge.

## Compute the deflection of a clamped circular plate under uniform pressure

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

// Steel plate: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3. Radius 0.5 m, pressure 1e4 N/m^2.
let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mr, mt, qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
println!("w = {w} m, slope = {slope}, Mr = {mr}, Mt = {mt} N m/m, Qr = {qr} N/m");
```

The result is `[w, slope, mr, mt, qr]`: deflection, slope dw/dr, radial and tangential moment per unit length, radial shear per unit length.

## Add a point load or a patch load

```rust
use ricemath_plates_shells::{Edge, Plate, circular_patch, circular_point};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
// Central force 1e3 N, result at r = 0.1 m.
let point = circular_point(&plate, Edge::SimplySupported, 0.5, 1.0e3, 0.1)?;
// Pressure 1e4 N/m^2 on a central disk of radius 0.2 m, result at the centre.
let patch = circular_patch(&plate, Edge::SimplySupported, 0.5, 1.0e4, 0.2, 0.0)?;
println!("{:?} {:?}", point, patch);
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `e` (Young's modulus) | force/area | finite, > 0 | `Error::InvalidInput` named `e` |
| `h` (thickness) | length | finite, > 0 | `InvalidInput` named `h` |
| `nu` (Poisson's ratio) | 1 | finite, in (-1, 0.5] | `InvalidInput` named `nu` |
| `a` (radius) | length | finite, > 0 | `InvalidInput` named `a` |
| `q` (pressure) or `p` (force) | force/area or force | finite | `InvalidInput` |
| `c` (patch radius) | length | in (0, a] | `InvalidInput` named `c` |
| `r` (result radius) | length | `circular_uniform`, `circular_patch`: [0, a]; `circular_point`: (0, a] | `InvalidInput` named `r` |

The crate is unit-neutral: use one consistent unit system. `D = E h^3 / (12 (1 - nu^2))` and `a^2`, `q a^4 / D` must be finite in the type.

## Errors

Each function returns `Err(Error::InvalidInput { name, reason })` for a NaN, an infinite value or a value outside its domain. It names the first failing input in argument order and computes nothing before the checks pass.

```rust
use ricemath_plates_shells::{Error, Plate};

let bad = Plate::new(210e9_f64, 0.01, 0.6);
assert!(matches!(bad, Err(Error::InvalidInput { name: "nu", .. })));
```

## Accuracy

`docs/validation-report.json` compares against mpmath at 60 digits. The worst difference of the circular functions is below 2.2 units of rounding of the type (scaled to the row) for `f64` and `f32`, simply supported and clamped. This is a calculation library, not a design tool.

## Pitfalls

- Mixed units (mm for length, N/m^2 for pressure) give wrong values and no error.
- The point load deflection at `r = 0` is not accepted; use a small positive `r`.
- `f32` has about 7 digits; use `f64` when `q a^4 / D` is far from 1.
- The load `q` is per unit area, the point load `p` is a total force.

## Related

[Annular plate](annular-plate-deflection-and-moments.md), [Rectangular plate](rectangular-plate-navier-and-levy-series.md), [Cylinder edge bending](long-cylinder-edge-bending.md), [function index](../../README.md).
