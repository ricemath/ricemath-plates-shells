# ricemath-plates-shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

The plate functions use Kirchhoff thin-plate theory. This theory assumes small movement, a linear elastic material, and the same material properties in each direction.
Shell pressure and dome functions use membrane theory: forces act along the skin without bending.
`cylinder_edge` adds bending near the end of a long cylinder.
This library does pure mechanics. It is not a design tool.

## Install

```sh
cargo add ricemath-plates-shells
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-plates-shells = "0.1"
```

For `no_std`, use `ricemath-plates-shells = { version = "0.1", default-features = false }`.
The package name is `ricemath-plates-shells`. The library name is `ricemath_plates_shells`.

Requires Rust 1.85 or later (edition 2024). The crate works with `std` and with `no_std` targets.
It has no operating-system calls. Targets include native systems, WebAssembly and embedded systems.
The library allocates no memory and forbids unsafe code.
Its only dependency is `libm`, for functions such as sine and square root.
These functions give the same result bits on every platform.
Import the items you need, for example `use ricemath_plates_shells::{Edge, Plate, circular_uniform};`.

## Quick start

Calculate the centre deflection of a clamped steel plate under uniform pressure.
A clamped rim cannot move or turn. Uniform pressure is the same at every point.
Use newtons (N) and metres (m) in these examples.
Pressure is in N/m². A bending moment per unit length is in N m/m.
Angles are in radians.

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // E = 210e9 N/m²; thickness = 0.01 m; Poisson's ratio = 0.3.
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, slope, mr, mt, qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
    assert!(w > 0.0 && w < 1e-3);
    println!("w={w:.9} m, slope={slope:.3}, Mr={mr:.3}, Mt={mt:.3} N m/m, Qr={qr:.3} N/m");
    Ok(())
}
```

```output
w=0.000507812 m, slope=-0.000, Mr=203.125, Mt=203.125 N m/m, Qr=-0.000 N/m
```

A bad input gives an error. This complete program shows how to read it.

```rust
use ricemath_plates_shells::{Error, Plate};

