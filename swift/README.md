# Swift plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. This package is for Swift 6 on Linux. It calls the C library of this project. The parts for iPhone and Mac are not in this release.

## Install

You need Swift 6 and Cargo. The package is not on a package index. Use the source of this repository:

1. Build the C library with Cargo. In a copy of this repository, run:

```sh
cargo build --release -p ricemath-plates-shells-capi
```

2. Add the `swift/` folder as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "/path/to/ricemath-plates-shells/swift"),
],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathPlatesShells", package: "swift")]),
]
```

3. Tell the linker where the C library is. On Linux the file is `libricemath_plates_shells_capi.so`. Build and run with:

```sh
swift build -Xlinker -L/path/to/ricemath-plates-shells/target/release \
    -Xlinker -rpath -Xlinker /path/to/ricemath-plates-shells/target/release
```

## Complete example

Save this as `main.swift` in your program:

```swift
import RiceMathPlatesShells

func rounded(_ x: Double, _ scale: Double) -> Double { Double(Int64(x * scale + 0.5)) / scale }

let plate = Plate(e: 210e9, h: 0.01, nu: 0.3)
do {
    let result = try PlatesShells.circularUniform(
        plate: plate, edge: .clamped, a: 0.5, q: 1e4, r: 0.0)
    print("w=\(rounded(result.w, 1e10)) mr=\(rounded(result.mr, 1e3))")
    let pressure = try PlatesShells.spherePressure(
        p: Measured(value: 100.0, stdDev: 1.0), radius: Measured(value: 2.0, stdDev: 0.01))
    let hoop = pressure.nHoop
    print("nHoop=\(hoop.value) stdDev=\(rounded(hoop.stdDev, 1e6)) note=\(hoop.note)")
    _ = try PlatesShells.spherePressure(p: 100.0, radius: -1.0)
} catch let error as PlatesError {
    print("\(error.kind): \(error.field)")
}
```

Output:

```text
w=0.0005078125 mr=203.125
nHoop=100.0 stdDev=1.118034 note=0
invalidInput: radius
```

Use one consistent system of units. With metres and newtons, deflection is in m, slope is dimensionless, bending moments per length are in N m/m, and shear and membrane forces per length are in N/m. Angles are in radians.

## Errors

Every call that can fail has `throws`. It throws a `PlatesError`. Its `kind` is an `ErrorKind`: `invalidInput`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`. Its `field` is the name of the input that the library refused. Its `reason` says why. Its `position` is the index of that input in the call, counted from 0, or `nil`. An array input must have the exact length that the table shows, or the call throws `invalidInput` with the name of the input.

## Numbers with an uncertainty

A call with `Measured` inputs takes a value and a standard deviation for each input. Use `Measured.exact(x)` for an input with no uncertainty. The result has a `MeasuredOut` for each output. Each one holds `value`, `stdDev` and `note`. A `note` of 0 means nothing to report. Read `PlatesShells.noteText(note:)` for the text of a note. A note of kind 1 means that an input is near a limit: the result is valid. A note of kind 2 means that no output is available: `value` and `stdDev` are not numbers, and `isAvailable` is false. A standard deviation that is negative or not a number throws `badStdDev`.

The calls whose name ends in `Propagate` take `value`, `stdDev` and an optional correlation matrix `corr`, a square array of arrays. They return a `Propagation` with `values`, `stdDevs`, `notes` and the `gradient`, row by row.

## Functions

Each function has a `Double` form and a `Float` form. Call them as `PlatesShells.name(...)`. The forms with `Measured` or `MeasuredF32` inputs are the uncertain forms. The `Float` and uncertain forms share one line of the table. Each result struct has `components`, the values as an array of `Double`. The library has no `bulk` or `batch` call.

<!-- functions:begin (written by tools/gen_swift.py) -->

