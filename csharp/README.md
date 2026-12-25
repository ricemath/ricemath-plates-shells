# C# and .NET plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

## Install

Use .NET 10 or later. The assembly is `RiceMath.PlatesShells`. It calls the C library `ricemath_plates_shells_capi` through source-generated P/Invoke and needs no other package.

```sh
dotnet add package RiceMath.PlatesShells --version 0.1.2
```

The package carries the C library for each platform under `runtimes/<rid>/native/`. The platforms are linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64. The platform win-arm64 is not built, because no workflow of this repository builds the C library for it; on win-arm64 set `RICEMATH_PLATES_SHELLS_LIB` to your own build. To use your own build of the C library, set the environment variable `RICEMATH_PLATES_SHELLS_LIB` to the full path of the file. On Linux the file is `libricemath_plates_shells_capi.so`. On macOS it is `libricemath_plates_shells_capi.dylib`. On Windows it is `ricemath_plates_shells_capi.dll`.

From a source checkout, build the C library and the assembly:

```sh
cargo build --offline --locked --release -p ricemath-plates-shells-capi
dotnet build csharp/src/RiceMath.PlatesShells.csproj
```

The loader uses the file named by `RICEMATH_PLATES_SHELLS_LIB`, then the library of the package, then the system search. When none works, the error message names the variable and the file name that it expected.

## Complete example

Save this as `Program.cs` in a console project that references the assembly:

```csharp
using RiceMath.PlatesShells;

var plate = new Plate(210e9, 0.01, 0.3);
Result5 result = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 1e4, 0.0);
Console.WriteLine($"w={result.W:F10} mr={result.Mr:F3}");
try
{
    PlatesShells.SpherePressure(100.0, -1.0);
}
catch (PlatesException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}");
}
```

Run it with the library path set:

```sh
RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" dotnet run
```

Output:

```text
w=0.0005078125 mr=203.125
InvalidInput: radius
```

Use one consistent system of units. With metres and newtons, deflection is in m, slope is dimensionless, bending moments per length are in N m/m, and shear and membrane forces per length are in N/m. Angles are in radians.

## Errors and result types

Every refusal of the C library throws `PlatesException`. Its `Kind` is the enum `ErrorKind`: `InvalidInput`, `NullPointer`, `Panic` or `UnknownError`. Its `Detail` holds `Code`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue`, `FoundValue`, `Field` and `Reason`. The optional numeric fields are valid when the matching bit of `Set` is present: 1, 2, 4, 8 and 16. `Field` names the faulty argument. The message holds the kind, the field and the reason. A status code of the C library is never returned to you as a number. A span of the wrong length throws `ArgumentException`. The process does not stop.

Each calculation has a `double` form and a `float` form. Use `Plate` with doubles or `PlateF32` with floats. `Result5` holds `W`, `Slope`, `Mr`, `Mt`, `Shear`. `Result4` holds `W`, `Slope`, `Mx`, `Qx`. `ResultMoments` holds `W`, `Mx`, `My`, `Mxy`. `Result2` holds `NMeridian`, `NHoop`. Float results have the suffix `F32`. All are `readonly record struct` types.

## Functions

All methods are static on `PlatesShells`. A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`, so an array works. `size`, `at`, `load` and `loads` have two entries; `patch` has four. The `terms` argument is a `uint`. The result is the requested partial sum.

### `Plate`

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**Inputs:**
- `e`: Young's modulus of the material, in a pressure unit such as pascals. It must be finite and more than 0.
- `h`: the thickness of the plate, in a length unit such as metres. It must be finite and more than 0.
- `nu`: Poisson's ratio, with no unit. It must be more than -1 and not more than 0.5.

**Result:** a `Plate` record struct with `E`, `H` and `Nu`. Use `new PlateF32(e, h, nu)` for floats.

**It fails when:** a later native calculation rejects the material inputs. Construction stores the values.

**Method:** stores the three material inputs; the native calculation computes rigidity.

### `CircularUniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `CircularPoint`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `p`: the total force at the centre, in a force unit. It must be finite.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `CircularPatch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure on the disk, in force on each area. It must be finite.
- `c`: the radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `AnnularUniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `q`: the pressure, in force on each area. It must be finite.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `AnnularInnerLoad`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `p`: the total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `NavierUniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `NavierPatch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure on the patch, in force on each area. It must be finite.
- `patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of the patch.

### `NavierPoint`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `p`: the force, in a force unit. It must be finite. It is a force and not a pressure.
- `load`: the point `[x, y]` where the force acts. It must be inside the plate.
- `at`: the point `[x, y]` where you want the result. It must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of one force.

