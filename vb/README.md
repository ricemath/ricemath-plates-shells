# Visual Basic plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

The Visual Basic package is VB.NET for .NET 10 or later. It has no code of its own: a Visual Basic program calls the assembly `RiceMath.PlatesShells` of the page [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md). VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md).

## Install

```sh
dotnet add package RiceMath.PlatesShells --version 0.1.2
```

If the registry does not have this version, build it from the source:

Use a project reference to the C# project and the built C library. Run these steps in a copy of this repository. You need `dotnet` and `cargo`.

```sh
cargo build --release -p ricemath-plates-shells-capi
dotnet add <your project> reference csharp/src/RiceMath.PlatesShells.csproj
```
Set the environment variable `RICEMATH_PLATES_SHELLS_LIB` to the full path of the C library file. On Linux the file is `target/release/libricemath_plates_shells_capi.so`. On macOS it is `target/release/libricemath_plates_shells_capi.dylib`. On Windows it is `target/release/ricemath_plates_shells_capi.dll`.

## Complete example

Save this as `Program.vb` in a console project that has the project reference:

```vb
Imports System.Globalization
Imports RiceMath.PlatesShells

Namespace Example
    Public Module Program
        Public Sub Main()
            Dim inv As CultureInfo = CultureInfo.InvariantCulture
            Dim plate As New Plate(210000000000.0, 0.01, 0.3)
            Dim result As Result5 = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 10000.0, 0.0)
            Console.WriteLine("w=" & result.W.ToString("F10", inv) & " mr=" & result.Mr.ToString("F3", inv))
            Try
                PlatesShells.SpherePressure(100.0, -1.0)
            Catch failure As PlatesException
                Console.WriteLine(failure.Kind.ToString() & ": " & failure.Field)
            End Try
            Dim spread As New MeasuredPlate(Measured.Exact(210000000000.0), Measured.Exact(0.01), Measured.Exact(0.3))
            Dim uncertain As Uncertain5 = PlatesShells.CircularUniform(
                spread, Edge.Clamped, Measured.Exact(0.5), New Measured(10000.0, 500.0), Measured.Exact(0.0))
            Console.WriteLine("w=" & uncertain.W.Value.ToString("F10", inv) & " std_dev=" & uncertain.W.StdDev.ToString("F10", inv))
        End Sub
    End Module
End Namespace
```

Run it with the library path set:

```sh
RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" dotnet run
```

Output:

```text
w=0.0005078125 mr=203.125
InvalidInput: radius
w=0.0005078125 std_dev=0.0000253906
```

Use one consistent system of units. With metres and newtons, deflection is in m, slope is dimensionless, bending moments per length are in N m/m, and shear and membrane forces per length are in N/m. Angles are in radians.

## Errors and result types

A refused input throws `PlatesException`. Catch it with `Try` and `Catch`. Its `Kind` is `InvalidInput`, `NullPointer`, `Panic` or `UnknownError`; a call with a standard deviation can also give `BadStdDev` or `BadCorrelation`. Its `Field` names the input that was wrong, and its `Reason` says why. In the example, `InvalidInput: radius` means that the radius was not more than 0.

Each calculation has a `Double` form and a `Single` form. Use `Plate` with `Double` and `PlateF32` with `Single`. `Result5` has `W`, `Slope`, `Mr`, `Mt`, `Shear`. `Result4` has `W`, `Slope`, `Mx`, `Qx`. `ResultMoments` has `W`, `Mx`, `My`, `Mxy`. `ResultOffcentre` has `W`, `Mr`, `Mt`, `Mrt`. `Result2` has `NMeridian`, `NHoop`. The `Single` results have the ending `F32`.

## Numbers with an uncertainty

Give `New Measured(value, stdDev)` for an input that you know only to some accuracy. `Measured.Exact(value)` has a standard deviation of 0. Give `MeasuredPlate` for the plate. The call then returns `Uncertain5` or `Uncertain2`. Each output has `Value`, `StdDev` (the standard deviation, in the unit of the value) and `Gradient`. The `Value` is the same number as the plain result. Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md) first.

The note of an output tells you if you can trust it. A near-limit text in `Warnings` means that an input is close to the end of its range: the result is valid, and the text names the input. An output across a jump is not available: `IsAvailable` is False, and reading `Value` or `StdDev` throws `PlatesException`. A negative, infinite or NaN standard deviation throws `PlatesException` of kind `BadStdDev`. For linked inputs use the call with the ending `Propagate`.

## Functions

All calls are `Shared` methods of `PlatesShells`. The table has one line for each function. The C# page has the same functions, with the same names and the same inputs. A slice is an array of `Double` or `Single`. `size`, `at`, `load` and `loads` have two entries; `patch` has four.

