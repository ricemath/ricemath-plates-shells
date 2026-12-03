# Compute long-cylinder edge bending

Compute radial deflection in m, axial bending moment in N m/m and shear in N/m near the loaded end of a long thin cylindrical shell. The axisymmetric solution for an edge moment and edge shear decays along the cylinder. The result also includes the slope dw/dx.

## Compute bending at the loaded edge and along the cylinder

```rust
use ricemath_plates_shells::{Plate, cylinder_edge};

// E in N/m^2, wall thickness in m, Poisson's ratio dimensionless.
let wall = Plate::new(210e9_f64, 0.01, 0.3)?;
let radius = 1.0; // m
let loads = [100.0, -200.0]; // Moment in N m/m, shear in N/m of circumference.
let [w, slope, mx, qx] = cylinder_edge(&wall, radius, loads, 0.0)?;
assert!(w.is_finite() && slope.is_finite());
let [m0, q0] = loads;
assert!((mx - m0).abs() < 1e-10 && (qx - q0).abs() < 1e-10);
// x is axial distance in m from that same loaded edge.
let inside = cylinder_edge(&wall, radius, loads, 0.5)?;
assert!(inside.into_iter().all(f64::is_finite));
```

Results are `[w, slope, mx, qx]`: radial deflection, dw/dx, axial bending moment per unit circumference length and shear force per unit circumference length. Use one consistent unit system. `Plate` describes the shell wall material and thickness.

The signs follow `Mx = -D w''` and `Qx = -D w'''`. At `x = 0`, `mx = m0` and `qx = q0`. Away from the edge the solution contains `exp(-beta x)` times sine and cosine, with `beta^4 = 3 (1 - nu^2) / (radius^2 h^2)`. It can oscillate as its envelope decays.

## Choose valid inputs (finite scalar values)

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `e`, `h` in `Plate::new` | force/area, length | both > 0; rigidity `d` finite and > 0 | `InvalidInput`: `e` or `h` |
| `nu` in `Plate::new` | 1 | (-1, 0.5] | `InvalidInput`: `nu` |
| `radius` | length | > 0 | `InvalidInput`: `radius` |
| `loads[0] = m0` | moment/length | any finite value | `InvalidInput`: `m0` |
| `loads[1] = q0` | force/length | any finite value | `InvalidInput`: `q0` |
| `x` | length | >= 0 from the loaded edge | `InvalidInput`: `x` |

## Handle invalid inputs

Propagate errors with `?`, or inspect `Error::InvalidInput { name, reason }`. The function checks `radius`, `m0`, `q0`, then `x`.

```rust
use ricemath_plates_shells::{Error, Plate, cylinder_edge};

let wall = Plate::new(210e9_f64, 0.01, 0.3)?;
let bad_distance = cylinder_edge(&wall, 1.0, [100.0, -200.0], -0.5);
assert!(matches!(
    bad_distance,
    Err(Error::InvalidInput { name: "x", .. })
));
let bad_load = cylinder_edge(&wall, 1.0, [f64::NAN, -200.0], 0.0);
assert!(matches!(
    bad_load,
    Err(Error::InvalidInput { name: "m0", .. })
));
```

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) measures `|result - reference| / (eps * scale)` against mpmath at 60 digits. The [cylinder-edge spec](../../spec/cylinder_edge.yaml) defines the row scale and validation routes.

| Function | f64 worst | f32 worst |
|---|---|---|
| `cylinder_edge` | 80.20 | 58.97 |

- Measure `x` from the loaded end. The solution assumes a long cylinder; it does not impose a second end condition or model a shell junction.
- Supply moment and shear per unit circumference length, not totals around the edge.
- This function gives edge bending. Use `cylinder_pressure` for the membrane forces of a closed cylinder under internal pressure.
- Finite inputs do not prevent intermediate overflow or underflow. Check scales in the chosen units, especially with `f32`.

## Related

[Pressure-vessel membrane forces](shell-membrane-forces-under-pressure.md), [dome and roof loads](dome-and-conical-roof-forces-under-weight-and-snow.md), [guide index](index.md), [all function signatures](../../README.md#function-index).
