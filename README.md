# ricemath-plates-shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

The crate is for Rust users. It follows Kirchhoff plate theory for plates and membrane theory for shells. It is a calculation library of pure mechanics. It is not a design tool.

- `f32` and `f64`: the type of the inputs selects the type of the result.
- `no_std` when the default feature `std` is off.
- No allocation.
- No unsafe code with the default features (`#![forbid(unsafe_code)]`).
- Two dependencies: `libm` for elementary math functions, and `ricemath-core` for shared measured-value and uncertainty types. Transcendental math goes through `libm`, so results have the same bits on every platform.
- Every input is checked. A bad input gives an error, not a panic.

The [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md) names the source of each function.

## Install

See [worked examples](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/examples.md) for circular plate and shell calculations.

Run this command in your project:

```sh
cargo add ricemath-plates-shells
```

Or add this line to `Cargo.toml`:

```toml
[dependencies]
ricemath-plates-shells = "0.1"
```

- Supported Rust: version 1.85 or later (edition 2024).
- Supported platforms: all platforms that Rust supports. The results are the same on all of them.
- `no_std`: use `ricemath-plates-shells = { version = "0.1", default-features = false }`.
- The package name is `ricemath-plates-shells`. The library name is `ricemath_plates_shells`.

The optional `simd` feature is off by default. To turn it on, use:

```toml
ricemath-plates-shells = { version = "0.1", features = ["simd"] }
```

`sphere_pressure_batch` and `cylinder_pressure_batch` use AVX2 on supported
x86-64 processors or NEON on ARM64. Each result has the same bits as the scalar function.
Other targets use the scalar kernel. With `no_std`, x86-64 uses the scalar kernel;
ARM64 uses NEON. Only the SIMD module can compile unsafe intrinsics.
The input checks and output writes can limit the speed gain.
See [the measured benchmarks](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/benchmarks.md) and the repeat commands.

Import the items that you use. All items are at the crate root:

```rust,ignore
use ricemath_plates_shells::{Edge, Error, Plate, circular_uniform};
```

The crate has no fixed units. Give every value in one consistent unit system, for example lengths in m, pressures in N/m^2 and moments per unit length in N m/m. Angles are in radians.

Other languages (the page of each language has the details):

- Perl: includes `series_sum_st` and `series_sum_aitken` (double only). `cpanm Math::RiceMath::PlatesShells` (CPAN). See [docs/perl.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md).
- Python: `pip install pyrmathplatesshells` (PyPI).
- JavaScript and TypeScript: `npm install @ricemath/plates-shells` (npm, Node 22 or later).
- Go: `go get ricemath.com/plates-shells` (module proxy). Or build it from a checkout; [docs/go.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/go.md) shows how.
- Ada: includes `Series_Sum_St` and `Series_Sum_Aitken` in the native generic package `Ricemath_Plates_Shells.Convergence`. Build it from a checkout; [docs/ada.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md) shows how, and how to use it with Alire.
- C: in this repository. Build the C library from a checkout; see [docs/c-api.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) and [docs/perl.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md).
- MATLAB and Octave: in this repository. Includes `series_sum_st` and `series_sum_aitken` for function handles. Build the functions from a checkout; see [docs/matlab.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md)

## Quick start

This complete program calculates the centre deflection of a clamped round steel plate under an even pressure:

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // Steel plate: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3.
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Clamped edge, radius 0.5 m, pressure 1e4 N/m^2, result at r =
    // 0.25 m.
    let [w, slope, mr, mt, qr] =
        circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
    println!("deflection {w:.6e}");
    println!("slope {slope:.6e}");
    println!("radial moment {mr:.6e}");
    println!("tangential moment {mt:.6e}");
    println!("shear force {qr:.6e}");
    Ok(())
}
```

Printed result:

```text
deflection 2.856445e-4
slope -1.523437e-3
radial moment 7.421875e1
tangential moment 1.289062e2
shear force -1.250000e3
```

This complete program shows an error. A plate cannot have a thickness of 0, so `Plate::new` gives an error and the program prints it:

```rust
use ricemath_plates_shells::Plate;