fn main() {
    let bad = Plate::new(-1.0_f64, 0.01, 0.3);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "e", .. })));
    if let Err(error) = bad {
        println!("{error}");
    }
}
```

```output
invalid input e: must be finite and greater than 0
```

<a id="function-index"></a>

## Functions

Choose by task:

[Guide index: Which function do I need?](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/index.md)

- [Circular plate deflection and moments (uniform, point and patch load)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/circular-plate-deflection-and-moments.md)
- [Annular plate (plate with a hole) deflection and moments](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/annular-plate-deflection-and-moments.md)
- [Rectangular plate deflection and moments with the Navier and Levy series](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/rectangular-plate-navier-and-levy-series.md)
- [Membrane forces of a pressure vessel shell (sphere, cylinder, cone, ellipsoid, torus)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/shell-membrane-forces-under-pressure.md)
- [Dome and conical roof forces under dead load and snow](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/dome-and-conical-roof-forces-under-weight-and-snow.md)
- [Edge bending of a long cylinder](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/long-cylinder-edge-bending.md)

All items are at the crate root. `T: Float` means `T` is `f32` or `f64`.
Each function returns `Result`: `Ok` holds the result, and `Err` holds an error.
The index gives input ranges and measured rounding errors. See [Accuracy](#accuracy) for the scale.

| Item | What it gives | Stated range | Largest scaled rounding error f64 | Largest scaled rounding error f32 |
|---|---|---|---|---|
| [`Plate::new(e, h, nu)`](#platenew) | `Plate` with flexural rigidity `d = E h^3 / (12 (1 - nu^2))` | `e`, `h` > 0; `nu` in (-1, 0.5]; `d` finite | 0.852 | 0.856 |
| [`circular_uniform(plate, edge, a, q, r)`](#circular_uniform) | `[w, slope, mr, mt, qr]` of a solid circular plate, uniform load | `a` > 0; `r` in [0, a] | 2.132 | 2.077 |
| [`circular_point(plate, edge, a, p, r)`](#circular_point) | `[w, slope, mr, mt, qr]`, central point load | `a` > 0; `r` in (0, a] | 1.587 | 1.546 |
| [`circular_patch(plate, edge, a, q, c, r)`](#circular_patch) | `[w, slope, mr, mt, qr]`, uniform load on a central disk | `a` > 0; `c` in (0, a]; `r` in [0, a] | 1.626 | 1.709 |
| [`annular_uniform(plate, edge, a, b, q, r)`](#annular_uniform) | `[w, slope, mr, mt, qr]` of an annular plate, free inner edge, uniform load | `a` > 0; `b` in (0, a); `r` in [b, a] | 7.310 | 2.410 |
| [`annular_inner_load(plate, edge, a, b, p, r)`](#annular_inner_load) | `[w, slope, mr, mt, qr]`, line load on the free inner edge | `a` > 0; `b` in (0, a); `r` in [b, a] | 1.948 | 1.897 |
| [`navier_uniform(plate, size, q, at, terms)`](#navier_uniform) | `[w, mx, my, mxy]`, Navier double series (partial sum), uniform load | `a`, `b` > 0; `at` in the plate; `terms` >= 1 | 4.517 | 4.242 |
| [`navier_patch(plate, size, q, patch, at, terms)`](#navier_patch) | `[w, mx, my, mxy]`, Navier series, uniform load on a rectangle | as above; the patch inside the plate | 0.657 | 0.820 |
| [`navier_point(plate, size, p, load, at, terms)`](#navier_point) | `[w, mx, my, mxy]`, Navier series, point load | as above; the load point inside the plate | 1.569 | 3.157 |
| [`levy_simply_supported(plate, size, q, at, terms)`](#levy_simply_supported) | `[w, mx, my, mxy]`, Levy single series, all edges simply supported | `a`, `b` > 0; `x` in [0, a]; `y` in [-b/2, b/2]; `terms` >= 1 | 3.840 | 3.691 |
| [`levy_clamped(plate, size, q, at, terms)`](#levy_clamped) | `[w, mx, my, mxy]`, Levy series, edges `y = +-b/2` clamped | as `levy_simply_supported` | 2.943 | 3.965 |
| [`sphere_pressure(p, radius)`](#sphere_pressure) | `[n, n]` membrane forces of a sphere | `radius` > 0 | 0 | 0.242 |
| [`cylinder_pressure(p, radius)`](#cylinder_pressure) | `[axial, hoop]` forces of a closed cylinder | `radius` > 0 | 0 | 0.242 |
| [`cone_pressure(p, alpha, r0)`](#cone_pressure) | `[meridian, hoop]` forces of a cone | `alpha` in [0, pi/2); `r0` > 0 | 0 | 0.829 |
| [`ellipsoid_pressure(p, a, b, phi)`](#ellipsoid_pressure) | `[meridian, hoop]` forces of an ellipsoid of revolution | `a`, `b` > 0; `phi` in [0, pi] | 1.311 | 1.311 |
| [`torus_pressure(p, a, r0, phi)`](#torus_pressure) | `[meridian, hoop]` forces of a torus | `a`, `r0` > 0; `r0` > `a` | 2.365 | 5.125 |
| [`spherical_dome_weight(g, radius, phi)`](#spherical_dome_weight) | `[meridian, hoop]` forces of a spherical dome under its weight | `radius` > 0; `phi` in [0, pi) | 1.053 | 0.948 |
| [`spherical_dome_snow(s, radius, phi)`](#spherical_dome_snow) | `[meridian, hoop]` forces of a spherical dome under snow | `radius` > 0; `phi` in [0, pi/2] | 0.457 | 0.513 |
| [`conical_roof_weight(g, alpha, s)`](#conical_roof_weight) | `[meridian, hoop]` forces of a conical roof under its weight | `alpha` in [0, pi/2); `s` >= 0 | 0.995 | 1.523 |
| [`cylinder_edge(plate, radius, loads, x)`](#cylinder_edge) | `[w, slope, mx, qx]` of a long thin cylinder under edge loads | `radius` > 0; `x` >= 0 | 80.2 | 58.97 |

The series return a partial sum. You choose the highest term index with `terms`, which must be at least 1.
Navier sums indices from 1 through `terms` in both directions. Uniform pressure has only odd indices.
Levy sums odd indices through `terms` in one direction.
There is no automatic stopping rule. Moments can need more terms than deflection.
The two series need not give equal finite partial sums.

Units in the tables below use N and m. You can use any consistent system.
A finite number is neither infinity nor NaN (not a number).
The intervals `[a, b]`, `(a, b)` and `(a, b]` include both ends, neither end, and only the right end, respectively.
`pi` is `core::f64::consts::PI` (or the `f32` constant).

<details>
<summary>Words to know</summary>

- **Plate:** a thin flat slab. Its thickness is small when you compare it with its width.
- **Shell:** a thin curved skin, such as a dome, a cone, a pipe or a tank.
- **Load:** a force that pushes on the part. A pressure is a load that spreads over an area. A point force pushes on one spot.
- **Pressure:** force on each unit of area, for example newtons on each square metre.
- **Deflection:** how far a point of the plate moves out of its flat plane.
- **Slope:** how steeply the plate surface tilts at a point.
- **Bending moment:** the turning effort inside a plate, for each unit of length. It makes the plate curve.
- **Shear force:** the effort inside a plate that tries to cut it across, for each unit of length.
- **Membrane force:** a pull or push that acts along the skin of a thin shell. In this theory the shell does not bend.
- **Meridian force:** the membrane force along a line from the top of a shell to its base.
- **Hoop force:** the membrane force around the shell, like the pull in a barrel hoop.
- **Young's modulus:** a number for the stiffness of a material. A high number means a stiff material.
- **Poisson's ratio:** a number for how much a material gets thinner when you stretch it.
- **Flexural rigidity:** a number for how much a plate resists bending. Thicker and stiffer plates have a higher number.
- **Simply supported edge:** an edge that rests on a support. It cannot move down, but it can turn.
- **Clamped edge:** an edge that is held fixed. It can neither move nor turn.
- **Series:** a long sum of simple terms. More terms give a more exact answer. The library lets you choose how many terms.
- **Radian:** a unit for angles. A half turn is about 3.14159 radians. To change degrees to radians, multiply by 3.14159 and divide by 180.

</details>

### `Plate::new`

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**Call:**

```rust,ignore
pub fn new(e: T, h: T, nu: T) -> Result<Self, Error>
```

This is the constructor in `impl<T: Float> Plate<T>`. Here `Self` means `Plate<T>`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | N/m² | Young's modulus of the material, in a pressure unit such as pascals. It must be finite and more than 0. | Finite; > 0 |
| `h` | `T` | m | The thickness of the plate, in a length unit such as metres. It must be finite and more than 0. | Finite; > 0; rigidity must stay finite and > 0 |
| `nu` | `T` | 1 | Poisson's ratio, with no unit. It must be more than -1 and not more than 0.5. | Finite; (-1, 0.5] |

**Result:** `Ok(Plate<T>)`. The fields are:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `e` | `T` | N/m² | Young's modulus |
| `h` | `T` | m | Thickness |
| `nu` | `T` | 1 (no unit) | Poisson's ratio |
| `d` | `T` | N m | Flexural rigidity: `e h³ / (12 (1 - nu²))` |

Use `Plate::new` to construct this non-exhaustive struct. Its public fields let you read the values.
`Error` is a non-exhaustive enum. Its current variant is `InvalidInput { name, reason }`.
Both fields have type `&'static str` and no unit. `name` identifies the bad argument. `reason` explains the failure.
Use a fallback arm when you match this enum, so that later variants are accepted.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"e"` | Value is outside the limits in the input table. | Supply `e` within those limits. |
| `"h"` | Value is outside the limits in the input table. | Supply `h` within those limits. |
| `"nu"` | Value is outside the limits in the input table. | Supply `nu` within those limits. |
| `"h"` | Rigidity is zero or not finite. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate};

let result = Plate::new(210e9_f64, 0.01, 0.3)?;
println!("D={:.3} N m", result.d);
```

