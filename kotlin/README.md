# Kotlin plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

The Kotlin package is a thin layer over the [Java package](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md). It adds named arguments, default arguments and results with field names. It does no calculation: each call goes to the Java package, and the Java package calls the C library.

## Install

Use the desktop or server JVM, Java 22 or later. The package does not run on Android.

```groovy
implementation 'com.ricemath:ricemath-plates-shells:0.1.2'
```

If the registry does not have this version, build it from the source:

Run these steps in a copy of this repository. You need `javac`, `kotlinc` and `cargo`.

```sh
cargo build --release -p ricemath-plates-shells-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java java/src/main/java/com/ricemath/platesshells/*.java
kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/platesshells/kotlin/*.kt
```

Put `build/java`, `build/kotlin` and `kotlin-stdlib.jar` on the class path. Set the system property `ricemath.plates-shells.lib` to the full path of the C library file. Run the program with native access enabled: `java --enable-native-access=ALL-UNNAMED -Dricemath.plates-shells.lib=target/release/libricemath_plates_shells_capi.so ...`. On Linux the file is `libricemath_plates_shells_capi.so`. On macOS it is `libricemath_plates_shells_capi.dylib`. On Windows it is `ricemath_plates_shells_capi.dll`. The environment variable `RICEMATH_PLATES_SHELLS_LIB` also works.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.platesshells.kotlin.Edge
import com.ricemath.platesshells.kotlin.Measured
import com.ricemath.platesshells.kotlin.MeasuredPlate
import com.ricemath.platesshells.kotlin.Plate
import com.ricemath.platesshells.kotlin.PlatesException
import com.ricemath.platesshells.kotlin.PlatesShells
import java.util.Locale

fun main() {
    val plate = Plate(e = 210e9, h = 0.01, nu = 0.3)
    val result = PlatesShells.circularUniform(
        plate = plate, edge = Edge.CLAMPED, a = 0.5, q = 1e4, r = 0.0,
    )
    println(String.format(Locale.ROOT, "w=%.10f mr=%.3f", result.w, result.mr))
    try {
        PlatesShells.spherePressure(p = 100.0, radius = -1.0)
    } catch (error: PlatesException) {
        println("${error.kind()}: ${error.detail().field()}")
    }
    val measured = MeasuredPlate(Measured(210e9, 2e9), Measured(0.01, 1e-4), Measured.exact(0.3))
    val uncertain = PlatesShells.circularUniform(
        plate = measured, edge = Edge.CLAMPED, a = Measured.exact(0.5),
        q = Measured(1e4, 100.0), r = Measured.exact(0.0),
    )
    println(String.format(Locale.ROOT, "w=%.6e +/- %.2e", uncertain.w.value, uncertain.w.stdDev))
    println("warnings=${uncertain.warnings.size}")
}
```

Compile and run it on Linux:

```sh
kotlinc -jvm-target 22 -cp build/java:build/kotlin Example.kt -d build/example
java --enable-native-access=ALL-UNNAMED -Dricemath.plates-shells.lib="$PWD/target/release/libricemath_plates_shells_capi.so" -cp build/java:build/kotlin:build/example:kotlin-stdlib.jar ExampleKt
```

Output:

```text
w=0.0005078125 mr=203.125
INVALID_INPUT: radius
w=5.078125e-04 +/- 1.68e-05
warnings=0
```

Use one consistent system of units. With metres and newtons, deflection is in m, slope is dimensionless, bending moments per length are in N m/m, and shear and membrane forces per length are in N/m. Angles are in radians.

## Errors and result types

Every failed call throws `PlatesException`. Its `kind()` is `INVALID_INPUT`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`; an uncertain call can also give `BAD_STD_DEV` or `BAD_CORRELATION`. Its `detail()` has the fields `field` and `reason`: `field` names the input that was wrong, and `reason` says why. In the example, `INVALID_INPUT: radius` means that the radius was not more than 0. An array with the wrong length throws `IllegalArgumentException`.

Each calculation has a `Double` form and a `Float` form. Use `Plate` with `Double` and `PlateF32` with `Float`. The results are data classes with field names: `Result5` has `w`, `slope`, `mr`, `mt`, `shear`; `Result4` has `w`, `slope`, `mx`, `qx`; `ResultMoments` has `w`, `mx`, `my`, `mxy`; `ResultOffcentre` has `w`, `mr`, `mt`, `mrt`; `Result2` has `nMeridian`, `nHoop`. The `Float` results have the ending `F32`.

## Numbers with an uncertainty

