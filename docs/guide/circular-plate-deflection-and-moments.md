# Compute circular plate deflection and moments

Compute thin circular plate deflection in m, bending moments in N m/m and shear in N/m under uniform, central point or disk pressure loads with Kirchhoff plate theory. The outer edge is simply supported or clamped. Use one consistent unit system.

## Compute deflection under uniform pressure

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};
use std::io::Write;

// E in N/m^2, h and radius in m, nu dimensionless; pressure in N/m^2.
let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mr, mt, qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
writeln!(
    std::io::stdout(),
    "w={w} m, slope={slope}, Mr={mr}, Mt={mt} N m/m, Qr={qr} N/m"
)?;
```

The result is `[w, slope, mr, mt, qr]`: deflection, dw/dr, radial and tangential moments per unit length, radial shear per unit length. Positive deflection follows a positive load.

## Apply a central point force or disk pressure

```rust
use ricemath_plates_shells::{Edge, Plate, circular_patch, circular_point};
use std::io::Write;

let plate = Plate::new(210e9_f64, 0.01, 0.3)?; // E: N/m^2; h: m; nu: 1.
let point = circular_point(&plate, Edge::SimplySupported, 0.5, 1e3, 0.1)?; // a: m; P: N; r: m.
let patch = circular_patch(&plate, Edge::SimplySupported, 0.5, 1e4, 0.2, 0.0)?; // a, c, r: m; q: N/m^2.
writeln!(
    std::io::stdout(),
    "[w (m), slope (1), Mr, Mt (N m/m), Qr (N/m)]: point={point:?}, patch={patch:?}"
)?;
```

## Choose valid inputs

All scalar inputs must be finite. `edge` selects the outer support.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `e`, `h` | force/area, length | both > 0; computed rigidity `d` finite and > 0 | `InvalidInput`: `e` or `h` |
| `nu` | 1 | (-1, 0.5] | `InvalidInput`: `nu` |
| `a` | length | > 0 | `InvalidInput`: `a` |
| `q`, `p` | force/area, force | any finite value | `InvalidInput`: `q` or `p` |
| `c` | length | (0, a] | `InvalidInput`: `c` |
| `r` | length | uniform/patch: [0, a]; point: (0, a] | `InvalidInput`: `r` |

## Handle invalid inputs

Propagate errors with `?` in a function returning `Result`, or inspect `Error::InvalidInput { name, reason }` and correct that input. Checks name the first failing argument.

```rust
use ricemath_plates_shells::{Edge, Error, Plate, circular_point};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let bad = circular_point(&plate, Edge::Clamped, 0.5, 1e3, 0.0);
assert!(matches!(bad, Err(Error::InvalidInput { name: "r", .. })));
```

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) measures `|result - reference| / (eps * scale)`, with the row scale from the [spec](../../spec/circular.yaml) and [load spec](../../spec/circular_load.yaml). References use mpmath at 60 digits. Maxima over both edge conditions:

| Function | f64 worst | f32 worst |
|---|---|---|
| `circular_uniform` | 2.132 | 2.077 |
| `circular_point` | 1.587 | 1.546 |
| `circular_patch` | 1.626 | 1.709 |

- Keep `a^2` and `q a^4 / D` finite in the chosen type; finite inputs alone do not prevent overflow. Check scales before using `f32`.
- Do not mix mm with pressure in N/m^2. `p` is total force; `q` is pressure.
- The point-load centre is excluded because moments and shear are singular. A disk load accepts `r = 0`; `c = a` gives uniform loading.

## Related

[Annular plate](annular-plate-deflection-and-moments.md), [Navier and Levy plates](rectangular-plate-navier-and-levy-series.md), [all function signatures](../../README.md#function-index).