```output
D=19230.769 N m
```

**Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.

### `circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Call:**

```rust,ignore
pub fn circular_uniform<T: Float>(plate: &Plate<T>, edge: Edge, a: T, q: T, r: T) -> Result<[T; 5], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `edge` | `Edge` | None | How the rim is held: simply supported or clamped. | `Edge::SimplySupported` or `Edge::Clamped` |
| `a` | `T` | m | The radius of the plate, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `q` | `T` | N/m² | The pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection. | Finite; either sign |
| `r` | `T` | m | The distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`. | Finite; [0, a] |

**Result:** `Ok([T; 5])`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
The entries are `w` (m), `slope = dw/dr` (rad), `mr` (radial moment, N m/m), `mt` (tangential moment, N m/m), and `qr` (radial shear, N/m).
Positive `w` follows a positive load. `mr = -D (w'' + nu w'/r)`, `mt = -D (w'/r + nu w'')`; `qr` follows radial equilibrium.

`Edge` is a non-exhaustive enum with no fields. `SimplySupported` fixes deflection and radial moment to zero at the rim. `Clamped` fixes deflection and slope to zero.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"r"` | Value is outside the limits in the input table. | Supply `r` within those limits. |
| `"a"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, Edge, circular_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
println!("{result:.6?}");
```

```output
[0.000508, -0.000000, 203.125000, 203.125000, -0.000000]
```

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Call:**

```rust,ignore
pub fn circular_point<T: Float>(plate: &Plate<T>, edge: Edge, a: T, p: T, r: T) -> Result<[T; 5], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `edge` | `Edge` | None | How the rim is held: simply supported or clamped. | `Edge::SimplySupported` or `Edge::Clamped` |
| `a` | `T` | m | The radius of the plate, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `p` | `T` | N | The total force at the centre, in a force unit. It must be finite. | Finite; either sign |
| `r` | `T` | m | The distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`. | Finite; (0, a] |

**Result:** `Ok([T; 5])`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
The entries are `w` (m), `slope = dw/dr` (rad), `mr` (radial moment, N m/m), `mt` (tangential moment, N m/m), and `qr` (radial shear, N/m).
Positive `w` follows a positive load. `mr = -D (w'' + nu w'/r)`, `mt = -D (w'/r + nu w'')`; `qr` follows radial equilibrium.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"r"` | Value is outside the limits in the input table. | Supply `r` within those limits. |
| `"r"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, Edge, circular_point};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = circular_point(&plate, Edge::SimplySupported, 0.5, 1e3, 0.1)?;
println!("{result:.6?}");
```

