# Membrane forces of a pressure vessel shell (sphere, cylinder, cone, ellipsoid, torus)

Use `sphere_pressure`, `cylinder_pressure`, `cone_pressure`, `ellipsoid_pressure` and `torus_pressure` to get the membrane forces per unit length (meridian and hoop, also called axial and circumferential) of a thin shell of revolution under internal pressure, from membrane theory (pressure vessel stress, thin-wall formulas).

## Compute the membrane forces of a closed cylinder

```rust
use ricemath_plates_shells::cylinder_pressure;

// Internal pressure 1e6 N/m^2, radius 0.5 m.
let [axial, hoop] = cylinder_pressure(1.0e6_f64, 0.5)?;
println!("axial = {axial} N/m, hoop = {hoop} N/m");
```

The axial force is `p R / 2` and the hoop force is `p R`. Divide a force per unit length by the wall thickness to get a stress.

## Compute the membrane force of a sphere

```rust
use ricemath_plates_shells::sphere_pressure;

let [n, n_again] = sphere_pressure(1.0e6_f64, 0.5)?;
println!("N = {n} = {n_again} N/m");
```

Both forces equal `p R / 2`. The cone, ellipsoid and torus functions follow the same pattern; see the signatures in the function index of the [README](../../README.md).

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `p` (pressure) | force/area | finite | `InvalidInput` named `p` |
| `radius`, `a`, `b`, `r0` | length | > 0 | `InvalidInput` |
| cone half angle `alpha` | rad | [0, pi/2) | `InvalidInput` |
| ellipsoid angle `phi` | rad | [0, pi] | `InvalidInput` |
| torus `r0` | length | > tube radius `a` | `InvalidInput` |

## Errors

```rust
use ricemath_plates_shells::{Error, sphere_pressure};

let bad = sphere_pressure(1.0e6_f64, -0.5);
assert!(matches!(bad, Err(Error::InvalidInput { name: "radius", .. })));
```

Inputs are checked in argument order; the first failing one is named.

## Accuracy

`docs/validation-report.json`: `sphere_pressure`, `cylinder_pressure` and `cone_pressure` have a worst difference of 0 for `f64` and below 0.83 units of rounding for `f32`; `ellipsoid_pressure` is below 1.4; `torus_pressure` is below 5.2 (`f32`).

## Pitfalls

- Membrane theory has no bending: it does not hold near edges, supports or load changes. For a cylinder edge see [Edge bending of a long cylinder](long-cylinder-edge-bending.md).
- Angles are in radians, not degrees.
- The result is a force per unit length, not a stress.
- Use one unit system for pressure and length.

## Related

[Dome and conical roof forces](dome-and-conical-roof-forces-under-weight-and-snow.md), [Circular plate](circular-plate-deflection-and-moments.md), [function index](../../README.md).
