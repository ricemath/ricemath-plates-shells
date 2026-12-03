# Rectangular plate deflection and moments with the Navier and Levy series

Use `navier_uniform`, `navier_patch`, `navier_point`, `levy_simply_supported` and `levy_clamped` to get the deflection, bending moments and twisting moment of a thin rectangular plate. The Navier double sine series covers four simply supported edges. The Levy single series covers two opposite simply supported edges and two simply supported or clamped edges at y = +-b/2.

## Compute the centre deflection of a simply supported rectangular plate

```rust
use ricemath_plates_shells::{Plate, navier_uniform};

// E = 210e9 N/m^2, h = 0.01 m, nu = 0.3. Plate 1 m x 1 m, pressure 1e4 N/m^2, centre, 25 terms.
let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, mx, my, mxy] = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 25)?;
println!("w = {w} m, Mx = {mx}, My = {my}, Mxy = {mxy} N m/m");
```

## Use the Levy series (edges at y = +-b/2 clamped)

```rust
use ricemath_plates_shells::{Plate, levy_clamped, levy_simply_supported};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
// Same plate; y runs from -b/2 to b/2, so the centre is (0.5, 0.0).
let ss = levy_simply_supported(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
let cl = levy_clamped(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
println!("ss w = {}, clamped w = {}", ss[0], cl[0]);
```

`navier_patch` takes `patch = [xi, eta, u, v]` (centre and sides). `navier_point` takes `load = [xi, eta]`.

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `size = [a, b]` | length | both > 0 | `InvalidInput` |
| `q`, `p` | force/area, force | finite | `InvalidInput` |
| `at` (Navier) | length | x in [0, a], y in [0, b] | `InvalidInput` |
| `at` (Levy) | length | x in [0, a], y in [-b/2, b/2] | `InvalidInput` |
| patch or load point | length | inside the plate | `InvalidInput` |
| `terms` | count | >= 1 | `InvalidInput` named `terms` |

## Errors

All failures are `Err(Error::InvalidInput { name, reason })`.

```rust
use ricemath_plates_shells::{Error, Plate, navier_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let bad = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 0);
assert!(matches!(bad, Err(Error::InvalidInput { name: "terms", .. })));
```

## Accuracy

The functions return the partial sum of the series with the `terms` you give; the validation compares with the same partial sum, not with the infinite series. `docs/validation-report.json`: worst difference below 4.6 units of rounding for `navier_uniform`, below 3.2 for `navier_patch` and `navier_point` (the Navier cases also agree with numpy in `float64`), below 4.0 for the Levy functions.

## Pitfalls

- Truncation: more `terms` give a better answer for deflection; moments and shear need more terms near a point load.
- Levy `y` is measured from the plate axis, not from an edge.
- Mixed units give wrong values and no error.
- `f32` rounds to about 7 digits; use `f64` with many terms.

## Related

[Circular plate](circular-plate-deflection-and-moments.md), [Annular plate](annular-plate-deflection-and-moments.md), [function index](../../README.md).