```output
[0.000597, -0.000984, 166.497500, 222.201730, -1591.549431]
```

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Call:**

```rust,ignore
pub fn circular_patch<T: Float>(plate: &Plate<T>, edge: Edge, a: T, q: T, c: T, r: T) -> Result<[T; 5], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `edge` | `Edge` | None | How the rim is held: simply supported or clamped. | `Edge::SimplySupported` or `Edge::Clamped` |
| `a` | `T` | m | The radius of the plate, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `q` | `T` | N/m² | The pressure on the disk, in force on each area. It must be finite. | Finite; either sign |
| `c` | `T` | m | The radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`. | Finite; (0, a] |
| `r` | `T` | m | The distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`. | Finite; [0, a] |

**Result:** `Ok([T; 5])`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
The entries are `w` (m), `slope = dw/dr` (rad), `mr` (radial moment, N m/m), `mt` (tangential moment, N m/m), and `qr` (radial shear, N/m).
Positive `w` follows a positive load. `mr = -D (w'' + nu w'/r)`, `mt = -D (w'/r + nu w'')`; `qr` follows radial equilibrium.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"c"` | Value is outside the limits in the input table. | Supply `c` within those limits. |
| `"r"` | Value is outside the limits in the input table. | Supply `r` within those limits. |
| `"q"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, Edge, circular_patch};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = circular_patch(&plate, Edge::SimplySupported, 0.5, 1e4, 0.2, 0.0)?;
println!("{result:.6?}");
```

```output
[0.000698, -0.000000, 216.317795, 216.317795, -0.000000]
```

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Call:**

```rust,ignore
pub fn annular_uniform<T: Float>(plate: &Plate<T>, edge: Edge, a: T, b: T, q: T, r: T) -> Result<[T; 5], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `edge` | `Edge` | None | How the outer rim is held: simply supported or clamped. | `Edge::SimplySupported` or `Edge::Clamped` |
| `a` | `T` | m | The outer radius, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `b` | `T` | m | The inner radius, in the same length unit. It must be more than 0 and less than `a`. | Finite; (0, a) |
| `q` | `T` | N/m² | The pressure, in force on each area. It must be finite. | Finite; either sign |
| `r` | `T` | m | The distance from the centre where you want the result. It must be from `b` to `a`. | Finite; [b, a] |

**Result:** `Ok([T; 5])`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
The entries are `w` (m), `slope = dw/dr` (rad), `mr` (radial moment, N m/m), `mt` (tangential moment, N m/m), and `qr` (radial shear, N/m).
Positive `w` follows a positive load. `mr = -D (w'' + nu w'/r)`, `mt = -D (w'/r + nu w'')`; `qr` follows radial equilibrium.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"b"` | Value is outside the limits in the input table. | Supply `b` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"r"` | Value is outside the limits in the input table. | Supply `r` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, Edge, annular_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = annular_uniform(&plate, Edge::Clamped, 0.5, 0.1, 1e4, 0.1)?;
println!("{result:.6?}");
```

```output
[0.000522, -0.001601, -0.000000, 280.173637, -0.000000]
```

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Call:**

```rust,ignore
pub fn annular_inner_load<T: Float>(plate: &Plate<T>, edge: Edge, a: T, b: T, p: T, r: T) -> Result<[T; 5], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `edge` | `Edge` | None | How the outer rim is held: simply supported or clamped. | `Edge::SimplySupported` or `Edge::Clamped` |
| `a` | `T` | m | The outer radius, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `b` | `T` | m | The inner radius, in the same length unit. It must be more than 0 and less than `a`. | Finite; (0, a) |
| `p` | `T` | N | The total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length. | Finite; either sign |
| `r` | `T` | m | The distance from the centre where you want the result. It must be from `b` to `a`. | Finite; [b, a] |

**Result:** `Ok([T; 5])`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
The entries are `w` (m), `slope = dw/dr` (rad), `mr` (radial moment, N m/m), `mt` (tangential moment, N m/m), and `qr` (radial shear, N/m).
Positive `w` follows a positive load. `mr = -D (w'' + nu w'/r)`, `mt = -D (w'/r + nu w'')`; `qr` follows radial equilibrium.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"b"` | Value is outside the limits in the input table. | Supply `b` within those limits. |
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"r"` | Value is outside the limits in the input table. | Supply `r` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, Edge, annular_inner_load};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = annular_inner_load(&plate, Edge::SimplySupported, 0.5, 0.1, 1e3, 0.3)?;
println!("{result:.6?}");
```

