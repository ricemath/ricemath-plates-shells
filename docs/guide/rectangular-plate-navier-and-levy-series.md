# Compute rectangular plate deflection with Navier and Levy series

Compute thin rectangular plate deflection in m and bending and twisting moments in N m/m with the Navier double sine series or Levy single series. Navier supports uniform, rectangular patch and point loads on four simply supported edges. Levy supports uniform pressure with two opposite simply supported edges and the other two both simply supported or both clamped.

## Compute the centre deflection with Navier

```rust
use ricemath_plates_shells::{Plate, navier_uniform};
use std::io::Write;

// E: N/m^2; h: m; nu: 1; plate 1 m by 1 m; pressure 1e4 N/m^2; at its centre.
let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, mx, my, mxy] = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 25)?;
writeln!(
    std::io::stdout(),
    "w={w} m, Mx={mx}, My={my}, Mxy={mxy} N m/m"
)?;
```

The result is `[w, mx, my, mxy]`: deflection and moments per unit length. Use one consistent unit system.

## Select Levy edge conditions

```rust
use ricemath_plates_shells::{Plate, levy_clamped, levy_simply_supported};
use std::io::Write;

let plate = Plate::new(210e9_f64, 0.01, 0.3)?; // E: N/m^2; h: m; nu: 1.
// Same 1 m by 1 m plate and 1e4 N/m^2 pressure; Levy centre is (0.5 m, 0 m).
let [ss_w, ..] = levy_simply_supported(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
let [cl_w, ..] = levy_clamped(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
writeln!(
    std::io::stdout(),
    "simply supported w={ss_w} m, clamped y edges w={cl_w} m"
)?;
```

`navier_patch` takes `[xi, eta, u, v]`: patch centre and side lengths. `navier_point` takes `[xi, eta]`: load location. See the [function index](../../README.md#function-index) for signatures.

## Choose valid inputs

All scalar inputs except the integer `terms` must be finite.

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `e`, `h`, `nu` | force/area, length, 1 | e, h > 0; nu in (-1, 0.5]; rigidity finite and > 0 | `InvalidInput`: `e`, `h` or `nu` |
| `size = [a, b]` | length | both > 0 | `InvalidInput`: `size` |
| `q`, `p` | force/area, force | any finite value | `InvalidInput`: `q` or `p` |
| Navier `at`, `load` | length | [0, a] x [0, b] | `InvalidInput`: `at` or `load` |
| Levy `at` | length | [0, a] x [-b/2, b/2] | `InvalidInput`: `at` |
| `patch` | length | u, v > 0; xi ± u/2 in [0, a], eta ± v/2 in [0, b] | `InvalidInput`: `patch` |
| `terms` | count | u32 >= 1 | `InvalidInput`: `terms` |

## Handle invalid inputs

Use `?` to propagate errors, or inspect `Error::InvalidInput { name, reason }` and correct the named input.

```rust
use ricemath_plates_shells::{Error, Plate, navier_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let bad = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 0);
assert!(matches!(
    bad,
    Err(Error::InvalidInput { name: "terms", .. })
));
```

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) measures `|result - reference| / (eps * scale)` against the same partial sum at 60 digits. Row scales are defined in the [Navier spec](../../spec/navier.yaml) and [Levy spec](../../spec/levy.yaml).

| Function | f64 worst | f32 worst |
|---|---|---|
| `navier_uniform`, `navier_patch`, `navier_point` | 4.517, 0.6566, 1.569 | 4.242, 0.8197, 3.157 |
| `levy_simply_supported`, `levy_clamped` | 3.840, 2.943 | 3.691, 3.965 |

- `terms` is the largest harmonic index, not a convergence tolerance. The report does not measure infinite-series truncation error. Navier moments converge slowly; compare partial sums as you increase `terms`.
- Levy uses y from the centreline; Navier uses y from an edge. Levy keeps x edges simply supported even with `levy_clamped`.
- Check intermediate scales for overflow with `f32`; mixed length and pressure units give incorrect results without an input error.

## Related

[Circular plate](circular-plate-deflection-and-moments.md), [Annular plate](annular-plate-deflection-and-moments.md), [all function signatures](../../README.md#function-index).