fn main() {
    // The thickness is 0. This is not allowed.
    match Plate::new(210e9_f64, 0.0, 0.3) {
        Ok(plate) => println!("rigidity {}", plate.d),
        Err(error) => println!("{error}"),
    }
}
```

Printed result:

```text
invalid input h: must be finite and greater than 0
```

## Functions

<a id="function-index"></a>

All items are at the crate root. `plate` is a `Plate` from `Plate::new(e, h, nu)`. `edge` is `Edge::SimplySupported` or `Edge::Clamped`. Every function returns `Result<[T; N], Error>`, with `T` = `f32` or `f64`.

The last two columns give the largest difference to a high-precision reference for the item. The unit is the rounding of the type, scaled to the row. See [Accuracy](#accuracy).

- [`Plate::new(e, h, nu)`](#platenew): gives `Plate` with flexural rigidity `d = E h^3 / (12 (1 - nu^2))`; stated range `e`, `h` > 0; `nu` in (-1, 0.5]; `d` finite; largest error `f64` 0.852, `f32` 0.856.
- [`circular_uniform(plate, edge, a, q, r)`](#circular_uniform): gives `[w, slope, mr, mt, qr]` of a solid circular plate, uniform load; stated range `a` > 0; `r` in [0, a]; largest error `f64` 2.132, `f32` 2.077.
- [`circular_point(plate, edge, a, p, r)`](#circular_point): gives `[w, slope, mr, mt, qr]`, central point load; stated range `a` > 0; `r` in (0, a]; largest error `f64` 1.587, `f32` 1.546.
- [`circular_patch(plate, edge, a, q, c, r)`](#circular_patch): gives `[w, slope, mr, mt, qr]`, uniform load on a central disk; stated range `a` > 0; `c` in (0, a]; `r` in [0, a]; largest error `f64` 1.626, `f32` 1.709.
- [`annular_uniform(plate, edge, a, b, q, r)`](#annular_uniform): gives `[w, slope, mr, mt, qr]` of an annular plate, free inner edge, uniform load; stated range `a` > 0; `b` in (0, a); `r` in [b, a]; largest error `f64` 7.310, `f32` 2.410.
- [`annular_inner_load(plate, edge, a, b, p, r)`](#annular_inner_load): gives `[w, slope, mr, mt, qr]`, line load on the free inner edge; stated range `a` > 0; `b` in (0, a); `r` in [b, a]; largest error `f64` 1.948, `f32` 1.897.
- [`navier_uniform(plate, size, q, at, terms)`](#navier_uniform): gives `[w, mx, my, mxy]`, Navier double series (partial sum), uniform load; stated range `a`, `b` > 0; `at` in the plate; `terms` >= 1; largest error `f64` 4.517, `f32` 4.242.
- [`navier_patch(plate, size, q, patch, at, terms)`](#navier_patch): gives `[w, mx, my, mxy]`, Navier series, uniform load on a rectangle; stated range as above; the patch inside the plate; largest error `f64` 0.657, `f32` 0.820.
- [`navier_point(plate, size, p, load, at, terms)`](#navier_point): gives `[w, mx, my, mxy]`, Navier series, point load; stated range as above; the load point inside the plate; largest error `f64` 1.569, `f32` 3.157.
- [`levy_simply_supported(plate, size, q, at, terms)`](#levy_simply_supported): gives `[w, mx, my, mxy]`, Levy single series, all edges simply supported; stated range `a`, `b` > 0; `x` in [0, a]; `y` in [-b/2, b/2]; `terms` >= 1; largest error `f64` 3.840, `f32` 3.691.
- [`levy_clamped(plate, size, q, at, terms)`](#levy_clamped): gives `[w, mx, my, mxy]`, Levy series, edges `y = +-b/2` clamped; stated range as `levy_simply_supported`; largest error `f64` 2.943, `f32` 3.965.
- [`sphere_pressure(p, radius)`](#sphere_pressure): gives `[n, n]` membrane forces of a sphere; stated range `radius` > 0; largest error `f64` 0, `f32` 0.242.
- [`cylinder_pressure(p, radius)`](#cylinder_pressure): gives `[axial, hoop]` forces of a closed cylinder; stated range `radius` > 0; largest error `f64` 0, `f32` 0.242.
- [`cone_pressure(p, alpha, r0)`](#cone_pressure): gives `[meridian, hoop]` forces of a cone; stated range `alpha` in [0, pi/2); `r0` > 0; largest error `f64` 0, `f32` 0.829.
- [`ellipsoid_pressure(p, a, b, phi)`](#ellipsoid_pressure): gives `[meridian, hoop]` forces of an ellipsoid of revolution; stated range `a`, `b` > 0; `phi` in [0, pi]; largest error `f64` 1.311, `f32` 1.311.
- [`torus_pressure(p, a, r0, phi)`](#torus_pressure): gives `[meridian, hoop]` forces of a torus; stated range `a`, `r0` > 0; `r0` > `a`; largest error `f64` 2.365, `f32` 5.125.
- [`spherical_dome_weight(g, radius, phi)`](#spherical_dome_weight): gives `[meridian, hoop]` forces of a spherical dome under its weight; stated range `radius` > 0; `phi` in [0, pi); largest error `f64` 1.053, `f32` 0.948.
- [`spherical_dome_snow(s, radius, phi)`](#spherical_dome_snow): gives `[meridian, hoop]` forces of a spherical dome under snow; stated range `radius` > 0; `phi` in [0, pi/2]; largest error `f64` 0.457, `f32` 0.513.
- [`conical_roof_weight(g, alpha, s)`](#conical_roof_weight): gives `[meridian, hoop]` forces of a conical roof under its weight; stated range `alpha` in [0, pi/2); `s` >= 0; largest error `f64` 0.995, `f32` 1.523.
- [`cylinder_edge(plate, radius, loads, x)`](#cylinder_edge): gives `[w, slope, mx, qx]` of a long thin cylinder under edge loads; stated range `radius` > 0; `x` >= 0; largest error `f64` 80.2, `f32` 58.97.


Inputs: `size = [a, b]`, `at = [x, y]`, `patch = [x, y, u, v]`, `load = [x, y]`, `loads = [m0, q0]`.

The series functions (`navier_*`, `levy_*`) take the number of `terms` from the caller. They return the partial sum of that number of terms. `terms` must be at least 1.

Guides with more detail:

[Guide index: Which function do I need?](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/index.md)

- [Circular plate deflection and moments (uniform, point and patch load)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/circular-plate-deflection-and-moments.md)
- [Annular plate (plate with a hole) deflection and moments](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/annular-plate-deflection-and-moments.md)
- [Rectangular plate deflection and moments with the Navier and Levy series](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/rectangular-plate-navier-and-levy-series.md)
- [Membrane forces of a pressure vessel shell (sphere, cylinder, cone, ellipsoid, torus)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/shell-membrane-forces-under-pressure.md)
- [Dome and conical roof forces under dead load and snow](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/dome-and-conical-roof-forces-under-weight-and-snow.md)
- [Edge bending of a long cylinder](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/long-cylinder-edge-bending.md)

### `Plate::new`

- **In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

- **Call:**

```rust,ignore
impl<T: Float> Plate<T> {
    pub fn new(e: T, h: T, nu: T) -> Result<Plate<T>, Error>
}
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `e` (type `T`, unit force per area (pressure)): Young's modulus of the material, in a pressure unit such as pascals. Limits: It must be finite and more than 0.
- `h` (type `T`, unit length): the thickness of the plate, in a length unit such as metres. Limits: It must be finite and more than 0.
- `nu` (type `T`, unit none): Poisson's ratio, with no unit. 5. Limits: none.