| Function | Forms | Inputs with units | Result with unit |
|---|---|---|---|
| `circularUniform` | double, float, uncertain, uncertain float, propagate (`circularUniformPropagate`) | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularUniform` | double, float, uncertain, uncertain float, propagate (`annularUniformPropagate`) | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `b`: inner radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularInnerLoad` | double, float, uncertain, uncertain float, propagate (`annularInnerLoadPropagate`) | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `b`: inner radius or side (length); `p`: force on the inner edge (force unit); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `circularPoint` | double, float, uncertain, uncertain float, propagate (`circularPointPropagate`) | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `p`: force (force unit); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `circularPatch` | double, float, uncertain, uncertain float, propagate (`circularPatchPropagate`) | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `q`: pressure (force per area); `c`: load radius or width (length); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `cylinderEdge` | double, float | `plate`: plate of e, h, nu; `radius`: radius (length); `loads`: [moment, shear] (per length of circle); `x`: distance (length) | w (length), slope (radian), mx (moment per length), qx (force per length) |
| `sphericalDomeWeight` | double, float, uncertain, uncertain float, propagate (`sphericalDomeWeightPropagate`) | `g`: load (force per area); `radius`: radius (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `sphericalDomeSnow` | double, float, uncertain, uncertain float, propagate (`sphericalDomeSnowPropagate`) | `s`: load (force per area); `radius`: radius (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `conicalRoofWeight` | double, float, uncertain, uncertain float, propagate (`conicalRoofWeightPropagate`) | `g`: load (force per area); `alpha`: angle (radian); `s`: distance along the roof (length) | nMeridian, nHoop (force per length) |
| `levySimplySupported` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyClamped` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `spherePressure` | double, float, uncertain, uncertain float, propagate (`spherePressurePropagate`) | `p`: pressure (force per area); `radius`: radius (length) | nMeridian, nHoop (force per length) |
| `cylinderPressure` | double, float, uncertain, uncertain float, propagate (`cylinderPressurePropagate`) | `p`: pressure (force per area); `radius`: radius (length) | nMeridian, nHoop (force per length) |
| `conePressure` | double, float, uncertain, uncertain float, propagate (`conePressurePropagate`) | `p`: pressure (force per area); `alpha`: angle (radian); `r0`: distance (length) | nMeridian, nHoop (force per length) |
| `ellipsoidPressure` | double, float, uncertain, uncertain float, propagate (`ellipsoidPressurePropagate`) | `p`: pressure (force per area); `a`: radius or side (length); `b`: inner radius or side (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `torusPressure` | double, float, uncertain, uncertain float, propagate (`torusPressurePropagate`) | `p`: pressure (force per area); `a`: radius or side (length); `r0`: distance (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `navierUniform` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `navierPatch` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `patch`: patch, four numbers (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `navierPoint` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `p`: force (force unit); `load`: load point [x, y] (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `annularUniformEdges` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `a`: radius or side (length); `b`: inner radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularRing` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `a`: radius or side (length); `b`: inner radius or side (length); `p`: total force on the ring (force unit); `c`: ring radius (length); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `levyEdgesUniform` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyEdgesHydrostatic` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `q`: two pressures (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyEdgesPoint` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `p`: force (force unit); `loadAt`: load point [xi, eta] (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `circularOffcentre` | double, float | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `p`: force (force unit); `c`: load radius (length); `at`: point [r, theta] (length, radian); `terms`: number of terms (count) | w (length), mr, mt, mrt (moment per length) |
| `seriesSumSt` | series sum, method ST | `maxTerms`: most terms (count); `relTol`: relative tolerance (no unit); `term`: term function | sum (unit of the terms), terms (count) |
| `seriesSumAitken` | series sum, method A2 | `maxTerms`: most terms (count), at least 3; `relTol`: relative tolerance (no unit); `term`: term function | sum (unit of the terms), terms (count) |
| `version` | text | none | version text |
| `errorKind` | code | `code`: error code | error kind |
| `errorKindName` | code | `code`: error code | text |
| `noteText` | code | `note`: note code of a result | text |

Not in this language: `batch_kernel`, `cylinder_pressure_batch`, `sphere_pressure_batch`

### `circularUniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Swift call:** `circularUniform(plate: Plate, edge: Edge, a: Double, q: Double, r: Double)`

### `circularPoint`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Swift call:** `circularPoint(plate: Plate, edge: Edge, a: Double, p: Double, r: Double)`

### `circularPatch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Swift call:** `circularPatch(plate: Plate, edge: Edge, a: Double, q: Double, c: Double, r: Double)`

### `annularUniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Swift call:** `annularUniform(plate: Plate, edge: Edge, a: Double, b: Double, q: Double, r: Double)`

### `annularInnerLoad`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Swift call:** `annularInnerLoad(plate: Plate, edge: Edge, a: Double, b: Double, p: Double, r: Double)`

### `navierUniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Swift call:** `navierUniform(plate: Plate, size: [Double], q: Double, at: [Double], terms: Int = 41)`

### `navierPatch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Swift call:** `navierPatch(plate: Plate, size: [Double], q: Double, patch: [Double], at: [Double], terms: Int = 41)`

### `navierPoint`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Swift call:** `navierPoint(plate: Plate, size: [Double], p: Double, load: [Double], at: [Double], terms: Int = 41)`

### `levySimplySupported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Swift call:** `levySimplySupported(plate: Plate, size: [Double], q: Double, at: [Double], terms: Int = 41)`

### `levyClamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Swift call:** `levyClamped(plate: Plate, size: [Double], q: Double, at: [Double], terms: Int = 41)`

### `levyEdgesUniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**Swift call:** `levyEdgesUniform(plate: Plate, edges: [LevyEdge], size: [Double], q: Double, at: [Double], terms: Int = 41)`

### `levyEdgesHydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Swift call:** `levyEdgesHydrostatic(plate: Plate, edges: [LevyEdge], size: [Double], q: [Double], at: [Double], terms: Int = 41)`

### `levyEdgesPoint`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Swift call:** `levyEdgesPoint(plate: Plate, edges: [LevyEdge], size: [Double], p: Double, loadAt: [Double], at: [Double], terms: Int = 41)`

### `spherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Swift call:** `spherePressure(p: Double, radius: Double)`

### `cylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Swift call:** `cylinderPressure(p: Double, radius: Double)`

### `conePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Swift call:** `conePressure(p: Double, alpha: Double, r0: Double)`

### `ellipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Swift call:** `ellipsoidPressure(p: Double, a: Double, b: Double, phi: Double)`

### `torusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Swift call:** `torusPressure(p: Double, a: Double, r0: Double, phi: Double)`

### `sphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Swift call:** `sphericalDomeWeight(g: Double, radius: Double, phi: Double)`

### `sphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Swift call:** `sphericalDomeSnow(s: Double, radius: Double, phi: Double)`

### `conicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Swift call:** `conicalRoofWeight(g: Double, alpha: Double, s: Double)`

### `cylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Swift call:** `cylinderEdge(plate: Plate, radius: Double, loads: [Double], x: Double)`

### `seriesSumSt`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**Swift call:** `seriesSumSt(maxTerms: Int, relTol: Double, term: (Int) -> Double)`

### `seriesSumAitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**Swift call:** `seriesSumAitken(maxTerms: Int, relTol: Double, term: (Int) -> Double)`

### `annularUniformEdges`

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**Swift call:** `annularUniformEdges(plate: Plate, edges: [AnnularEdge], a: Double, b: Double, q: Double, r: Double)`

### `annularRing`

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Swift call:** `annularRing(plate: Plate, edges: [AnnularEdge], a: Double, b: Double, p: Double, c: Double, r: Double)`

### `circularOffcentre`

**In plain words:** Finds how a round plate bends under one force that is not at its centre.

**Swift call:** `circularOffcentre(plate: Plate, edge: Edge, a: Double, p: Double, c: Double, at: [Double], terms: Int = 41)`

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