### `LevySimplySupported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `LevyClamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `SpherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `CylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `ConePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `EllipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `TorusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `SphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Inputs:**
- `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `SphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Inputs:**
- `s`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `ConicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Inputs:**
- `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.

### `CylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Inputs:**
- `plate`: the wall material and thickness, from `new Plate(e, h, nu)`. Its thickness must be the thickness of the shell.
- `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite.
- `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

### `SeriesSumSt`

**In plain words:** Adds the terms of a series until a term is small next to the sum so far. Use it when you can write the terms of a sum as a function.

**Inputs:**
- `term`: a `Term` delegate. It gets the index of the term, counted from 0, and returns the term.
- `maxTerms`: the most terms to add. It must be at least 1.
- `relTol`: the relative size at which to stop. It must be finite and more than 0.

**Result:** `SeriesResult(Sum, Terms)`: the sum and the number of terms used. Terms and sum have no unit unless you give one.

**It fails when:** an input is not valid, a term is not finite, or the series does not stop within `maxTerms`. If your `term` throws, the solve stops and the same exception is thrown again in C#.

**Method:** It stops when the last term is at most `relTol` times the partial sum. This rule does not prove convergence.

### `SeriesSumAitken`

**In plain words:** Adds the terms of a series and speeds up the sum with Aitken's method. Use it when the plain sum is slow.

**Inputs:**
- `term`: a `Term` delegate that gets the index from 0.
- `maxTerms`: the most terms to add. It must be at least 3.
- `relTol`: the relative agreement at which to stop. It must be finite and more than 0.

**Result:** `SeriesResult(Sum, Terms)`.

**It fails when:** an input is not valid or the estimates do not agree within `maxTerms`. An exception of your `term` is thrown again in C#.

**Method:** Aitken delta-squared on the partial sums; it stops when two estimates agree within `relTol`.

### `Version`

No inputs. Returns the version of the C library as a `string`.

### `ErrorKind`

Takes an encoded error `int` of the C library and returns its `ErrorKind`. It is useful when you read a detail from another C caller.

### `ErrorKindName`

Takes an encoded error `int` of the C library and returns its name as a `string`.

All functions in the C header are callable. There are no unsupported C exports. The batch functions are available in Rust only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

## Edge pairs

`AnnularEdge` is `SimplySupported`, `Clamped`, `Guided` or `Free`. `LevyEdge` is `SimplySupported`, `Clamped` or `Free`. The edge span has two entries: `[inner, outer]` for a ring and `[lower, upper]` for a rectangle.

### `AnnularUniformEdges`

Call `AnnularUniformEdges(plate, edges, a, b, q, r)`. Both `Plate` with `double` and `PlateF32` with `float` overloads are available. The annular edge pair is [inner, outer]: SimplySupported, Clamped, Guided, Free. At least one edge must restrain deflection. Radii obey a > b > 0 and b <= r <= a; c is the ring radius in [b,a]. Pressure q has force/area units; p is total ring force. At the ring, shear is the outer-side limit.

Returns `Result5` (or `Result5F32`) in the consistent units described above. Invalid inputs throw `PlatesException`; the edge span must have exactly two entries. 

### `AnnularRing`

Call `AnnularRing(plate, edges, a, b, p, c, r)`. Both `Plate` with `double` and `PlateF32` with `float` overloads are available. The annular edge pair is [inner, outer]: SimplySupported, Clamped, Guided, Free. At least one edge must restrain deflection. Radii obey a > b > 0 and b <= r <= a; c is the ring radius in [b,a]. Pressure q has force/area units; p is total ring force. At the ring, shear is the outer-side limit.

Returns `Result5` (or `Result5F32`) in the consistent units described above. Invalid inputs throw `PlatesException`; the edge span must have exactly two entries. 

### `LevyEdgesUniform`

Call `LevyEdgesUniform(plate, edges, size, q, at, terms)`. Both `Plate` with `double` and `PlateF32` with `float` overloads are available. The Levy edge pair is [lower, upper] at y = -b/2 and b/2: SimplySupported, Clamped, Free. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Returns `ResultMoments` (or `ResultMomentsF32`) in the consistent units described above. Invalid inputs throw `PlatesException`; the edge span must have exactly two entries. 

### `LevyEdgesHydrostatic`