- **Result:** `Result<Plate<T>, Error>`. The `Plate` has four public fields, all of type `T`: `e` (Young's modulus, pressure unit), `h` (thickness, length unit), `nu` (Poisson's ratio, no unit) and `d` (the flexural rigidity, force times length).

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `e` or `h` is not finite or is not more than 0. It also fails when `nu` is not finite or is outside the range. It fails when the rigidity is too large or too small for the number type. Correct the input that the error names, and call again.

  The type `Error` has one variant now: `Error::InvalidInput { name, reason }`. `name` is the name of the input (`&'static str`). `reason` says what is wrong (`&'static str`). `Error` prints with `Display` and works with `?` and `Box<dyn core::error::Error>`.

- **Example:**

```rust
use ricemath_plates_shells::Plate;

// Steel: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3.
let p = Plate::new(210e9_f64, 0.01, 0.3)?;
println!("{:.6e}", p.d);
```

Printed result:

```text
1.923077e4
```

- **Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.

### `circular_uniform`

- **In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

- **Call:**

```rust,ignore
pub fn circular_uniform<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    q: T,
    r: T,
) -> Result<[T; 5], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `edge` (type `Edge`, unit none): how the rim is held: simply supported or clamped. Limits: none.
- `a` (type `T`, unit length): the radius of the plate, in a length unit. Limits: It must be finite and more than 0.
- `q` (type `T`, unit force per area (pressure)): the pressure, in force on each area. A positive value pushes in the direction of positive deflection. Limits: It must be finite.
- `r` (type `T`, unit length): the distance from the centre where you want the result, in the same length unit. Limits: It must be from 0 to `a`.

- **Result:** `Result<[T; 5], Error>`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. Units: `w`: length; `slope`: no unit (radian); `mr` and `mt`: moment per length; `qr`: force per length.

  The type `Edge` has two values: `Edge::SimplySupported` (the edge rests on a support: it cannot move down, but it can turn) and `Edge::Clamped` (the edge is held fixed: it can neither move nor turn).

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Radius 0.5 m, pressure 1e4 N/m^2, result at r = 0.25 m.
let r = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.25)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
2.856445e-4
-1.523437e-3
7.421875e1
1.289062e2
-1.250000e3
```

- **Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

- **Call:**

