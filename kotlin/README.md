# Kotlin plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

PLACEHOLDER

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Forms | Inputs with units | Result with unit |
|---|---|---|---|
| `annularUniformEdges` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `a`: radius or side (length); `b`: inner radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularRing` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `a`: radius or side (length); `b`: inner radius or side (length); `p`: force (force unit); `c`: load radius or width (length); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `levyEdgesUniform` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyEdgesHydrostatic` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `q`: two pressures (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyEdgesPoint` | double, float | `plate`: plate of e, h, nu; `edges`: two edge codes; `size`: sides [a, b] (length); `p`: force (force unit); `loadAt`: load point [xi, eta] (length); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `circularUniform` | double, float, propagate, uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularUniform` | double, float, propagate, uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `b`: inner radius or side (length); `q`: pressure (force per area); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `annularInnerLoad` | double, float, propagate, uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `b`: inner radius or side (length); `p`: force on the inner edge (force unit); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `circularPoint` | double, float, propagate, uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `p`: force (force unit); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `circularPatch` | double, float, propagate, uncertain | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `q`: pressure (force per area); `c`: load radius or width (length); `r`: distance from the centre (length) | w (length), slope (radian), mr, mt (moment per length), shear (force per length) |
| `cylinderEdge` | double, float | `plate`: plate of e, h, nu; `radius`: radius (length); `loads`: [moment, shear] (per length of circle); `x`: distance (length) | w (length), slope (radian), mx (moment per length), qx (force per length) |
| `sphericalDomeWeight` | double, float, propagate, uncertain | `g`: load (force per area); `radius`: radius (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `sphericalDomeSnow` | double, float, propagate, uncertain | `s`: load (force per area); `radius`: radius (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `conicalRoofWeight` | double, float, propagate, uncertain | `g`: load (force per area); `alpha`: angle (radian); `s`: distance along the roof (length) | nMeridian, nHoop (force per length) |
| `levySimplySupported` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `levyClamped` | double, float | `plate`: plate of e, h, nu; `size`: sides [a, b] (length); `q`: pressure (force per area); `at`: point [x, y] (length); `terms`: number of terms (count) | w (length), mx, my, mxy (moment per length) |
| `circularOffcentre` | double, float | `plate`: plate of e, h, nu; `edge`: edge code (no unit); `a`: radius or side (length); `p`: force (force unit); `c`: load radius or width (length); `at`: point [r, theta] (length, radian); `terms`: number of terms (count) | w (length), mr, mt, mrt (moment per length) |
| `spherePressure` | double, float, propagate, uncertain | `p`: pressure (force per area); `radius`: radius (length) | nMeridian, nHoop (force per length) |
| `cylinderPressure` | double, float, propagate, uncertain | `p`: pressure (force per area); `radius`: radius (length) | nMeridian, nHoop (force per length) |
| `conePressure` | double, float, propagate, uncertain | `p`: pressure (force per area); `alpha`: angle (radian); `r0`: distance (length) | nMeridian, nHoop (force per length) |
| `ellipsoidPressure` | double, float, propagate, uncertain | `p`: pressure (force per area); `a`: radius or side (length); `b`: inner radius or side (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
| `torusPressure` | double, float, propagate, uncertain | `p`: pressure (force per area); `a`: radius or side (length); `r0`: distance (length); `phi`: angle (radian) | nMeridian, nHoop (force per length) |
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

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
