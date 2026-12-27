# Ada plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

## In plain words

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it.

The Ada package is a native Ada 2022 port of the Rust crate. It works with `Float` and `Long_Float`. It never raises an exception for a bad input: each function returns a result record that tells you if it failed.

**C library:** the plain calls are native Ada and do not use the C library. The package `Ricemath_Plates_Shells.Uncertain` (see "Numbers with an uncertainty") calls 13 functions of the C library, so a program that uses it must link the C library. A program that uses the package `Uncertain`, or a package that withs it, needs the C library: build the library with `cargo build --release --manifest-path capi/Cargo.toml`, then link it with `-L<path of target/release> -lricemath_plates_shells_capi`.

## Install

Get a copy of this repository. Then add the crate of the copy to your project. The crate name is the name in `ada/alire.toml`, and `--use` is the path of the folder `ada` in the copy:

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
alr with ricemath_plates_shells --use=<path of the copy>/ada
```

The crate is not in the Alire index yet. Always give `--use`.

Without Alire, build with `gprbuild` and use the project file `ada/ricemath_plates_shells.gpr` of the copy in your own project file:

```ada
with "ricemath-plates-shells/ada/ricemath_plates_shells";
```

You need a compiler for Ada 2022, such as GNAT 14 or newer.

## How to use it

The functions are in generic packages. Make one instance of each package for your floating type. The examples on this page use `Long_Float`:

```ada
with Ricemath_Plates_Shells; use Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Circular;
with Ricemath_Plates_Shells.Annular;
with Ricemath_Plates_Shells.Circular_Load;
with Ricemath_Plates_Shells.Cylinder_Edge;
with Ricemath_Plates_Shells.Dome;
with Ricemath_Plates_Shells.Levy;
with Ricemath_Plates_Shells.Membrane;
with Ricemath_Plates_Shells.Navier;

package Math       is new Generic_Float (Long_Float);
package Plates     is new Generic_Plate (Long_Float);
package Round      is new Circular (Long_Float, Plates);
package Annulus    is new Annular (Long_Float, Plates);
package Loads      is new Circular_Load (Long_Float, Plates, Math);
package Pipe       is new Cylinder_Edge (Long_Float, Plates, Math);
package Domes      is new Dome (Long_Float, Math);
package Plate_Levy is new Levy (Long_Float, Plates, Math);
package Shell      is new Membrane (Long_Float, Math);
package Series     is new Navier (Long_Float, Plates, Math);

Steel : constant Plates.Plate := Plates.New_Plate (210.0E9, 0.02, 0.3).Value;
```

`Real` in a call below is your floating type. `Support` has the value `Simply_Supported` or `Clamped`. `Pair` and `Quad` are arrays of 2 and 4 numbers, written `[x, y]`. `Count` is `Interfaces.Unsigned_32`. Check `Failed` of the result before you use `Value`.

Use one system of units for all inputs, for example newtons and metres. The results are then in the same system. Angles are in radians. Lengths and deflections use a length unit. Young's modulus and pressures use force on each area. Poisson's ratio and slopes have no unit. Plate moments are moments for each unit of length, so their unit is a force. Shear forces and membrane forces are forces for each unit of length. A point load and the load of `Annular_Inner_Load` are total forces. A dome weight is a force on each shell area. Snow is a force on each horizontal area.

Series functions take `Terms` from you and return that partial sum. They do not choose a tolerance for you.

## Errors

A function fails when an input is NaN, infinite or outside its range. The result record then has `Failed` set to True, and `Failure` holds the name of the input and the reason. The checks follow the order of the arguments, and the first fault is reported. Use `Message (R.Failure)` to get the text. For example: `invalid input e: must be finite and greater than 0`. This is the same text as the Rust crate gives.

## Functions

### `New_Plate`

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**Ada call:**

```ada
function New_Plate (E, H, Nu : Real) return Plate_Result;
```

**Inputs:**
- `E`: Young's modulus of the material, in a pressure unit such as pascals. It must be finite and more than 0.
- `H`: the thickness of the plate, in a length unit such as metres. It must be finite and more than 0.
- `Nu`: Poisson's ratio, with no unit. It must be more than -1 and not more than 0.5.

**Result:** a `Plate_Result`. If `Failed` is False, `Value` is a `Plate` that holds `E`, `H`, `Nu` and the flexural rigidity `D`. If it is True, `Failure` has the error.

**It fails when:** `e` or `h` is not finite or is not more than 0. It also fails when `nu` is not finite or is outside the range. It fails when the rigidity is too large or too small for the number type.

**Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.

**Example:**

```ada
Steel : constant Plates.Plate := Plates.New_Plate (210.0E9, 0.02, 0.3).Value;
```

### `Circular_Uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Ada call:**