```rust,ignore
pub fn circular_point<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    p: T,
    r: T,
) -> Result<[T; 5], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `edge` (type `Edge`, unit none): how the rim is held: simply supported or clamped. Limits: none.
- `a` (type `T`, unit length): the radius of the plate, in a length unit. Limits: It must be finite and more than 0.
- `p` (type `T`, unit force): the total force at the centre, in a force unit. Limits: It must be finite.
- `r` (type `T`, unit length): the distance from the centre where you want the result, in the same length unit. Limits: It must be more than 0 and not more than `a`.

- **Result:** `Result<[T; 5], Error>`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. Units: `w`: length; `slope`: no unit (radian); `mr` and `mt`: moment per length; `qr`: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Edge, Plate, circular_point};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Radius 0.5 m, force 2000 N at the centre, result at r = 0.25 m.
let r = circular_point(&p, Edge::SimplySupported, 0.5, 2e3, 0.25)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
8.055048e-4
-3.025681e-3
1.434131e2
2.548216e2
-1.273240e3
```

- **Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

- **In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

- **Call:**

```rust,ignore
pub fn circular_patch<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    q: T,
    c: T,
    r: T,
) -> Result<[T; 5], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `edge` (type `Edge`, unit none): how the rim is held: simply supported or clamped. Limits: none.
- `a` (type `T`, unit length): the radius of the plate, in a length unit. Limits: It must be finite and more than 0.
- `q` (type `T`, unit force per area (pressure)): the pressure on the disk, in force on each area. Limits: It must be finite.
- `c` (type `T`, unit length): the radius of the loaded disk, in the same length unit. Limits: It must be more than 0 and not more than `a`.
- `r` (type `T`, unit length): the distance from the centre where you want the result, in the same length unit. Limits: It must be from 0 to `a`.

- **Result:** `Result<[T; 5], Error>`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. Units: `w`: length; `slope`: no unit (radian); `mr` and `mt`: moment per length; `qr`: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Edge, Plate, circular_patch};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Radius 0.5 m, pressure 1e4 N/m^2 on a disk of radius 0.2 m, result at
// r = 0.1 m.
let r = circular_patch(&p, Edge::Clamped, 0.5, 1e4, 0.2, 0.1)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
2.143018e-4
-4.647712e-4
1.036928e2
1.124428e2
-5.000000e2
```

- **Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

- **In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

- **Call:**

```rust,ignore
pub fn annular_uniform<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    b: T,
    q: T,
    r: T,
) -> Result<[T; 5], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `edge` (type `Edge`, unit none): how the outer rim is held: simply supported or clamped. Limits: none.
- `a` (type `T`, unit length): the outer radius, in a length unit. Limits: It must be finite and more than 0.
- `b` (type `T`, unit length): the inner radius, in the same length unit. Limits: It must be more than 0 and less than `a`.
- `q` (type `T`, unit force per area (pressure)): the pressure, in force on each area. Limits: It must be finite.
- `r` (type `T`, unit length): the distance from the centre where you want the result. Limits: It must be from `b` to `a`.

- **Result:** `Result<[T; 5], Error>`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. Units: `w`: length; `slope`: no unit (radian); `mr` and `mt`: moment per length; `qr`: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Edge, Plate, annular_uniform};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Outer radius 0.5 m, inner radius 0.1 m, pressure 1e4 N/m^2, result at
// r = 0.3 m.
let r = annular_uniform(&p, Edge::SimplySupported, 0.5, 0.1, 1e4, 0.3)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
1.339898e-3
-6.173992e-3
2.806061e2
4.443314e2
-1.333333e3
```

- **Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

- **In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

- **Call:**

```rust,ignore
pub fn annular_inner_load<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    b: T,
    p: T,
    r: T,
) -> Result<[T; 5], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `edge` (type `Edge`, unit none): how the outer rim is held: simply supported or clamped. Limits: none.
- `a` (type `T`, unit length): the outer radius, in a length unit. Limits: It must be finite and more than 0.
- `b` (type `T`, unit length): the inner radius, in the same length unit. Limits: It must be more than 0 and less than `a`.
- `p` (type `T`, unit force): the total force on the whole inner edge, in a force unit. Limits: It must be finite. Do not give a force for each length.
- `r` (type `T`, unit length): the distance from the centre where you want the result. Limits: It must be from `b` to `a`.

- **Result:** `Result<[T; 5], Error>`. Five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. Units: `w`: length; `slope`: no unit (radian); `mr` and `mt`: moment per length; `qr`: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Edge, Plate, annular_inner_load};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Outer radius 0.5 m, inner radius 0.1 m, total force 1000 N, result at
// r = 0.3 m.
let r = annular_inner_load(&p, Edge::Clamped, 0.5, 0.1, 1e3, 0.3)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
8.186908e-5
-7.623658e-4
-4.173258e1
3.195156e1
-5.305165e2
```