Call `LevyEdgesHydrostatic(plate, edges, size, q, at, terms)`. Both `Plate` with `double` and `PlateF32` with `float` overloads are available. The Levy edge pair is [lower, upper] at y = -b/2 and b/2: SimplySupported, Clamped, Free. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Returns `ResultMoments` (or `ResultMomentsF32`) in the consistent units described above. Invalid inputs throw `PlatesException`; the edge span must have exactly two entries. 

### `LevyEdgesPoint`

Call `LevyEdgesPoint(plate, edges, size, p, loadAt, at, terms)`. Both `Plate` with `double` and `PlateF32` with `float` overloads are available. The Levy edge pair is [lower, upper] at y = -b/2 and b/2: SimplySupported, Clamped, Free. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Returns `ResultMoments` (or `ResultMomentsF32`) in the consistent units described above. Invalid inputs throw `PlatesException`; the edge span must have exactly two entries. 


### `CircularOffcentre`

Call `CircularOffcentre(plate, edge, a, p, c, at, terms)`. Both `Plate` with `double` and `PlateF32` with `float` overloads are available. `edge` is `Edge.SimplySupported` or `Edge.Clamped`. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians, and the point must not be the load point. `terms` is 1 or more (use more when `r` is near `c`).

Returns `ResultOffcentre` (or `ResultOffcentreF32`) with `W`, `Mr`, `Mt` and `Mrt`. The result is four numbers: deflection `w`, radial moment `mr`, tangential moment `mt` and twisting moment `mrt`. With `c = 0` the values are those of the centre load. An invalid input gives the usual error of the language, and the message names the input. Invalid inputs throw `PlatesException`.

## Example in F#

```fsharp
open RiceMath.PlatesShells

let plate = Plate(210e9, 0.01, 0.3)
let result = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 1e4, 0.0)
printfn "w=%.10f mr=%.3f" result.W result.Mr
```

Output:

```text
w=0.0005078125 mr=203.125
```

## Example in Visual Basic

```vb
Imports RiceMath.PlatesShells

Module Example
    Sub Main()
        Dim plate As New Plate(210000000000.0, 0.01, 0.3)
        Dim result = PlatesShells.CircularUniform(plate, Edge.Clamped, 0.5, 10000.0, 0.0)
        Console.WriteLine("w=" & result.W.ToString("F10", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

Output:

```text
w=0.0005078125
```

## Numbers with an uncertainty

Plain calls do not change: the same signatures, the same result bits and the same errors. This section is for when you know a measured number only to within a standard deviation. Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md) first.

Each function of the plate and shell families has an overload with the same name. Give one `Measured(value, stdDev)` for each input, in the order of the plain call, and `MeasuredPlate` for the plate. `Measured.Exact(x)` is an input without uncertainty. The result has, for each output, `Value`, `StdDev` and `Gradient`. The value has the same bits as the plain result.

```csharp
using RiceMath.PlatesShells;

var plate = new MeasuredPlate(Measured.Exact(210e9), Measured.Exact(0.01), Measured.Exact(0.3));
Uncertain5 result = PlatesShells.CircularUniform(
    plate, Edge.Clamped, Measured.Exact(0.5), new Measured(1e4, 500.0), Measured.Exact(0.0));
Console.WriteLine($"w={result.W.Value:F10} std_dev={result.W.StdDev:F10}");
```

Output of the uncertain example:

```text
w=0.0005078125 std_dev=0.0000253906
```

The plain call of the same step is `PlatesShells.CircularUniform(new Plate(210e9, 0.01, 0.3), Edge.Clamped, 0.5, 1e4, 0.0)`. Both forms compile with `double` and `float` arguments and no overload is ambiguous.

A warning is not an error. When an input plus or minus 2 standard deviations leaves its range, you get the full result, and `Warnings` holds a text that names the input. `ToString()` shows it:

```text
Uncertain5[w=0.0005078124999999999 +/- 0, ...; warnings=[near_limit: input r is within 2 standard deviations of a limit of its range]]
```

An output that jumps across a place where the formula changes is not available. `IsAvailable` is false, and reading `Value`, `StdDev` or `Gradient` throws `PlatesException` of kind `Unavailable` with the reason. A negative, infinite or NaN standard deviation throws kind `BadStdDev`; a wrong correlation matrix throws kind `BadCorrelation`. For linked inputs use the method with the ending `Propagate`, for example `PlatesShells.SpherePressurePropagate(values, stdDevs, corr)`. It takes spans and a row-major correlation matrix; an empty span means independent inputs.

## Release notes

Version 0.1.2 gives the methods of the C API for .NET 10, in both number precisions, with error details and series callbacks.

More: [the C# page in the repository](https://github.com/ricemath/ricemath-plates-shells/tree/main/csharp)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
