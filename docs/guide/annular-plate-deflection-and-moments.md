# Annular plate (plate with a hole) deflection and moments

Use `annular_uniform` and `annular_inner_load` to get the deflection, slope, bending moments and shear of a thin annular plate (circular plate with a central hole, free inner edge) under uniform pressure or a line load on the inner edge. The outer edge is simply supported or clamped.

## Compute the deflection of a clamped plate with a hole under uniform pressure

```rust
use ricemath_plates_shells::{Edge, Plate, annular_uniform};

// E = 210e9 N/m^2, h = 0.01 m, nu = 0.3. Outer radius 0.5 m, hole radius 0.1 m, pressure 1e4 N/m^2.
let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mr, mt, qr] = annular_uniform(&plate, Edge::Clamped, 0.5, 0.1, 1e4, 0.1)?;
println!("w = {w} m, slope = {slope}, Mr = {mr}, Mt = {mt}, Qr = {qr}");
```

The result is `[w, slope, mr, mt, qr]`, as for the solid plate.

## Load the inner edge

```rust
use ricemath_plates_shells::{Edge, Plate, annular_inner_load};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
// Total force 1e3 N on the inner edge, result at r = 0.3 m.
let res = annular_inner_load(&plate, Edge::SimplySupported, 0.5, 0.1, 1.0e3, 0.3)?;
println!("{:?}", res);
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `plate` | see `Plate::new` | `e`, `h` > 0; `nu` in (-1, 0.5] | `InvalidInput` named `e`, `h` or `nu` |
| `a` (outer radius) | length | finite, > 0 | `InvalidInput` named `a` |
| `b` (inner radius) | length | in (0, a) | `InvalidInput` named `b` |
| `q` or `p` | force/area, or total force | finite | `InvalidInput` |
| `r` (result radius) | length | in [b, a] | `InvalidInput` named `r` |

## Errors

All failures are `Err(Error::InvalidInput { name, reason })`; the first failing input in argument order is named.

```rust
use ricemath_plates_shells::{Edge, Error, Plate, annular_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let bad = annular_uniform(&plate, Edge::Clamped, 0.5, 0.6, 1e4, 0.5);
assert!(matches!(bad, Err(Error::InvalidInput { name: "b", .. })));
```

## Accuracy

`docs/validation-report.json`: the worst difference to mpmath (60 digits) is below 7.4 units of rounding (`annular_uniform`, simply supported, `f64`); the other annular cases are below 2.5. It is a calculation library, not a design tool.

## Pitfalls

- `b` must be smaller than `a`; a hole of zero radius is a solid plate, use `circular_uniform`.
- `r` outside [b, a] is an error, not an extrapolation.
- `annular_inner_load` takes the total force `p`, not a force per unit length.
- Keep one unit system for all values.

## Related

[Circular plate](circular-plate-deflection-and-moments.md), [Rectangular plate](rectangular-plate-navier-and-levy-series.md), [function index](../../README.md).