```ada
function Circular_Uniform
  (Plate : Plates.Plate; Support : Edge; A, Q, R : Real)
  return Circular_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Support`: how the rim is held: simply supported or clamped.
- `A`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `Q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection.
- `R`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** Circular Result `Circular_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.



**Example:**

```ada
R : constant Round.Circular_Result :=
  Round.Circular_Uniform (Steel, Simply_Supported, 1.5, 10_000.0, 0.5);
```

### `Circular_Point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Ada call:**

```ada
function Circular_Point
  (Plate : Plates.Plate; Support : Edge; A, P, R : Real)
  return Load_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Support`: how the rim is held: simply supported or clamped.
- `A`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `P`: the total force at the centre, in a force unit. It must be finite.
- `R`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** Load Result `Load_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.



**Example:**

```ada
R : constant Loads.Load_Result :=
  Loads.Circular_Point (Steel, Clamped, 1.5, 5_000.0, 0.5);
```

### `Circular_Patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Ada call:**

```ada
function Circular_Patch
  (Plate : Plates.Plate; Support : Edge; A, Q, C, R : Real)
  return Load_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Support`: how the rim is held: simply supported or clamped.
- `A`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `Q`: the pressure on the disk, in force on each area. It must be finite.
- `C`: the radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`.
- `R`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** Load Result `Load_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.



**Example:**

```ada
R : constant Loads.Load_Result :=
  Loads.Circular_Patch (Steel, Clamped, 1.5, 10_000.0, 0.5, 0.25);
```

### `Circular_Offcentre`

**In plain words:** Finds how a round plate bends under one force that is not at its centre.

**Ada call:**

The function is in the package `Ricemath_Plates_Shells.Circular_Offcentre`. Make the package with the same three arguments as `Circular_Load`.

```ada
function Circular_Offcentre
  (Plate    : Plates.Plate;
   Support  : Edge;
   A, P, C  : Real;
   At_Point : Point;
   Terms    : Natural) return Offcentre_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Support`: how the rim is held: simply supported or clamped.
- `A`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `P`: the force, in force units. It must be finite.
- `C`: the distance of the force from the centre, in the same length unit. It must be from 0 up to but not including `A`.
- `At_Point`: the point of the result, `[R, Theta]`. `R` is the distance from the centre. It must be more than 0 and not more than `A`. `Theta` is the angle from the line of the force, in radians. It must be finite. The point must not be the point of the force.
- `Terms`: the last harmonic of the series. It must be at least 1. Use more terms when `R` is close to `C`.

**Result:** Offcentre Result `Offcentre_Result`; read `Failed` first. If it is False, `Value` has [w, mr, mt, mrt] (index from 0). If it is True, `Failure` has the error. With `C` equal to 0, the values are those of `Circular_Point`, and mrt is 0.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, `c` is outside 0 up to `a`, `at` is outside its limits or is the point of the force, or `terms` is 0.

**Method:** It uses a Fourier series in the angle. Each harmonic has a closed form that fits the edge condition.

**Example:**

```ada
R : constant Offcentre.Offcentre_Result :=
  Offcentre.Circular_Offcentre (Steel, Clamped, 1.5, 10_000.0, 0.6, [0.3, 1.0], 60);
```

### `Annular_Uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Ada call:**

```ada
function Annular_Uniform
  (Plate : Plates.Plate; Support : Edge; A, B, Q, R : Real)
  return Annular_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Support`: how the outer rim is held: simply supported or clamped.
- `A`: the outer radius, in a length unit. It must be finite and more than 0.
- `B`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `Q`: the pressure, in force on each area. It must be finite.
- `R`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** Annular Result `Annular_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a free inner edge.



**Example:**

```ada
R : constant Annulus.Annular_Result :=
  Annulus.Annular_Uniform (Steel, Simply_Supported, 1.5, 0.5, 10_000.0, 1.0);