- **Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

- **In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

- **Call:**

```rust,ignore
pub fn navier_uniform<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `size` (type `[T; 2]`, unit length): the two side lengths `[a, b]`, in a length unit. Limits: Each must be finite and more than 0.
- `q` (type `T`, unit force per area (pressure)): the pressure, in force on each area. Limits: It must be finite.
- `at` (type `[T; 2]`, unit length): the point `[x, y]` where you want the result. The origin is at one corner. Limits: The point must be inside the plate.
- `terms` (type `u32`, unit count): how many terms of the series to add. More terms give a better answer. Limits: It must be 1 or more.

- **Result:** `Result<[T; 4], Error>`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. Units: `w`: length; the three moments: moment per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Plate, navier_uniform};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Plate 1.0 m by 0.8 m, pressure 1e4 N/m^2, result at x = 0.3 m, y =
// 0.2 m, 25 terms.
let r = navier_uniform(&p, [1.0, 0.8], 1e4, [0.3, 0.2], 25)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
7.647514e-4
2.189539e2
2.834117e2
-8.157279e1
```

- **Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

- **In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

- **Call:**

```rust,ignore
pub fn navier_patch<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    patch: [T; 4],
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `size` (type `[T; 2]`, unit length): the two side lengths `[a, b]`, in a length unit. Limits: Each must be finite and more than 0.
- `q` (type `T`, unit force per area (pressure)): the pressure on the patch, in force on each area. Limits: It must be finite.
- `patch` (type `[T; 4]`, unit length): four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. Limits: The sides must be more than 0. The whole patch must be inside the plate.
- `at` (type `[T; 2]`, unit length): the point `[x, y]` where you want the result. The origin is at one corner. Limits: The point must be inside the plate.
- `terms` (type `u32`, unit count): how many terms of the series to add. Limits: It must be 1 or more.

- **Result:** `Result<[T; 4], Error>`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. Units: `w`: length; the three moments: moment per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Plate, navier_patch};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Patch 0.2 m by 0.2 m centred at (0.5, 0.4); result at x = 0.3 m, y =
// 0.2 m, 25 terms.
let r = navier_patch(
    &p,
    [1.0, 0.8],
    1e4,
    [0.5, 0.4, 0.2, 0.2],
    [0.3, 0.2],
    25,
)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
8.512431e-5
1.858715e1
2.479709e1
-1.485440e1
```

- **Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

- **In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

- **Call:**

```rust,ignore
pub fn navier_point<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    p: T,
    load: [T; 2],
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `size` (type `[T; 2]`, unit length): the two side lengths `[a, b]`, in a length unit. Limits: Each must be finite and more than 0.
- `p` (type `T`, unit force): the force, in a force unit. It is a force and not a pressure. Limits: It must be finite.
- `load` (type `[T; 2]`, unit length): the point `[x, y]` where the force acts. Limits: It must be inside the plate.
- `at` (type `[T; 2]`, unit length): the point `[x, y]` where you want the result. Limits: It must be inside the plate.
- `terms` (type `u32`, unit count): how many terms of the series to add. Use many terms near the load. Limits: It must be 1 or more.

- **Result:** `Result<[T; 4], Error>`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. Units: `w`: length; the three moments: moment per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Plate, navier_point};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// Force 1000 N at the centre; result at x = 0.3 m, y = 0.2 m, 25 terms.
let r = navier_point(&p, [1.0, 0.8], 1e3, [0.5, 0.4], [0.3, 0.2], 25)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
2.199589e-4
4.607196e1
6.203688e1
-3.969642e1
```

- **Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

- **Call:**

```rust,ignore
pub fn levy_simply_supported<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `size` (type `[T; 2]`, unit length): the two side lengths `[a, b]`, in a length unit. Limits: Each must be finite and more than 0.
- `q` (type `T`, unit force per area (pressure)): the pressure, in force on each area. Limits: It must be finite.
- `at` (type `[T; 2]`, unit length): the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. Limits: none.
- `terms` (type `u32`, unit count): how many terms of the series to add. Limits: It must be 1 or more.

- **Result:** `Result<[T; 4], Error>`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. Units: `w`: length; the three moments: moment per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Plate, levy_simply_supported};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// x runs from 0 to a; y runs from -b/2 to b/2. Result at the centre, 10
// terms.
let r = levy_simply_supported(&p, [1.0, 0.8], 1e4, [0.3, 0.1], 10)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
9.861843e-4
2.755620e2
3.392055e2
4.345057e1
```

- **Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

- **Call:**

