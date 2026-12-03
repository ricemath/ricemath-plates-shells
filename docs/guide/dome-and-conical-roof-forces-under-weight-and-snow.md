# Compute dome and conical roof forces under weight and snow

Compute spherical dome and conical roof membrane forces in N/m under self-weight (dead load) or snow load. The results are meridional and hoop (circumferential) stress resultants, with tension positive and compression negative. The crown or apex is at the top; the dome has no hole.

## Compute spherical dome forces under weight and snow

```rust
use ricemath_plates_shells::{spherical_dome_snow, spherical_dome_weight};

// Loads in N/m^2, radius in m, angle from the crown in radians.
let radius = 5.0_f64;
let phi = core::f64::consts::FRAC_PI_4;
let [weight_meridian, weight_hoop] = spherical_dome_weight(2e3, radius, phi)?; // Per shell surface area.
let [snow_meridian, snow_hoop] = spherical_dome_snow(1e3, radius, phi)?; // Per horizontal projected area.
let meridian = weight_meridian + snow_meridian;
let hoop = weight_hoop + snow_hoop;
assert!(meridian < 0.0 && hoop.is_finite());
```

Each function returns `[n_meridian, n_hoop]` in force per unit length. Linear theory permits adding the results for weight and snow at the same point. Use one consistent unit system. Divide by shell thickness in m to obtain stress in N/m^2.

## Compute conical roof forces under self-weight

```rust
use ricemath_plates_shells::conical_roof_weight;

// Weight per shell area in N/m^2; half-angle from the axis in radians;
// distance from the apex along the sloping generator in m.
let [meridian, hoop] = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 5.0)?;
assert!(meridian < 0.0 && hoop < 0.0);
// The apex is accepted and carries zero resultants in this formula.
let apex = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 0.0)?;
assert!(apex.into_iter().all(|n| n == 0.0));
```

## Choose valid inputs (finite scalar values)

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| Weight `g` | force/shell area | any finite value, downward positive | `InvalidInput`: `g` |
| Snow `s` | force/horizontal area | any finite value, downward positive | `InvalidInput`: `s` |
| Sphere `radius` | length | > 0 | `InvalidInput`: `radius` |
| Weight `phi` | rad | [0, pi) from the crown | `InvalidInput`: `phi` |
| Snow `phi` | rad | [0, pi/2] from the crown | `InvalidInput`: `phi` |
| Cone `alpha` | rad | [0, pi/2), half-angle at the apex | `InvalidInput`: `alpha` |
| Cone `s` | length | >= 0 along the generator from the apex | `InvalidInput`: `s` |

The name `s` means snow intensity in `spherical_dome_snow`, but sloping distance in `conical_roof_weight`. Negative finite load intensities are accepted.

## Handle invalid inputs

Propagate errors with `?`, or inspect `Error::InvalidInput { name, reason }`. Checks report the first failing argument. The snow domain ends at the equator; weight excludes the opposite pole.

```rust
use ricemath_plates_shells::{Error, spherical_dome_snow, spherical_dome_weight};

let [meridian, hoop] = spherical_dome_snow(1e3_f64, 5.0, core::f64::consts::FRAC_PI_2)?;
assert!(meridian < 0.0 && hoop > 0.0);
let bad_snow = spherical_dome_snow(1e3_f64, 5.0, core::f64::consts::PI);
assert!(matches!(
    bad_snow,
    Err(Error::InvalidInput { name: "phi", .. })
));
let bad_weight = spherical_dome_weight(2e3_f64, 5.0, core::f64::consts::PI);
assert!(matches!(
    bad_weight,
    Err(Error::InvalidInput { name: "phi", .. })
));
```

## Interpret accuracy and avoid pitfalls

The [validation report](../validation-report.json) measures `|result - reference| / (eps * scale)` against mpmath at 60 digits. The [dome spec](../../spec/dome.yaml) defines the row scale and validation routes.

| Function | f64 worst | f32 worst |
|---|---|---|
| `spherical_dome_weight` | 1.053 | 0.9477 |
| `spherical_dome_snow` | 0.4571 | 0.5133 |
| `conical_roof_weight` | 0.9950 | 1.523 |

- Weight uses shell surface area; snow uses horizontal projected area. Do not interchange the two load intensities.
- `phi` is measured from the crown, and `alpha` is measured from the cone axis. Give radians, not degrees or the roof angle to the horizontal.
- Hoop force can change sign. Membrane theory includes no support-edge bending or buckling check.
- As weight `phi` approaches pi, or cone `alpha` approaches pi/2, a denominator approaches zero. Finite inputs alone do not ensure finite outputs, especially with `f32`.

## Related

[Pressure-vessel membrane forces](shell-membrane-forces-under-pressure.md), [long-cylinder edge bending](long-cylinder-edge-bending.md), [guide index](index.md), [all function signatures](../../README.md#function-index).