```

### `Annular_Inner_Load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Ada call:**

```ada
function Annular_Inner_Load
  (Plate : Plates.Plate; Support : Edge; A, B, P, R : Real)
  return Annular_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Support`: how the outer rim is held: simply supported or clamped.
- `A`: the outer radius, in a length unit. It must be finite and more than 0.
- `B`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `P`: the total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length.
- `R`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** Annular Result `Annular_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.



**Example:**

```ada
R : constant Annulus.Annular_Result :=
  Annulus.Annular_Inner_Load (Steel, Clamped, 1.5, 0.5, 5_000.0, 1.0);
```

### `Navier_Uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Ada call:**

```ada
function Navier_Uniform
  (P : Plates.Plate; Size : Pair; Q : Real; At_Point : Pair; Terms : Count)
  return Navier_Result;
```

**Inputs:**
- `P`: the plate from `New_Plate`.
- `Size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `Q`: the pressure, in force on each area. It must be finite.
- `At_Point`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** Navier Result `Navier_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.



**Example:**

```ada
R : constant Series.Navier_Result :=
  Series.Navier_Uniform (Steel, [2.0, 1.0], 5_000.0, [1.0, 0.5], 49);
```

### `Navier_Patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Ada call:**

```ada
function Navier_Patch
  (P : Plates.Plate; Size : Pair; Q : Real; Patch : Quad; At_Point : Pair; Terms : Count)
  return Navier_Result;
```

**Inputs:**
- `P`: the plate from `New_Plate`.
- `Size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `Q`: the pressure on the patch, in force on each area. It must be finite.
- `Patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate.
- `At_Point`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more.

**Result:** Navier Result `Navier_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of the patch.



**Example:**

```ada
R : constant Series.Navier_Result :=
  Series.Navier_Patch (Steel, [2.0, 1.0], 5_000.0, [1.0, 0.5, 0.4, 0.2], [1.0, 0.5], 49);
```

### `Navier_Point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Ada call:**

```ada
function Navier_Point
  (P : Plates.Plate; Size : Pair; Pf : Real; Load : Pair; At_Point : Pair; Terms : Count)
  return Navier_Result;
```

**Inputs:**
- `P`: the plate from `New_Plate`.
- `Size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `Pf`: the force, in a force unit. It must be finite. It is a force and not a pressure.
- `Load`: the point `[x, y]` where the force acts. It must be inside the plate.
- `At_Point`: the point `[x, y]` where you want the result. It must be inside the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** Navier Result `Navier_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of one force.



**Example:**

```ada
R : constant Series.Navier_Result :=
  Series.Navier_Point (Steel, [2.0, 1.0], 1_000.0, [1.0, 0.5], [0.8, 0.5], 99);
```

### `Levy_Simply_Supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Ada call:**

```ada
function Levy_Simply_Supported
  (P : Plates.Plate; Size : Pair; Q : Real; At_Point : Pair; Terms : Count)
  return Levy_Result;
```

**Inputs:**
- `P`: the plate from `New_Plate`.
- `Size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `Q`: the pressure, in force on each area. It must be finite.
- `At_Point`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more.

**Result:** Levy Result `Levy_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.



**Example:**

```ada
R : constant Plate_Levy.Levy_Result :=
  Plate_Levy.Levy_Simply_Supported (Steel, [2.0, 1.0], 5_000.0, [1.0, 0.0], 9);
```

### `Levy_Clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Ada call:**

```ada
function Levy_Clamped
  (P : Plates.Plate; Size : Pair; Q : Real; At_Point : Pair; Terms : Count)
  return Levy_Result;
```

**Inputs:**
- `P`: the plate from `New_Plate`.
- `Size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`.
- `Q`: the pressure, in force on each area. It must be finite.
- `At_Point`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more.

**Result:** Levy Result `Levy_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.



**Example:**

```ada
R : constant Plate_Levy.Levy_Result :=
  Plate_Levy.Levy_Clamped (Steel, [2.0, 1.0], 5_000.0, [1.0, 0.0], 9);
```

### `Levy_Edges_Uniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**Ada call:**

