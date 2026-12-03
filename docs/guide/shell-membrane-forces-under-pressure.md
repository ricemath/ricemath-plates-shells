# Compute shell membrane forces under internal pressure

Compute thin pressure-vessel shell membrane forces in N/m, meridional (axial) and hoop (circumferential), for a sphere, closed cylinder, cone, ellipsoid or torus under internal pressure. These are membrane stress resultants, with tension positive. Use one consistent unit system; angles are in radians.

## Compute closed-cylinder axial and hoop forces

```rust
use ricemath_plates_shells::cylinder_pressure;
use std::io::Write;

// Internal pressure in N/m^2 and radius in m.
let [axial, hoop] = cylinder_pressure(1e6_f64, 0.5)?;
writeln!(std::io::stdout(), "axial={axial} N/m, hoop={hoop} N/m")?;
```

The axial force is `p R / 2` and the hoop force is `p R`. Divide each force per unit length by wall thickness to get stress in N/m^2 when thickness is in m.

## Compute sphere membrane forces

```rust
use ricemath_plates_shells::sphere_pressure;
use std::io::Write;

// Internal pressure 1e6 N/m^2, radius 0.5 m.
let [meridian, hoop] = sphere_pressure(1e6_f64, 0.5)?;
writeln!(
    std::io::stdout(),
    "meridian={meridian} N/m, hoop={hoop} N/m"
)?;
```

Both sphere forces equal `p R / 2`. `cone_pressure`, `ellipsoid_pressure` and `torus_pressure` return `[n_meridian, n_hoop]` too. See their [signatures](../../README.md#function-index).

## Choose valid inputs

All scalar inputs must be finite.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `p` | force/area | any finite value | `InvalidInput`: `p` |
| sphere/cylinder `radius` | length | > 0 | `InvalidInput`: `radius` |
| cone `alpha`, `r0` | rad, length | alpha in [0, pi/2); parallel-circle radius r0 > 0 | `InvalidInput`: `alpha` or `r0` |
| ellipsoid `a`, `b` | length | equatorial and polar semi-axes > 0 | `InvalidInput`: `a` or `b` |
| ellipsoid `phi` | rad | normal angle from revolution axis in [0, pi] | `InvalidInput`: `phi` |
| torus `a`, `r0` | length | tube radius a > 0; tube-centre distance r0 > a | `InvalidInput`: `a` or `r0` |
| torus `phi` | rad | any finite normal angle from revolution axis | `InvalidInput`: `phi` |

## Handle invalid inputs

Propagate errors with `?`, or inspect `Error::InvalidInput { name, reason }` and correct the named input. Checks report the first failing argument.

```rust
use ricemath_plates_shells::{Error, sphere_pressure};

let bad = sphere_pressure(1e6_f64, -0.5);
assert!(matches!(
    bad,
    Err(Error::InvalidInput { name: "radius", .. })
));
```

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) measures `|result - reference| / (eps * scale)` against mpmath at 60 digits; the [spec](../../spec/membrane.yaml) defines the scale.

| Function | f64 worst | f32 worst |
|---|---|---|
| `sphere_pressure`, `cylinder_pressure` | 0, 0 | 0.2416, 0.2416 |
| `cone_pressure` | 0 | 0.8292 |
| `ellipsoid_pressure` | 1.311 | 1.311 |
| `torus_pressure` | 2.365 | 5.125 |

- Results are forces per unit length, not stresses. The cylinder assumes closed ends. Membrane theory includes no bending or edge effects.
- Near pi/2, a cone's cos(alpha) denominator becomes small. For a torus with r0 close to a, the inner-side denominator becomes small. Finite inputs do not ensure finite results, especially with `f32`.
- Ellipsoid hoop force can change sign; the fixtures include the zero crossing. Do not assume both components are tensile for positive pressure.

## Related

[Circular plate](circular-plate-deflection-and-moments.md), [Navier and Levy plates](rectangular-plate-navier-and-levy-series.md), [all shell and dome functions](../../README.md#function-index).