```rust,ignore
pub fn levy_clamped<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the plate from `Plate::new`. Limits: none.
- `size` (type `[T; 2]`, unit length): the two side lengths `[a, b]`, in a length unit. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. Limits: Each must be finite and more than 0.
- `q` (type `T`, unit force per area (pressure)): the pressure, in force on each area. Limits: It must be finite.
- `at` (type `[T; 2]`, unit length): the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. Limits: none.
- `terms` (type `u32`, unit count): how many terms of the series to add. Limits: It must be 1 or more.

- **Result:** `Result<[T; 4], Error>`. Four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. Units: `w`: length; the three moments: moment per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Plate, levy_clamped};

let p = Plate::new(210e9_f64, 0.01, 0.3)?;
// The edges y = -0.4 m and y = 0.4 m are clamped. Result at the centre,
// 10 terms.
let r = levy_clamped(&p, [1.0, 0.8], 1e4, [0.3, 0.1], 10)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
3.665222e-4
1.197258e2
1.799440e2
2.427710e1
```

- **Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

- **Call:**

```rust,ignore
pub fn sphere_pressure<T: Float>(
    p: T,
    radius: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `p` (type `T`, unit force per area (pressure)): the inner pressure, in force on each area. Limits: It must be finite.
- `radius` (type `T`, unit length): the radius of the ball, in a length unit. Limits: It must be finite and more than 0.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::sphere_pressure;

// Pressure 1e6 N/m^2, radius 0.5 m.
let r = sphere_pressure(1e6_f64, 0.5)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
2.500000e5
2.500000e5
```

- **Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

- **In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

- **Call:**

```rust,ignore
pub fn cylinder_pressure<T: Float>(
    p: T,
    radius: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `p` (type `T`, unit force per area (pressure)): the inner pressure, in force on each area. Limits: It must be finite.
- `radius` (type `T`, unit length): the radius of the cylinder, in a length unit. Limits: It must be finite and more than 0. Do not give the diameter.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::cylinder_pressure;

// Pressure 1e6 N/m^2, radius 0.5 m.
let r = cylinder_pressure(1e6_f64, 0.5)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
2.500000e5
5.000000e5
```

- **Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

- **In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

- **Call:**

```rust,ignore
pub fn cone_pressure<T: Float>(
    p: T,
    alpha: T,
    r0: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `p` (type `T`, unit force per area (pressure)): the inner pressure, in force on each area. Limits: It must be finite.
- `alpha` (type `T`, unit radian): the half angle at the tip of the cone, in radians. 5708). Limits: none.
- `r0` (type `T`, unit length): the radius of the ring where you want the result, in a length unit. Limits: It must be finite and more than 0. Do not give the slant length.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::cone_pressure;

// Pressure 1e5 N/m^2, half angle 0.5 rad, ring radius 1.0 m.
let r = cone_pressure(1e5_f64, 0.5, 1.0)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
5.697470e4
1.139494e5
```

- **Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

- **In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

- **Call:**

```rust,ignore
pub fn ellipsoid_pressure<T: Float>(
    p: T,
    a: T,
    b: T,
    phi: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `p` (type `T`, unit force per area (pressure)): the inner pressure, in force on each area. Limits: It must be finite.
- `a` (type `T`, unit length): the radius at the equator, in a length unit. Limits: It must be finite and more than 0.
- `b` (type `T`, unit length): the half height from the equator to a pole, in the same length unit. Limits: It must be finite and more than 0.
- `phi` (type `T`, unit radian): the angle between the wall normal and the axis, in radians. 14159. Limits: none.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::ellipsoid_pressure;

// Pressure 1e5 N/m^2, a = 1.0 m, b = 0.5 m, phi = 1.0 rad.
let r = ellipsoid_pressure(1e5_f64, 1.0, 0.5, 1.0)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
5.657560e4
-6.360344e4
```

- **Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

- **Call:**

```rust,ignore
pub fn torus_pressure<T: Float>(
    p: T,
    a: T,
    r0: T,
    phi: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `p` (type `T`, unit force per area (pressure)): the inner pressure, in force on each area. Limits: It must be finite.
- `a` (type `T`, unit length): the radius of the tube, in a length unit. Limits: It must be finite and more than 0.
- `r0` (type `T`, unit length): the distance from the axis of the ring to the centre of the tube, in the same length unit. Limits: It must be finite and more than `a`.
- `phi` (type `T`, unit radian): the angle round the tube, in radians. Limits: It must be finite.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::torus_pressure;

// Pressure 1e5 N/m^2, tube radius 0.2 m, ring radius 1.0 m, phi = 1.0
// rad.
let r = torus_pressure(1e5_f64, 0.2, 1.0, 1.0)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
1.855949e4
1.000000e4
```

- **Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

- **In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

- **Call:**