```ada
function Levy_Edges_Uniform
  (Plate : Plates.Plate; Edges : Levy_Edge_Pair; Size : Pair; Q : Real;
   At_Point : Pair; Terms : Natural) return Levy_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Edges`: the support of the two edges at `y = -b/2` and `y = b/2`, as `Levy_Edge_Pair`: `Simply_Supported_Edge`, `Clamped_Edge` or `Free_Edge`. The edges at `x = 0` and `x = a` are simply supported.
- `Size`: the two side lengths `[a, b]`, in one length unit. Each must be finite and more than 0.
- `Q`: the even pressure, in force on each area. It must be finite.
- `At_Point`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more.

**Result:** Levy Result `Levy_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0): the deflection (a length) and the moments for each unit of length, as the partial sum of the series. If it is True, `Failure` has the error.

**It fails when:** a value is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order: `size`, `q`, `at`, `terms`. The name `result` is used when the equations are singular or the sum is not finite.

**Method:** It adds the terms of a Levy series in `x` and solves the shape across `y` for each term, with the edge conditions that you choose.

**Example:**

```ada
package Levy_Edges is new Ricemath_Plates_Shells.Levy_Edges (Long_Float, Plates);
use Levy_Edges;
Plate : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
Edges : constant Levy_Edge_Pair := [Clamped_Edge, Free_Edge];
R : constant Levy_Result :=
  Levy_Edges.Levy_Edges_Uniform (Plate, Edges, [2.0, 3.0], 1.0, [1.0, 0.0], 21);
--  R.Value (0) is about 0.1271466928 for these inputs.
```

### `Levy_Edges_Hydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Ada call:**

```ada
function Levy_Edges_Hydrostatic
  (Plate : Plates.Plate; Edges : Levy_Edge_Pair; Size : Pair; Q : Pair;
   At_Point : Pair; Terms : Natural) return Levy_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Edges`: the support of the two edges at `y = -b/2` and `y = b/2`, as `Levy_Edge_Pair`: `Simply_Supported_Edge`, `Clamped_Edge` or `Free_Edge`. The edges at `x = 0` and `x = a` are simply supported.
- `Size`: the two side lengths `[a, b]`, in one length unit. Each must be finite and more than 0.
- `Q`: the pressure `[q_lo, q_hi]` at `y = -b/2` and at `y = b/2`. The pressure changes in a straight line between them. Both must be finite.
- `At_Point`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more.

**Result:** Levy Result `Levy_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0): the deflection (a length) and the moments for each unit of length, as the partial sum of the series. If it is True, `Failure` has the error.

**It fails when:** a value is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order: `size`, `q`, `at`, `terms`. The name `result` is used when the equations are singular or the sum is not finite.

**Method:** It adds the terms of a Levy series in `x` and solves the shape across `y` for each term, with the edge conditions that you choose.

**Example:**

```ada
package Levy_Edges is new Ricemath_Plates_Shells.Levy_Edges (Long_Float, Plates);
use Levy_Edges;
Plate : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
Edges : constant Levy_Edge_Pair := [Clamped_Edge, Free_Edge];
R : constant Levy_Result :=
  Levy_Edges.Levy_Edges_Hydrostatic (Plate, Edges, [2.0, 3.0], [1.0, 2.0], [1.0, 0.0], 21);
--  R.Value (0) is about 0.2025362161 for these inputs.
```

### `Levy_Edges_Point`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Ada call:**

```ada
function Levy_Edges_Point
  (Plate : Plates.Plate; Edges : Levy_Edge_Pair; Size : Pair; P : Real;
   Load_At : Pair; At_Point : Pair; Terms : Natural) return Levy_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Edges`: the support of the two edges at `y = -b/2` and `y = b/2`, as `Levy_Edge_Pair`: `Simply_Supported_Edge`, `Clamped_Edge` or `Free_Edge`. The edges at `x = 0` and `x = a` are simply supported.
- `Size`: the two side lengths `[a, b]`, in one length unit. Each must be finite and more than 0.
- `P`: the force that pushes on one spot, in a force unit. It must be finite.
- `Load_At`: the place `[xi, eta]` of the force. `xi` runs from 0 to `a`. `eta` is inside `(-b/2, b/2)`, measured from the middle.
- `At_Point`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `Terms`: how many terms of the series to add. It must be 1 or more.

**Result:** Levy Result `Levy_Result`; read `Failed` first. If it is False, `Value` has [w, mx, my, mxy] (index from 0): the deflection (a length) and the moments for each unit of length, as the partial sum of the series. If it is True, `Failure` has the error. The moments are infinite at the place of the force: do not ask for them there.

**It fails when:** a value is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order: `size`, `p`, `load_at`, `at`, `terms`. The name `result` is used when the equations are singular or the sum is not finite.

**Method:** It adds the terms of a Levy series in `x` and solves the shape across `y` for each term, with the edge conditions that you choose.

**Example:**

```ada
package Levy_Edges is new Ricemath_Plates_Shells.Levy_Edges (Long_Float, Plates);
use Levy_Edges;
Plate : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
Edges : constant Levy_Edge_Pair := [Clamped_Edge, Free_Edge];
R : constant Levy_Result :=
  Levy_Edges.Levy_Edges_Point (Plate, Edges, [2.0, 3.0], 1.0, [1.0, 0.3], [1.0, 0.0], 21);
