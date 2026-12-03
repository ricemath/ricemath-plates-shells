# Compute annular plate deflection and moments

Compute thin annular plate deflection in m, bending moments in N m/m and shear in N/m for a circular plate with a hole under pressure or an inner-edge load. Kirchhoff plate theory applies. The inner edge is free; `Edge` selects the simply supported or clamped outer edge.

## Compute deflection under uniform pressure

```rust
use ricemath_plates_shells::{Edge, Plate, annular_uniform};
use std::io::Write;

// E: N/m^2; h, outer radius a, hole radius b and result radius r: m; q: N/m^2.
let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mr, mt, qr] = annular_uniform(&plate, Edge::Clamped, 0.5, 0.1, 1e4, 0.1)?;
writeln!(
    std::io::stdout(),
    "w={w} m, slope={slope}, Mr={mr}, Mt={mt} N m/m, Qr={qr} N/m"
)?;
```

Results are `[w, slope, mr, mt, qr]`: deflection, dw/dr, radial and tangential moments per unit length, radial shear per unit length. Use one consistent unit system.

## Load the inner edge

```rust
use ricemath_plates_shells::{Edge, Plate, annular_inner_load};
use std::io::Write;

let plate = Plate::new(210e9_f64, 0.01, 0.3)?; // E: N/m^2; h: m; nu: 1.
// Total inner-edge force P = 1e3 N; a = 0.5 m, b = 0.1 m, result at r = 0.3 m.
let result = annular_inner_load(&plate, Edge::SimplySupported, 0.5, 0.1, 1e3, 0.3)?;
writeln!(
    std::io::stdout(),
    "[w (m), slope (1), Mr, Mt (N m/m), Qr (N/m)] = {result:?}"
)?;
```

## Choose valid inputs

All scalar inputs must be finite.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `e`, `h` | force/area, length | both > 0; computed rigidity `d` finite and > 0 | `InvalidInput`: `e` or `h` |
| `nu` | 1 | (-1, 0.5] | `InvalidInput`: `nu` |
| `a` | length | > 0 | `InvalidInput`: `a` |
| `b` | length | (0, a) | `InvalidInput`: `b` |
| `q`, `p` | force/area, total force | any finite value | `InvalidInput`: `q` or `p` |
| `r` | length | [b, a] | `InvalidInput`: `r` |

## Handle invalid inputs

Propagate errors with `?`, or inspect `Error::InvalidInput { name, reason }` and correct the named input. The first failing argument is reported.

```rust
use ricemath_plates_shells::{Edge, Error, Plate, annular_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let bad = annular_uniform(&plate, Edge::Clamped, 0.5, 0.6, 1e4, 0.5);
assert!(matches!(bad, Err(Error::InvalidInput { name: "b", .. })));
```

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) measures `|result - reference| / (eps * scale)` against mpmath at 60 digits. The [spec](../../spec/annular.yaml) defines the row scale. Maxima over both outer-edge conditions:

| Function | f64 worst | f32 worst |
|---|---|---|
| `annular_uniform` | 7.310 | 2.410 |
| `annular_inner_load` | 1.948 | 1.897 |

- `b = 0` is excluded. Use `circular_uniform` for a solid plate.
- `annular_inner_load` takes total force, not force per unit circumference.
- Thin rings (`b / a = 0.99`) and small holes (`b / a = 0.01`) are fixture cases in [PLAN](../../PLAN.md). They do not establish bounds for every hole size.
- Check finite intermediate values when choosing scales, especially with `f32`; keep length and pressure units consistent.

## Related

[Circular plate](circular-plate-deflection-and-moments.md), [Navier and Levy plates](rectangular-plate-navier-and-levy-series.md), [all function signatures](../../README.md#function-index).