```rust,ignore
pub fn spherical_dome_weight<T: Float>(
    g: T,
    radius: T,
    phi: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `g` (type `T`, unit force per area (pressure)): the weight of the dome skin on each area, in a force unit on each area. A weight that pulls down is positive. Limits: It must be finite.
- `radius` (type `T`, unit length): the radius of the sphere, in a length unit. Limits: It must be finite and more than 0.
- `phi` (type `T`, unit radian): the angle from the top of the dome, in radians. 14159. Limits: none.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::spherical_dome_weight;

// Weight 2e3 N/m^2, radius 5 m, 0.7 rad from the top.
let r = spherical_dome_weight(2e3_f64, 5.0, 0.7)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
-5.666229e3
-1.982193e3
```

- **Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

- **In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

- **Call:**

```rust,ignore
pub fn spherical_dome_snow<T: Float>(
    s: T,
    radius: T,
    phi: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `s` (type `T`, unit force per area (pressure)): the load on each area of the ground, in a force unit on each area. Limits: It must be finite.
- `radius` (type `T`, unit length): the radius of the sphere, in a length unit. Limits: It must be finite and more than 0.
- `phi` (type `T`, unit radian): the angle from the top of the dome, in radians. 5708 (a quarter turn). Limits: none.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::spherical_dome_snow;

// Snow 1e3 N/m^2 on the plan area, radius 5 m, 0.7 rad from the top.
let r = spherical_dome_snow(1e3_f64, 5.0, 0.7)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
-2.500000e3
-4.249179e2
```

- **Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

- **In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

- **Call:**

```rust,ignore
pub fn conical_roof_weight<T: Float>(
    g: T,
    alpha: T,
    s: T,
) -> Result<[T; 2], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `g` (type `T`, unit force per area (pressure)): the weight of the roof skin on each area, in a force unit on each area. Limits: It must be finite.
- `alpha` (type `T`, unit radian): the half angle at the tip of the cone, in radians. 5708). It is not the angle to the ground. Limits: none.
- `s` (type `T`, unit length): the distance from the tip along the roof surface, in a length unit. Limits: It must be finite and not negative.

- **Result:** `Result<[T; 2], Error>`. Two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push. Units: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::conical_roof_weight;

// Weight 2e3 N/m^2, half angle 0.6 rad, 5 m from the tip.
let r = conical_roof_weight(2e3_f64, 0.6, 5.0)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
-6.058142e3
-3.862927e3
```

- **Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

- **In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

- **Call:**

```rust,ignore
pub fn cylinder_edge<T: Float>(
    plate: &Plate<T>,
    radius: T,
    loads: [T; 2],
    x: T,
) -> Result<[T; 4], Error>
```

  `T` is `f32` or `f64`. All inputs have the same type `T`, except `terms` (`u32`).

- **Inputs:**

- `plate` (type `&Plate<T>`, unit none): the wall material and thickness, from `Plate::new`. Limits: Its thickness must be the thickness of the shell.
- `radius` (type `T`, unit length): the radius of the pipe, in a length unit. Limits: It must be finite and more than 0.
- `loads` (type `[T; 2]`, unit `m0`: moment per length; `q0`: force per length): two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Limits: Both must be finite.
- `x` (type `T`, unit length): the distance from the loaded end along the pipe, in the same length unit. Limits: It must be finite and not negative.

- **Result:** `Result<[T; 4], Error>`. Four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows. Units: `w`: length; `slope`: no unit (radian); `mx`: moment per length; `qx`: force per length.

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Correct the input that the error names, and call again.

- **Example:**

```rust
use ricemath_plates_shells::{Plate, cylinder_edge};

// Steel wall 0.01 m thick; radius 1.0 m; edge moment 100 N m/m, edge
// shear 0.
let p = Plate::new(210e9_f64, 0.01, 0.3)?;
let r = cylinder_edge(&p, 1.0, [100.0, 0.0], 0.05)?;
for v in r {
    println!("{v:.6e}");
}
```

Printed result:

```text
-1.664245e-6
1.702902e-4
7.361322e1
-8.102837e2
```

- **Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

## Errors

A function returns `Err(Error::InvalidInput { name, reason })` when an input is NaN (not a number), infinite or outside its domain. It checks the inputs in the order of its arguments. The error names the first input that fails (for example `"e"`, `"nu"`, `"a"`, `"r"`, `"terms"`). The function calculates nothing before all checks pass. A function also gives this error, with the name `"result"`, when the result is outside the finite range.

This example checks the name of the failed input:

```rust
use ricemath_plates_shells::{Error, Plate};

fn main() {
    let bad = Plate::new(-1.0_f64, 0.01, 0.3);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "e", .. })));
    println!("the error names the input e");
}
```

Printed result:

```text
the error names the input e
```

## Number types