| Function | Call | What it does |
|---|---|---|
| `CircularUniform` | `PlatesShells.CircularUniform(...)` | Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load. |
| `CircularPoint` | `PlatesShells.CircularPoint(...)` | Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover. |
| `CircularPatch` | `PlatesShells.CircularPatch(...)` | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it. |
| `AnnularUniform` | `PlatesShells.AnnularUniform(...)` | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free. |
| `AnnularInnerLoad` | `PlatesShells.AnnularInnerLoad(...)` | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate. |
| `NavierUniform` | `PlatesShells.NavierUniform(...)` | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load. |
| `NavierPatch` | `PlatesShells.NavierPatch(...)` | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate. |
| `NavierPoint` | `PlatesShells.NavierPoint(...)` | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate. |
| `LevySimplySupported` | `PlatesShells.LevySimplySupported(...)` | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer. |
| `LevyClamped` | `PlatesShells.LevyClamped(...)` | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides. |
| `SpherePressure` | `PlatesShells.SpherePressure(...)` | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank. |
| `CylinderPressure` | `PlatesShells.CylinderPressure(...)` | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe. |
| `ConePressure` | `PlatesShells.ConePressure(...)` | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone. |
| `EllipsoidPressure` | `PlatesShells.EllipsoidPressure(...)` | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle. |
| `TorusPressure` | `PlatesShells.TorusPressure(...)` | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend. |
| `SphericalDomeWeight` | `PlatesShells.SphericalDomeWeight(...)` | Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top. |
| `SphericalDomeSnow` | `PlatesShells.SphericalDomeSnow(...)` | Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow. |
| `ConicalRoofWeight` | `PlatesShells.ConicalRoofWeight(...)` | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip. |
| `CylinderEdge` | `PlatesShells.CylinderEdge(...)` | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe. |
| `SeriesSumSt` | `PlatesShells.SeriesSumSt(...)` | Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges. |
| `SeriesSumAitken` | `PlatesShells.SeriesSumAitken(...)` | Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio. |
| `Version` | `PlatesShells.Version(...)` | See the page C# and .NET. |
| `ErrorKind` | `PlatesShells.ErrorKind(...)` | See the page C# and .NET. |
| `ErrorKindName` | `PlatesShells.ErrorKindName(...)` | See the page C# and .NET. |
| `AnnularUniformEdges` | `PlatesShells.AnnularUniformEdges(plate, edges, a, b, q, r)` | See the page C# and .NET. |
| `AnnularRing` | `PlatesShells.AnnularRing(plate, edges, a, b, p, c, r)` | See the page C# and .NET. |
| `LevyEdgesUniform` | `PlatesShells.LevyEdgesUniform(plate, edges, size, q, at, terms)` | See the page C# and .NET. |
| `LevyEdgesHydrostatic` | `PlatesShells.LevyEdgesHydrostatic(plate, edges, size, q, at, terms)` | Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel. |
| `LevyEdgesPoint` | `PlatesShells.LevyEdgesPoint(plate, edges, size, p, loadAt, at, terms)` | Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported. |
| `CircularOffcentre` | `PlatesShells.CircularOffcentre(plate, edge, a, p, c, at, terms)` | See the page C# and .NET. |

### `CircularUniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Visual Basic call:** `PlatesShells.CircularUniform(...)`

### `CircularPoint`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Visual Basic call:** `PlatesShells.CircularPoint(...)`

### `CircularPatch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Visual Basic call:** `PlatesShells.CircularPatch(...)`

### `AnnularUniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Visual Basic call:** `PlatesShells.AnnularUniform(...)`

### `AnnularInnerLoad`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Visual Basic call:** `PlatesShells.AnnularInnerLoad(...)`

### `NavierUniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Visual Basic call:** `PlatesShells.NavierUniform(...)`

### `NavierPatch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Visual Basic call:** `PlatesShells.NavierPatch(...)`

### `NavierPoint`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Visual Basic call:** `PlatesShells.NavierPoint(...)`

### `LevySimplySupported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Visual Basic call:** `PlatesShells.LevySimplySupported(...)`

### `LevyClamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Visual Basic call:** `PlatesShells.LevyClamped(...)`

### `SpherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Visual Basic call:** `PlatesShells.SpherePressure(...)`

### `CylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Visual Basic call:** `PlatesShells.CylinderPressure(...)`

### `ConePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Visual Basic call:** `PlatesShells.ConePressure(...)`

### `EllipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Visual Basic call:** `PlatesShells.EllipsoidPressure(...)`

### `TorusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Visual Basic call:** `PlatesShells.TorusPressure(...)`

### `SphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Visual Basic call:** `PlatesShells.SphericalDomeWeight(...)`

### `SphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Visual Basic call:** `PlatesShells.SphericalDomeSnow(...)`

### `ConicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Visual Basic call:** `PlatesShells.ConicalRoofWeight(...)`

### `CylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Visual Basic call:** `PlatesShells.CylinderEdge(...)`

### `SeriesSumSt`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**Visual Basic call:** `PlatesShells.SeriesSumSt(...)`

### `SeriesSumAitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**Visual Basic call:** `PlatesShells.SeriesSumAitken(...)`

### `LevyEdgesHydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Visual Basic call:** `PlatesShells.LevyEdgesHydrostatic(plate, edges, size, q, at, terms)`

### `LevyEdgesPoint`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Visual Basic call:** `PlatesShells.LevyEdgesPoint(plate, edges, size, p, loadAt, at, terms)`

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