```output
[0.000413, -0.002102, 40.512127, 134.757445, -530.516477]
```

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Call:**

```rust,ignore
pub fn navier_uniform<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `size` | `[T; 2]` | m | The two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. | Both finite and > 0 |
| `q` | `T` | N/m² | The pressure, in force on each area. It must be finite. | Finite; either sign |
| `at` | `[T; 2]` | m | The point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate. | Finite; x in [0, a]; y in [0, b] |
| `terms` | `u32` | None | How many terms of the series to add. It must be 1 or more. More terms give a better answer. | 1 to u32::MAX |

**Result:** `Ok([T; 4])`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
The entries are `w` (m), `mx` and `my` (moments about the plate directions, N m/m), and `mxy` (twisting moment, N m/m).
Positive `w` follows a positive load. `mx = -D (w_xx + nu w_yy)`, `my = -D (w_yy + nu w_xx)`, and `mxy = -D (1 - nu) w_xy`; subscripts mean derivatives.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"size"` | Value is outside the limits in the input table. | Supply `size` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"at"` | Value is outside the limits in the input table. | Supply `at` within those limits. |
| `"terms"` | Value is outside the limits in the input table. | Supply `terms` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, navier_uniform};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 25)?;
println!("{result:.6?}");
```

```output
[0.002112, 478.911380, 478.911380, -0.000000]
```

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Call:**

```rust,ignore
pub fn navier_patch<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, patch: [T; 4], at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `size` | `[T; 2]` | m | The two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. | Both finite and > 0 |
| `q` | `T` | N/m² | The pressure on the patch, in force on each area. It must be finite. | Finite; either sign |
| `patch` | `[T; 4]` | m | Four numbers `[xi, eta, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate. | All finite; u, v > 0; 0 <= xi - u/2 <= xi + u/2 <= a; 0 <= eta - v/2 <= eta + v/2 <= b |
| `at` | `[T; 2]` | m | The point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate. | Finite; x in [0, a]; y in [0, b] |
| `terms` | `u32` | None | How many terms of the series to add. It must be 1 or more. | 1 to u32::MAX |

**Result:** `Ok([T; 4])`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
The entries are `w` (m), `mx` and `my` (moments about the plate directions, N m/m), and `mxy` (twisting moment, N m/m).
Positive `w` follows a positive load. `mx = -D (w_xx + nu w_yy)`, `my = -D (w_yy + nu w_xx)`, and `mxy = -D (1 - nu) w_xy`; subscripts mean derivatives.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"size"` | Value is outside the limits in the input table. | Supply `size` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"patch"` | Value is outside the limits in the input table. | Supply `patch` within those limits. |
| `"at"` | Value is outside the limits in the input table. | Supply `at` within those limits. |
| `"terms"` | Value is outside the limits in the input table. | Supply `terms` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, navier_patch};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = navier_patch(&plate, [1.0, 1.0], 1e4, [0.5, 0.5, 0.2, 0.2], [0.5, 0.5], 25)?;
println!("{result:.6?}");
```

```output
[0.000226, 84.964435, 84.964435, -0.000000]
```

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Call:**

```rust,ignore
pub fn navier_point<T: Float>(plate: &Plate<T>, size: [T; 2], p: T, load: [T; 2], at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `size` | `[T; 2]` | m | The two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. | Both finite and > 0 |
| `p` | `T` | N | The force, in a force unit. It must be finite. It is a force and not a pressure. | Finite; either sign |
| `load` | `[T; 2]` | m | The point `[x, y]` where the force acts. It must be inside the plate. | Finite; x in [0, a]; y in [0, b] |
| `at` | `[T; 2]` | m | The point `[x, y]` where you want the result. It must be inside the plate. | Finite; x in [0, a]; y in [0, b] |
| `terms` | `u32` | None | How many terms of the series to add. It must be 1 or more. Use many terms near the load. | 1 to u32::MAX |

**Result:** `Ok([T; 4])`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
The entries are `w` (m), `mx` and `my` (moments about the plate directions, N m/m), and `mxy` (twisting moment, N m/m).
Positive `w` follows a positive load. `mx = -D (w_xx + nu w_yy)`, `my = -D (w_yy + nu w_xx)`, and `mxy = -D (1 - nu) w_xy`; subscripts mean derivatives.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"size"` | Value is outside the limits in the input table. | Supply `size` within those limits. |
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"load"` | Value is outside the limits in the input table. | Supply `load` within those limits. |
| `"at"` | Value is outside the limits in the input table. | Supply `at` within those limits. |
| `"terms"` | Value is outside the limits in the input table. | Supply `terms` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, navier_point};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = navier_point(&plate, [1.0, 1.0], 1e3, [0.5, 0.5], [0.4, 0.5], 25)?;
println!("{result:.6?}");
```

```output
[0.000548, 156.183392, 204.795660, -0.000000]
```

**Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Call:**

```rust,ignore
pub fn levy_simply_supported<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `size` | `[T; 2]` | m | The two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. | Both finite and > 0 |
| `q` | `T` | N/m² | The pressure, in force on each area. It must be finite. | Finite; either sign |
| `at` | `[T; 2]` | m | The point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | Finite; x in [0, a]; y in [-b/2, b/2] |
| `terms` | `u32` | None | How many terms of the series to add. It must be 1 or more. | 1 to u32::MAX |