Give `Measured(value, stdDev)` for an input that you know only to some accuracy; `Measured.exact(value)` has a standard deviation of 0. The call then returns `Uncertain5` or `Uncertain2`. Each output has `value`, `stdDev` (the standard deviation, in the unit of the value) and `gradient`. The `value` is the same number as the plain result.

The note of an output tells you if you can trust it. A near-limit note means that an input is close to the end of its range: the result is valid, and `warnings` names the input. An output across a jump is not available: `isAvailable` is false, and reading `value` or `stdDev` throws `PlatesException`. A negative, infinite or NaN `stdDev` throws `PlatesException` of kind `BAD_STD_DEV`. The calls with the ending `Propagate` take arrays of values and standard deviations and an optional correlation matrix `corr`. The argument `terms` of the series calls has the default 41. See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

All calls are on the object `PlatesShells`. Array inputs are `DoubleArray` or `FloatArray`. `size`, `at`, `load` and `loads` have two entries; `patch` has four. The table has one line for each function; the `float` and uncertain forms share the line. The C library has no bulk call and no batch call. A C function that the Java package does not have is in `kotlin/not-in-this-package.tsv` with its reason.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Forms | Inputs with units | Result with unit |
|---|---|---|---|
| `annularUniformEdges` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `a`: radius or side (length); `b`: inner radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularRing` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `a`: radius or side (length); `b`: inner radius or side (length); `p`: force (force unit); `c`: load radius or width (length); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `levyEdgesUniform` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyEdgesHydrostatic` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `q`: two pressures (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyEdgesPoint` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `p`: force (force unit); `loadAt`: load point [xi, eta] (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `circularUniform` | double, float, propagate (`circularUniformPropagate`), uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularUniform` | double, float, propagate (`annularUniformPropagate`), uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `b`: inner radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularInnerLoad` | double, float, propagate (`annularInnerLoadPropagate`), uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `b`: inner radius or side (length); `p`: force on the inner edge (force unit); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `circularPoint` | double, float, propagate (`circularPointPropagate`), uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `p`: force (force unit); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `circularPatch` | double, float, propagate (`circularPatchPropagate`), uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `q`: pressure (force per area); `c`: load radius or width (length); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `cylinderEdge` | double, float | `plate`: plate of e, h, nu; `radius`: radius (length); `loads`: [moment, shear] (per length of circle); `x`: distance (length) | w (length), slope (radian), mx (moment per length), qx (force per length) |
| `sphericalDomeWeight` | double, float, propagate (`sphericalDomeWeightPropagate`), uncertain | `g`: load (force per area); `radius`: radius (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `sphericalDomeSnow` | double, float, propagate (`sphericalDomeSnowPropagate`), uncertain | `s`: load (force per area); `radius`: radius (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `conicalRoofWeight` | double, float, propagate (`conicalRoofWeightPropagate`), uncertain | `g`: load (force per area); `alpha`: angle (radian); `s`: distance along the roof (length) | nMeridian, nHoop (force per length) |
| `levySimplySupported` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyClamped` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `circularOffcentre` | double, float | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `p`: force (force unit); `c`: load radius or width (length); `at`: point [r, theta] (length, radian); `terms`: number of terms (count) | w (length), mr, mt, mrt (moment per length) |
| `spherePressure` | double, float, propagate (`spherePressurePropagate`), uncertain | `p`: pressure (force per area); `radius`: radius (length) | nMeridian, nHoop (force per length) |
| `cylinderPressure` | double, float, propagate (`cylinderPressurePropagate`), uncertain | `p`: pressure (force per area); `radius`: radius (length) | nMeridian, nHoop (force per length) |
| `conePressure` | double, float, propagate (`conePressurePropagate`), uncertain | `p`: pressure (force per area); `alpha`: angle (radian); `r0`: distance (length) | nMeridian, nHoop (force per length) |
| `ellipsoidPressure` | double, float, propagate (`ellipsoidPressurePropagate`), uncertain | `p`: pressure (force per area); `a`: radius or side (length); `b`: inner radius or side (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `torusPressure` | double, float, propagate (`torusPressurePropagate`), uncertain | `p`: pressure (force per area); `a`: radius or side (length); `r0`: distance (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `navierUniform` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `navierPatch` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `patch`: patch, four numbers (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `navierPoint` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `p`: force (force unit); `load`: load point [x, y] (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `version` | double | none | text |
| `errorKind` | double | `code`: error code | error kind |
| `errorKindName` | double | `code`: error code | text |
| `seriesSumSt` | double | `term`: term function; `maxTerms`: most terms (count); `relTol`: relative tolerance (no unit) | sum (unit of the terms), terms (count) |
| `seriesSumAitken` | double | `term`: term function; `maxTerms`: most terms (count); `relTol`: relative tolerance (no unit) | sum (unit of the terms), terms (count) |

### `circularUniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Kotlin call:** `PlatesShells.circularUniform(plate: Plate, edge: Edge, a: Double, q: Double, r: Double)`

### `circularPoint`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Kotlin call:** `PlatesShells.circularPoint(plate: Plate, edge: Edge, a: Double, p: Double, r: Double)`

### `circularPatch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Kotlin call:** `PlatesShells.circularPatch(plate: Plate, edge: Edge, a: Double, q: Double, c: Double, r: Double)`

### `annularUniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Kotlin call:** `PlatesShells.annularUniform(plate: Plate, edge: Edge, a: Double, b: Double, q: Double, r: Double)`

### `annularInnerLoad`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Kotlin call:** `PlatesShells.annularInnerLoad(plate: Plate, edge: Edge, a: Double, b: Double, p: Double, r: Double)`

### `navierUniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Kotlin call:** `PlatesShells.navierUniform(plate: Plate, size: DoubleArray, q: Double, at: DoubleArray, terms: Int)`

### `navierPatch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Kotlin call:** `PlatesShells.navierPatch(plate: Plate, size: DoubleArray, q: Double, patch: DoubleArray, at: DoubleArray, terms: Int)`

### `navierPoint`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Kotlin call:** `PlatesShells.navierPoint(plate: Plate, size: DoubleArray, p: Double, load: DoubleArray, at: DoubleArray, terms: Int)`

### `levySimplySupported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Kotlin call:** `PlatesShells.levySimplySupported(plate: Plate, size: DoubleArray, q: Double, at: DoubleArray, terms: Int)`

### `levyClamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Kotlin call:** `PlatesShells.levyClamped(plate: Plate, size: DoubleArray, q: Double, at: DoubleArray, terms: Int)`

### `levyEdgesUniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**Kotlin call:** `PlatesShells.levyEdgesUniform(plate: Plate, edges: Array<LevyEdge>, size: DoubleArray, q: Double, at: DoubleArray, terms: Int)`

### `levyEdgesHydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Kotlin call:** `PlatesShells.levyEdgesHydrostatic(plate: Plate, edges: Array<LevyEdge>, size: DoubleArray, q: DoubleArray, at: DoubleArray, terms: Int)`

### `levyEdgesPoint`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Kotlin call:** `PlatesShells.levyEdgesPoint(plate: Plate, edges: Array<LevyEdge>, size: DoubleArray, p: Double, loadAt: DoubleArray, at: DoubleArray, terms: Int)`

### `spherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Kotlin call:** `PlatesShells.spherePressure(p: Double, radius: Double)`

### `cylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Kotlin call:** `PlatesShells.cylinderPressure(p: Double, radius: Double)`

### `conePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Kotlin call:** `PlatesShells.conePressure(p: Double, alpha: Double, r0: Double)`

### `ellipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Kotlin call:** `PlatesShells.ellipsoidPressure(p: Double, a: Double, b: Double, phi: Double)`

### `torusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Kotlin call:** `PlatesShells.torusPressure(p: Double, a: Double, r0: Double, phi: Double)`

### `sphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Kotlin call:** `PlatesShells.sphericalDomeWeight(g: Double, radius: Double, phi: Double)`

### `sphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Kotlin call:** `PlatesShells.sphericalDomeSnow(s: Double, radius: Double, phi: Double)`

### `conicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Kotlin call:** `PlatesShells.conicalRoofWeight(g: Double, alpha: Double, s: Double)`

### `cylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Kotlin call:** `PlatesShells.cylinderEdge(plate: Plate, radius: Double, loads: DoubleArray, x: Double)`

### `seriesSumSt`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**Kotlin call:** `PlatesShells.seriesSumSt(term: (Long) -> Double, maxTerms: Int, relTol: Double)`

### `seriesSumAitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**Kotlin call:** `PlatesShells.seriesSumAitken(term: (Long) -> Double, maxTerms: Int, relTol: Double)`

### `annularUniformEdges`

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**Kotlin call:** `PlatesShells.annularUniformEdges(plate: Plate, edges: Array<AnnularEdge>, a: Double, b: Double, q: Double, r: Double)`

### `annularRing`

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Kotlin call:** `PlatesShells.annularRing(plate: Plate, edges: Array<AnnularEdge>, a: Double, b: Double, p: Double, c: Double, r: Double)`

### `circularOffcentre`

**In plain words:** Finds how a round plate bends under one force that is not at its centre.

**Kotlin call:** `PlatesShells.circularOffcentre(plate: Plate, edge: Edge, a: Double, p: Double, c: Double, at: DoubleArray, terms: Int)`

<!-- functions:end -->

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
