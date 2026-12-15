# ricemath-plates-shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1765 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

The crate is for Rust users. It follows Kirchhoff plate theory for plates and membrane theory for shells. It is a calculation library of pure mechanics. It is not a design tool.

- `f32` and `f64`: the type of the inputs selects the type of the result.
- `no_std` when the default feature `std` is off.
- No allocation.
- No unsafe code with the default features (`#![forbid(unsafe_code)]`).
- One dependency, `libm`, for all transcendental math: the results have the same bits on every platform.
- Every input is checked. A bad input gives an error, not a panic.

## Install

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

- Perl: `cpanm Math::RiceMath::PlatesShells` (CPAN). See [docs/perl.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md).
- Python: `pip install pyrmathplatesshells` (PyPI, version 0.1.1).
- JavaScript and TypeScript: `npm install @ricemath/plates-shells` (npm, version 0.1.1, Node 22 or later).
- Go: not released yet, so `go get` does not work yet. Build it from a checkout; [docs/go.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/go.md) shows how.
- C and Perl: in this repository, in no package registry. Build them from a checkout; see [docs/c-api.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) and [docs/perl.md](https://github.com/ricemath/ricemath-pl <<cut 36 chars by kit>>
- MATLAB and Octave: in this repository, not published. Build the functions from a checkout; see [docs/matlab.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)

## Quick start

This complete program calculates the centre deflection of a clamped round steel plate under an even pressure:

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    // Steel plate: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3.
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Clamped edge, radius 0.5 m, pressure 1e4 N/m^2, result at r = 0.25 m.
    let [w, slope, mr, mt, qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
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

| Item | What it gives | Stated range | Largest error `f64` | Largest error `f32` |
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

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | force per area (pressure) | Young's modulus of the material, in a pressure unit such as pascals. | It must be finite and more than 0. |
| `h` | `T` | length | the thickness of the plate, in a length unit such as metres. | It must be finite and more than 0. |
| `nu` | `T` | none | Poisson's ratio, with no unit. 5. | none |

- **Result:** `Result<Plate<T>, Error>`. The `Plate` has four public fields, all of type `T`: `e` (Young's modulus, pressure unit), `h` (thickness, length unit), `nu` (Poisson's ratio, no unit) and `d` (the flexural rigidity, force times le <<cut 6 chars by kit>>

- **Errors:** `Error::InvalidInput`. The field `name` holds the name of the first input that fails. It happens when: `e` or `h` is not finite or is not more than 0. It also fails when `nu` is not finite or is outside the range. It fails whe <<cut 117 chars by kit>>

  The type `Error` has one variant now: `Error::InvalidInput { name, reason }`. `name` is the name of the input (`&'static str`). `reason` says what is wrong (`&'static str`). `Error` prints with `Display` and works with `?` and `Box<dyn co <<cut 19 chars by kit>>

- **Example:**

```rust
us
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 44949 bytes)