--  R.Value (0) is about 0.0529118730 for these inputs.
```

### `Sphere_Pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Ada call:**

```ada
function Sphere_Pressure
  (P, Radius : Real)
  return Membrane_Result;
```

**Inputs:**
- `P`: the inner pressure, in force on each area. It must be finite.
- `Radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** Membrane Result `Membrane_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.



**Example:**

```ada
R : constant Shell.Membrane_Result :=
  Shell.Sphere_Pressure (200_000.0, 2.0);
```

### `Cylinder_Pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Ada call:**

```ada
function Cylinder_Pressure
  (P, Radius : Real)
  return Membrane_Result;
```

**Inputs:**
- `P`: the inner pressure, in force on each area. It must be finite.
- `Radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** Membrane Result `Membrane_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.



**Example:**

```ada
R : constant Shell.Membrane_Result :=
  Shell.Cylinder_Pressure (200_000.0, 2.0);
```

### `Cone_Pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Ada call:**

```ada
function Cone_Pressure
  (P, Alpha, R0 : Real)
  return Membrane_Result;
```

**Inputs:**
- `P`: the inner pressure, in force on each area. It must be finite.
- `Alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `R0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** Membrane Result `Membrane_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.



**Example:**

```ada
R : constant Shell.Membrane_Result :=
  Shell.Cone_Pressure (200_000.0, 0.5, 1.0);
```

### `Ellipsoid_Pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Ada call:**

```ada
function Ellipsoid_Pressure
  (P, A, B, Phi : Real)
  return Membrane_Result;
```

**Inputs:**
- `P`: the inner pressure, in force on each area. It must be finite.
- `A`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `B`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `Phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** Membrane Result `Membrane_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.



**Example:**

```ada
R : constant Shell.Membrane_Result :=
  Shell.Ellipsoid_Pressure (200_000.0, 2.0, 1.0, 0.5);
```

### `Torus_Pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Ada call:**

```ada
function Torus_Pressure
  (P, A, R0, Phi : Real)
  return Membrane_Result;
```

**Inputs:**
- `P`: the inner pressure, in force on each area. It must be finite.
- `A`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `R0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `Phi`: the angle round the tube, in radians. It must be finite.

**Result:** Membrane Result `Membrane_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.



**Example:**

```ada
R : constant Shell.Membrane_Result :=
  Shell.Torus_Pressure (200_000.0, 0.5, 2.0, 0.5);
```

### `Spherical_Dome_Weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Ada call:**

```ada
function Spherical_Dome_Weight
  (G, Radius, Phi : Real)
  return Dome_Result;
```

**Inputs:**
- `G`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `Radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `Phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** Dome Result `Dome_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.



**Example:**

```ada
R : constant Domes.Dome_Result :=
  Domes.Spherical_Dome_Weight (1_000.0, 5.0, 0.5);
```

### `Spherical_Dome_Snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Ada call:**

```ada
function Spherical_Dome_Snow
  (S, Radius, Phi : Real)
  return Dome_Result;
```

**Inputs:**
- `S`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `Radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `Phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** Dome Result `Dome_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.



**Example:**

```ada
R : constant Domes.Dome_Result :=
  Domes.Spherical_Dome_Snow (800.0, 5.0, 0.5);
```

### `Conical_Roof_Weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Ada call:**

```ada
function Conical_Roof_Weight
  (G, Alpha, S : Real)
  return Dome_Result;
```