Plain functions take `f64`; functions marked `native` also take `f32` directly. A generated `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; `name_ratio` takes integers and exact ratios. For example, `sphere_pressure(4.0_f64, 2.0)` and `sphere_pressure(4.0_f32, 2.0)` each give `[4.0, 4.0]`; `membrane::sphere_pressure_u(Measured::exact(4.0), Measured::exact(2.0))` gives two exact measured results; and `sphere_pressure_ratio(4_i32, 2_i32)` gives `[4.0, 4.0]`. A ratio result is exact when the listed formula uses only integer arithmetic and fits; otherwise inputs round once to `f64`. An integer that `f64` cannot hold is an error. See `docs/number-forms.tsv` for the list of forms.

```rust
use ricemath_plates_shells::sphere_pressure;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // The type of the inputs selects the type of the result: f32 here.
    let [n, _] = sphere_pressure(1.0e5_f32, 2.0)?;
    println!("{n:.1}");
    Ok(())
}
```

Printed result:

```text
100000.0
```

## Accuracy

The repository has a report with 50 lines: 25 function and method cases, each for `f64` and `f32` ([docs/validation-report.json](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/validation-report.json)). Each line gives the number of test rows, the rows that test an error, and the rows that a second reference also checks.
It also gives the largest difference to the reference, in units of rounding of the type, scaled to the row.
The references are mpmath at 60 digits, and numpy in `float64` for the Navier series. No reference calls this crate.
The largest difference is less than 8 units in all cases, except `cylinder_edge` (80.2 for `f64`, 59.0 for `f32`).
The crate makes no other accuracy claim.

## Numbers with an uncertainty

This section is optional. Everything above works without it, and the plain calls do not change. If you know the standard deviation of an input, give it as a measured number and get the result with its standard deviation. Each real input becomes one `Measured`, in the order of the plain function. The `Measured` type is the shared type of `ricemath-core` (`ricemath_core::measured`): the ricemath libraries share it, so a measured value from one library goes into another with no conversion. The plain call and the uncertain call side by side:

```rust
use ricemath_plates_shells::circular::circular_uniform_u;
use ricemath_plates_shells::uncertain::Measured;
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let plain = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
    let mplate = Plate::new_u(
        Measured::exact(210e9_f64),
        Measured::exact(0.01),
        Measured::exact(0.3),
    )?;
    let q = Measured::new(1e4, 500.0)?;
    let r = circular_uniform_u(
        &mplate,
        Edge::Clamped,
        Measured::exact(0.5),
        q,
        Measured::exact(0.25),
    )?;
    let w = r.w.map_err(|e| e.to_string())?;
    println!(
        "plain {:.6e}, uncertain {:.6e} +/- {:.6e}",
        plain[0], w.value, w.std_dev
    );
    Ok(())
}
```

Printed result:

```text
plain 2.856445e-4, uncertain 2.856445e-4 +/- 1.428223e-5
```

The value is the same in both calls. See the [guide](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and correlated inputs.

## Sources

- The methods are those of Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*. The book was not read for this crate.
- Each formula comes from the mathematics in the spec files of the repository: the plate equation, the Navier and Levy series, the balance of forces of a shell, and the decaying solution of a long cylinder.
- No code of another plate, shell or finite element program was read or copied. No content of a design code is used.
- mpmath and numpy gave reference values for the tests. Their source code was not read.

[PROVENANCE.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/PROVENANCE.md) gives the details, with a table of each citation and its "Read" column.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-08):** This release adds a C interface and bindings for other languages to the repository. See the Languages line at the top. The Python package `pyrmathplatesshells` and the JavaScript package `@ricemath/plates-shells` have the version 0.1.1 from 2026-12-12. Go, Perl and C are not in a package registry.
- **0.1.0 (2026-12-08):** First release of the Rust crate. It has the plate functions (circular, annular, Navier and Levy), the shell functions (pressure, domes and roofs), `cylinder_edge`, the types `Plate`, `Edge` and `Error`, and works with `f32` and `f64`. The only dependency is `libm`.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Measured array forms use the same field order as their plain functions:

- `annular_uniform_edges_u`, `annular_ring_u`: w (length), slope (rad), mr and mt (moment/length), qr (force/length).
- `circular_offcentre_u`: w (length), mr, mt and mrt (moment/length).
- `cylinder_edge_u`: w (length), slope (rad), mx (moment/length), qx (force/length).
- `levy_simply_supported_u`, `levy_clamped_u`, `levy_edges_uniform_u`, `levy_edges_hydrostatic_u`, `levy_edges_point_u`, `navier_uniform_u`, `navier_patch_u`, `navier_point_u`: w (length), mx, my and mxy (moment/length).

See [examples and precision](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/methods/uncertainty_rest.md).