**Result:** `Ok([T; 4])`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
The entries are `w` (m), `mx` and `my` (moments about the plate directions, N m/m), and `mxy` (twisting moment, N m/m).
Positive `w` follows a positive load. `mx = -D (w_xx + nu w_yy)`, `my = -D (w_yy + nu w_xx)`, and `mxy = -D (1 - nu) w_xy`; subscripts mean derivatives.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"size"` | Value is outside the limits in the input table. | Supply `size` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"at"` | Value is outside the limits in the input table. | Supply `at` within those limits. |
| `"terms"` | Value is outside the limits in the input table. | Supply `terms` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, levy_simply_supported};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = levy_simply_supported(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
println!("{result:.6?}");
```

```output
[0.002112, 478.900176, 478.874710, 0.000000]
```

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Call:**

```rust,ignore
pub fn levy_clamped<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The plate from `Plate::new`. | Construct with `Plate::new`; keep its fields valid |
| `size` | `[T; 2]` | m | The two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. | Both finite and > 0 |
| `q` | `T` | N/m² | The pressure, in force on each area. It must be finite. | Finite; either sign |
| `at` | `[T; 2]` | m | The point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | Finite; x in [0, a]; y in [-b/2, b/2] |
| `terms` | `u32` | None | How many terms of the series to add. It must be 1 or more. | 1 to u32::MAX |

**Result:** `Ok([T; 4])`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
The entries are `w` (m), `mx` and `my` (moments about the plate directions, N m/m), and `mxy` (twisting moment, N m/m).
Positive `w` follows a positive load. `mx = -D (w_xx + nu w_yy)`, `my = -D (w_yy + nu w_xx)`, and `mxy = -D (1 - nu) w_xy`; subscripts mean derivatives.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"size"` | Value is outside the limits in the input table. | Supply `size` within those limits. |
| `"q"` | Value is outside the limits in the input table. | Supply `q` within those limits. |
| `"at"` | Value is outside the limits in the input table. | Supply `at` within those limits. |
| `"terms"` | Value is outside the limits in the input table. | Supply `terms` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, levy_clamped};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let result = levy_clamped(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
println!("{result:.6?}");
```

```output
[0.000997, 243.910530, 332.459776, 0.000000]
```

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Call:**

```rust,ignore
pub fn sphere_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | N/m² | The inner pressure, in force on each area. It must be finite. | Finite; either sign |
| `radius` | `T` | m | The radius of the ball, in a length unit. It must be finite and more than 0. | Finite; > 0 |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"radius"` | Value is outside the limits in the input table. | Supply `radius` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{sphere_pressure};

let result = sphere_pressure(1e6_f64, 0.5)?;
println!("{result:.6?}");
```

```output
[250000.000000, 250000.000000]
```

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Call:**

```rust,ignore
pub fn cylinder_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | N/m² | The inner pressure, in force on each area. It must be finite. | Finite; either sign |
| `radius` | `T` | m | The radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter. | Finite; > 0 |

**Result:** `Ok([T; 2])`. Two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"radius"` | Value is outside the limits in the input table. | Supply `radius` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{cylinder_pressure};

let result = cylinder_pressure(1e6_f64, 0.5)?;
println!("{result:.6?}");
```

```output
[250000.000000, 500000.000000]
```

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Call:**

```rust,ignore
pub fn cone_pressure<T: Float>(p: T, alpha: T, r0: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | N/m² | The inner pressure, in force on each area. It must be finite. | Finite; either sign |
| `alpha` | `T` | rad | The half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). | Finite; [0, pi/2) |
| `r0` | `T` | m | The radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length. | Finite; > 0 |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"alpha"` | Value is outside the limits in the input table. | Supply `alpha` within those limits. |
| `"r0"` | Value is outside the limits in the input table. | Supply `r0` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{cone_pressure};

let result = cone_pressure(1e6_f64, core::f64::consts::FRAC_PI_4, 0.5)?;
println!("{result:.6?}");
```

```output
[353553.390593, 707106.781187]
```

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Call:**

```rust,ignore
pub fn ellipsoid_pressure<T: Float>(p: T, a: T, b: T, phi: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | N/m² | The inner pressure, in force on each area. It must be finite. | Finite; either sign |
| `a` | `T` | m | The radius at the equator, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `b` | `T` | m | The half height from the equator to a pole, in the same length unit. It must be finite and more than 0. | Finite; > 0 |
| `phi` | `T` | rad | The angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159. | Finite; [0, pi] |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"b"` | Value is outside the limits in the input table. | Supply `b` within those limits. |
| `"phi"` | Value is outside the limits in the input table. | Supply `phi` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{ellipsoid_pressure};

let result = ellipsoid_pressure(1e6_f64, 1.0, 0.5, core::f64::consts::FRAC_PI_4)?;
println!("{result:.6?}");
```

```output
[632455.532034, -316227.766017]
```

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Call:**

```rust,ignore
pub fn torus_pressure<T: Float>(p: T, a: T, r0: T, phi: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | N/m² | The inner pressure, in force on each area. It must be finite. | Finite; either sign |
| `a` | `T` | m | The radius of the tube, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `r0` | `T` | m | The distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`. | Finite; > a |
| `phi` | `T` | rad | The angle round the tube, in radians. It must be finite. | Finite; any angle |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"p"` | Value is outside the limits in the input table. | Supply `p` within those limits. |
| `"a"` | Value is outside the limits in the input table. | Supply `a` within those limits. |
| `"r0"` | Value is outside the limits in the input table. | Supply `r0` within those limits. |
| `"phi"` | Value is outside the limits in the input table. | Supply `phi` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{torus_pressure};

let result = torus_pressure(1e6_f64, 0.2, 1.0, 0.0)?;
println!("{result:.6?}");
```

```output
[200000.000000, 100000.000000]
```

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Call:**

```rust,ignore
pub fn spherical_dome_weight<T: Float>(g: T, radius: T, phi: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `T` | N/m² of shell area | The weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive. | Finite; either sign |
| `radius` | `T` | m | The radius of the sphere, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `phi` | `T` | rad | The angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159. | Finite; [0, pi) |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"g"` | Value is outside the limits in the input table. | Supply `g` within those limits. |
| `"radius"` | Value is outside the limits in the input table. | Supply `radius` within those limits. |
| `"phi"` | Value is outside the limits in the input table. | Supply `phi` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{spherical_dome_weight};

let result = spherical_dome_weight(2e3_f64, 5.0, core::f64::consts::FRAC_PI_4)?;
println!("{result:.6?}");
```

```output
[-5857.864376, -1213.203436]
```

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Call:**

```rust,ignore
pub fn spherical_dome_snow<T: Float>(s: T, radius: T, phi: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | N/m² of horizontal area | The load on each area of the ground, in a force unit on each area. It must be finite. | Finite; either sign |
| `radius` | `T` | m | The radius of the sphere, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `phi` | `T` | rad | The angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn). | Finite; [0, pi/2] |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"s"` | Value is outside the limits in the input table. | Supply `s` within those limits. |
| `"radius"` | Value is outside the limits in the input table. | Supply `radius` within those limits. |
| `"phi"` | Value is outside the limits in the input table. | Supply `phi` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{spherical_dome_snow};

let result = spherical_dome_snow(1e3_f64, 5.0, core::f64::consts::FRAC_PI_4)?;
println!("{result:.6?}");
```

```output
[-2500.000000, -0.000000]
```

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Call:**

```rust,ignore
pub fn conical_roof_weight<T: Float>(g: T, alpha: T, s: T) -> Result<[T; 2], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `T` | N/m² of shell area | The weight of the roof skin on each area, in a force unit on each area. It must be finite. | Finite; either sign |
| `alpha` | `T` | rad | The half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground. | Finite; [0, pi/2) |
| `s` | `T` | m | The distance from the tip along the roof surface, in a length unit. It must be finite and not negative. | Finite; >= 0 |

**Result:** `Ok([T; 2])`. Two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
Both entries have unit N/m. Positive means tension (pull); negative means compression (push).

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"g"` | Value is outside the limits in the input table. | Supply `g` within those limits. |
| `"alpha"` | Value is outside the limits in the input table. | Supply `alpha` within those limits. |
| `"s"` | Value is outside the limits in the input table. | Supply `s` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{conical_roof_weight};

let result = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 5.0)?;
println!("{result:.6?}");
```

```output
[-7071.067812, -7071.067812]
```

**Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Call:**

```rust,ignore
pub fn cylinder_edge<T: Float>(plate: &Plate<T>, radius: T, loads: [T; 2], x: T) -> Result<[T; 4], Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `&Plate<T>` | Mixed; see fields | The wall material and thickness, from `Plate::new`. Its thickness must be the thickness of the shell. | Construct with `Plate::new`; keep its fields valid |
| `radius` | `T` | m | The radius of the pipe, in a length unit. It must be finite and more than 0. | Finite; > 0 |
| `loads` | `[T; 2]` | [N m/m, N/m] | Two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite. | Both finite; either sign |
| `x` | `T` | m | The distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative. | Finite; >= 0 |

**Result:** `Ok([T; 4])`. Four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.
The entries are `w` (m), `slope = dw/dx` (rad), `mx` (axial bending moment, N m/m), and `qx` (axial shear, N/m). At `x = 0`, `mx = m0` and `qx = q0`.

**Errors:** `Error::InvalidInput { name, reason }`. Checks follow the input order.

| Error `name` | Cause | What to correct |
|---|---|---|
| `"radius"` | Value is outside the limits in the input table. | Supply `radius` within those limits. |
| `"m0"` | The first entry of `loads` is not finite. | Supply a finite edge moment. |
| `"q0"` | The second entry of `loads` is not finite. | Supply a finite edge shear force. |
| `"x"` | Value is outside the limits in the input table. | Supply `x` within those limits. |
| `"result"` | Calculation exceeds the finite range. | Change the unit scale to avoid overflow or values that round to zero, or use `f64`. |

**Example:**

```rust
use ricemath_plates_shells::{Plate, cylinder_edge};

let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
let [w, slope, mx, qx] = cylinder_edge(&plate, 1.0, [100.0, -200.0], 0.5)?;
println!("w={w:.6e} m, slope={slope:.6e} rad, Mx={mx:.6} N m/m, Qx={qx:.6} N/m");
```

```output
w=-1.761896e-8 m, slope=5.898141e-7 rad, Mx=0.179630 N m/m, Qx=-0.869751 N/m
```

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

## Errors

An invalid input gives `Err(Error::InvalidInput { name, reason })`, not a panic.
An input can be NaN, infinite or outside its range.
The checks follow the argument order. Only the first failure is returned.
Each function section lists the error names and the correction.
A calculation that exceeds the number type's finite range also gives this error.
Use `?` to pass an error to the caller, or match it as in [Quick start](#quick-start).

## Number types

All functions work with `f32` and `f64`. The input type selects the result type.
The sealed trait `Float` accepts only these two types. Start with `f64` for more precision and range.
The `f32` type uses less space but rounds more. It can overflow with large powers of a length.
There are no fixed units. Use one consistent unit system for every input.
The root also exports `VERSION`, the crate version as `&str`.

```rust
use ricemath_plates_shells::sphere_pressure;

let [n, _] = sphere_pressure(1.0e5_f32, 2.0)?;
assert!((n - 1.0e5).abs() < 1.0);
println!("{n:.1} N/m");
```

```output
100000.0 N/m
```

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/validation-report.json) has 50 records.
They cover 25 function and edge-method cases for both `f64` and `f32`.
Each record counts the reference cases, error cases and extra NumPy comparisons.
The results were compared with mpmath calculations at 60 decimal digits.
Two mpmath calculations use different mathematical forms. NumPy in `float64` also checks the Navier sums.
None of these reference calculations calls this crate.

The table reports errors in scaled rounding units, not percentages.
One unit is the number type's machine epsilon times a scale for the calculation.
The scale is the sum of the absolute values of the formula terms.
For series, sine and cosine factors are replaced by 1 in this scale.
This measures rounding in the stated partial sum. It does not measure the series terms you leave out.
The largest error is below 8 units except for `cylinder_edge`: 80.2 for `f64` and 59.0 for `f32`.
The index gives the largest error per function, across edge methods.
The crate makes no other accuracy claim.

## Sources

The methods solve thin-plate bending equations, shell force balance, and the bending equation for a long cylinder.
Round plates use closed formulas. Rectangular plates use Navier double sine sums and Levy single sine sums.
Shell pressure and dome loads use membrane force balance.
Cylinder edge bending uses a solution that decreases with distance from the end.
The specifications name Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*.
That book was not read for this crate. No code of another plate or shell program was copied.
See [provenance](https://github.com/ricemath/ricemath-plates-shells/blob/main/PROVENANCE.md) for source and reading details, and [NOTICE](https://github.com/ricemath/ricemath-plates-shells/blob/main/NOTICE).

## Release notes

### 0.1.1 (2026-12-08)

Rust crate release on crates.io.

### 0.1.0 (2026-12-08)

First Rust release on crates.io.

- Round and ring plate functions for uniform, point, patch and inner-edge loads.
- Navier and Levy series for rectangular plates.
- Shell forces under pressure. Dome and conical roof forces under weight and snow.
- Edge bending of a long cylinder.
- `Plate`, `Edge`, `Error`, `f32` and `f64` support, and the validation report.
- One dependency: `libm`.

See the [full release notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