**Inputs:**
- `G`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `Alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `S`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** Dome Result `Dome_Result`; read `Failed` first. If it is False, `Value` has [meridian, hoop] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.



**Example:**

```ada
R : constant Domes.Dome_Result :=
  Domes.Conical_Roof_Weight (1_000.0, 0.5, 3.0);
```

### `Cylinder_Edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Ada call:**

```ada
function Cylinder_Edge
  (Plate : Plates.Plate; Radius, M0, Q0, X : Real)
  return Edge_Result;
```

**Inputs:**
- `Plate`: the wall material and thickness, from `New_Plate`. Its thickness must be the thickness of the shell.
- `Radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `M0`: the bending moment on the end, for each length of the circle. It must be finite.
- `Q0`: the shear force on the end, for each length of the circle. It must be finite.
- `M0`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** Edge Result `Edge_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mx, qx] (index from 0). If it is True, `Failure` has the error.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.



**Example:**

```ada
R : constant Pipe.Edge_Result :=
  Pipe.Cylinder_Edge (Steel, 1.0, 1_000.0, 500.0, 0.2);
```

### `Series_Sum_St`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**Ada call:**

```ada
generic
   type Real is digits <>;
   with package Math is new Generic_Float (Real);
   with function Term (K : Interfaces.Unsigned_32) return Real;
package Ricemath_Plates_Shells.Convergence is
   function Series_Sum_St
     (Max_Terms : Interfaces.Unsigned_32; Rel_Tol : Real)
      return Sum_Result;
```

**Inputs:**
- `Max_Terms`: the most terms to add. It must be 1 or more.
- `Rel_Tol`: the relative size of the last term at which to stop. It has no unit. It must be finite and more than 0.
- `Term`: the generic function that gives the term with index `K`, counted from 0. The terms have no unit. Each term and the sum must be finite. An exception of `Term` goes to the caller unchanged.

**Result:** Sum Result `Sum_Result`; read `Failed` first. If it is False, `Sum` has the sum and `Terms` has the number of terms used. If it is True, `Failure` has the error.

**It fails when:** `rel_tol` is not finite or not more than 0. It also fails when `max_terms` is 0, when a term or the sum is not finite, or when the stop rule does not hold within `max_terms` terms (the name is then `max_terms`).

**Method:** It stops after term `k` when `abs (term) <= rel_tol * abs (sum)`. This is not a test of convergence: a slow divergent series such as the harmonic series can stop it. Check convergence yourself.

**Example:**

```ada
R : constant Geometric.Sum_Result := Geometric.Series_Sum_St (200, 1.0E-4);
--  R.Failed is False, R.Sum is 1.9998779296875 and R.Terms is 14
--  for the terms 0.5**K. Tested for Float and Long_Float.
```

### `Series_Sum_Aitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**Ada call:**

```ada
function Series_Sum_Aitken
  (Max_Terms : Interfaces.Unsigned_32; Rel_Tol : Real)
   return Sum_Result;
```

**Inputs:**
- `Max_Terms`: the most terms to add. It must be 3 or more.
- `Rel_Tol`: the relative difference of two guesses at which to stop. It has no unit. It must be finite and more than 0.
- `Term`: the generic function of the package, as for `Series_Sum_St`.

**Result:** Sum Result `Sum_Result`; read `Failed` first. If it is False, `Sum` has the extrapolated sum and `Terms` has the number of terms used. If it is True, `Failure` has the error.

**It fails when:** `rel_tol` is not finite or not more than 0. It also fails when `max_terms` is less than 3, when a term, the sum or the extrapolated sum is not finite, or when two guesses do not agree within `max_terms` terms.

**Method:** The guess from the partial sums `p(n-2)`, `p(n-1)`, `p(n)` is `p(n) - (p(n) - p(n-1))**2 / (p(n) - 2 p(n-1) + p(n-2))`. It stops when two guesses agree to `rel_tol`. It is exact for a geometric sequence of partial sums.

**Example:**

```ada
R : constant Geometric.Sum_Result := Geometric.Series_Sum_Aitken (200, 1.0E-4);
--  R.Failed is False, R.Sum is 2.0 and R.Terms is 4 for the terms 0.5**K.
```

### `Annular_Uniform_Edges`

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**Ada call:**

```ada
function Annular_Uniform_Edges
  (Plate : Plates.Plate; Edges : Edge_Pair; A, B, Q, R : Real)
  return Edge_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Edges`: the support of the edges, as `Edge_Pair` in the order `[inner, outer]`: `Simply_Supported_Edge`, `Clamped_Edge`, `Guided_Edge` or `Free_Edge`. At least one edge must be simply supported or clamped.
- `A`: the outer radius, in a length unit. It must be finite and more than 0.
- `B`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `Q`: the pressure, in force on each area. It must be finite.
- `R`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** Edge Result `Edge_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0): the deflection (a length), the slope (radians), the radial and tangential moments for each unit of length, and the shear force for each unit of length. If it is True, `Failure` has the error.

**It fails when:** a value is not finite, no edge is simply supported or clamped, `b` is not less than `a`, or `r` is outside `b` to `a`. The checks run in this order: `edges`, `a`, `b`, `q`, `r`. The name `result` is used when the equations are singular or a number is not finite.

**Method:** It integrates the radial plate equation of the ring and solves four edge conditions, two on each rim.

**Example:**

```ada
package Annular_Edges is new Ricemath_Plates_Shells.Annular_Edges (Long_Float, Plates);
use Annular_Edges;
Plate : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
Edges : constant Edge_Pair := [Clamped_Edge, Free_Edge];
R : constant Edge_Result :=
  Annular_Edges.Annular_Uniform_Edges (Plate, Edges, 1.0, 0.2, 1.0, 0.5);
--  R.Value (0) is about 0.0132129412 for these inputs.
```

### `Annular_Ring`

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Ada call:**

```ada
function Annular_Ring
  (Plate : Plates.Plate; Edges : Edge_Pair; A, B, P, C, R : Real)
  return Edge_Result;
```

**Inputs:**
- `Plate`: the plate from `New_Plate`.
- `Edges`: the support of the edges, as `Edge_Pair` in the order `[inner, outer]`: `Simply_Supported_Edge`, `Clamped_Edge`, `Guided_Edge` or `Free_Edge`. At least one edge must be simply supported or clamped.
- `A`: the outer radius, in a length unit. It must be finite and more than 0.
- `B`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `P`: the total force on the ring, in a force unit. It must be finite.
- `C`: the radius of the ring. It must be from `b` to `a`.
- `R`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** Edge Result `Edge_Result`; read `Failed` first. If it is False, `Value` has [w, slope, mr, mt, qr] (index from 0): the deflection (a length), the slope (radians), the radial and tangential moments for each unit of length, and the shear force for each unit of length. If it is True, `Failure` has the error. At `r` equal to `c` the shear force is the limit from the outer side.

**It fails when:** a value is not finite, no edge is simply supported or clamped, `b` is not less than `a`, or `c` or `r` is outside `b` to `a`. The checks run in this order: `edges`, `a`, `b`, `p`, `c`, `r`. The name `result` is used when the equations are singular or a number is not finite.

**Method:** It integrates the radial plate equation with the jump of the shear force at the ring and solves four edge conditions.

**Example:**

```ada
package Annular_Edges is new Ricemath_Plates_Shells.Annular_Edges (Long_Float, Plates);
use Annular_Edges;
Plate : constant Plates.Plate := Plates.New_Plate (12.0, 1.0, 0.3).Value;
Edges : constant Edge_Pair := [Clamped_Edge, Free_Edge];
R : constant Edge_Result :=
  Annular_Edges.Annular_Ring (Plate, Edges, 1.0, 0.2, 1.0, 0.6, 0.5);
--  R.Value (0) is about 0.0037226879 for these inputs.
```

## Example program

The program below is `ada/examples/plates_example.adb`. It makes a steel plate, solves three problems and shows one error. Build it with `gprbuild -P ada/examples/plates_example.gpr` and run `plates_example_main`.

<!-- example code: ada/examples/plates_example.adb -->
```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Plates_Shells;
with Ricemath_Plates_Shells.Generic_Float;
with Ricemath_Plates_Shells.Circular;
with Ricemath_Plates_Shells.Membrane;
with Ricemath_Plates_Shells.Navier;

package body Plates_Example is
   use Ricemath_Plates_Shells;

   package Math is new Generic_Float (Long_Float);
   package Plates is new Generic_Plate (Long_Float);
   package Round is new Circular (Long_Float, Plates);
   package Shell is new Membrane (Long_Float, Math);
   package Series is new Navier (Long_Float, Plates, Math);

   function Num (X : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 9, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Num;

   procedure Run (Put : not null access procedure (Text : String)) is
      Steel : constant Plates.Plate_Result := Plates.New_Plate (210.0E9, 0.02, 0.3);
      Bad   : constant Plates.Plate_Result := Plates.New_Plate (0.0, 0.02, 0.3);
   begin
      declare
         Disc : constant Round.Circular_Result :=
           Round.Circular_Uniform (Steel.Value, Simply_Supported, 1.5, 10_000.0, 0.0);
         Tank : constant Shell.Membrane_Result := Shell.Sphere_Pressure (200_000.0, 2.0);
         Slab : constant Series.Navier_Result :=
           Series.Navier_Uniform (Steel.Value, [2.0, 1.0], 5_000.0, [1.0, 0.5], 49);
      begin
         Put ("Disc deflection at the centre: " & Num (Disc.Value (0)));
         Put ("Sphere membrane force: " & Num (Tank.Value (0)) & " " & Num (Tank.Value (1)));
         Put ("Slab deflection at the centre: " & Num (Slab.Value (0)));
      end;
      if Bad.Failed then
         Put ("Error: " & Message (Bad.Failure));
      end if;
   end Run;
end Plates_Example;
```

The program prints this text:

<!-- expected output of ada/examples/plates_example.adb -->
```text
Disc deflection at the centre: 0.020961914
Sphere membrane force: 200000.000000000 200000.000000000
Slab deflection at the centre: 0.000329182
Error: invalid input e: must be finite and greater than 0
```

## Numbers with an uncertainty

This section is for a later time. The plain calls above do not change: same names, same types, same results, and a program that does not use uncertainty never uses this package.

The package `Ricemath_Plates_Shells.Uncertain` has a function with the same name for each function that has a number input (`Circular_Uniform`, `Circular_Point`, `Circular_Patch`, `Annular_Uniform`, `Annular_Inner_Load`, the six shell membrane functions and the three dome functions). Give a `Measured` (`Value`, `Std_Dev`) for each number, in the order of the plain function. A plate is a `Measured_Plate`. The package calls the C functions with the ending `_propagate`, so a program that uses it links the C library.

```ada
Plain : constant Membrane_Result := Sphere_Pressure (3.0, 2.0);
Unc   : constant Uncertain_Result :=
  Sphere_Pressure ((Value => 3.0, Std_Dev => 0.1), Exact (2.0));
--  Value (Unc, 1) has the same bits as Plain.Value (0).
--  Std_Dev (Unc, 1) is the standard deviation of the first output.
```

`Corr` is an optional last argument: a square correlation matrix of all inputs (a plate gives `E`, `H`, `Nu` first). Without it the inputs are independent. `Std_Dev` 0 is an exact input. A `Std_Dev` that is negative, infinite or not a number gives a result with `Failed` true; the error names `std_dev`.

How to read the note: `Note (Result, K)` is `None`, `Near_Limit` or `Unavailable`, and `Image (Result, K)` shows it: an empty text, `near_limit: phi` (the input that is near its limit; the value is valid and the call does not fail) or `unavailable`. To read `Value` or `Std_Dev` of an unavailable output raises `Unavailable_Output`. `Result.Gradient (K, I)` is the derivative of output K with respect to input I.

## Release notes

- 0.1.1: the first Ada version. It has every function of the crate except the batch functions, in the Ada 2022 language, with an example and a page for the Alire index.

## Licence

You can use this library under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

## Technical notes

### Tests

The tests use AUnit. They replay the generated test rows for `Float` and `Long_Float`, and they check this page. `Test_Docs.Check_Example` holds the code and the output above equal to the example program, and it names the line of this page that differs. `Test_Docs.Check_Names` checks that each public function has a section here. Run all checks from the repository root with `tools/gate.sh`.

The series helpers `Series_Sum_St` and `Series_Sum_Aitken` are in the generic package `Ricemath_Plates_Shells.Convergence`; the `Term` function is a generic formal.

Not in this language: sphere_pressure_batch, cylinder_pressure_batch, batch_kernel, circular_offcentre

Not in this language: sphere_pressure_batch, cylinder_pressure_batch, batch_kernel

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
