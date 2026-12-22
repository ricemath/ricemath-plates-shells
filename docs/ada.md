# Ada plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1675 chars by kit>>

## In plain words

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 194 chars by kit>>

The Ada package is a native Ada 2022 port of the Rust crate. It uses only the Ada standard library. It works with `Float` and `Long_Float`. It never raises an exception for a bad input: each function returns a result record that tells you i <<cut 12 chars by kit>>

## Install

With Alire, add the crate to your project:

```sh
alr with ricemath_plates_shells
```

From a clone of the repository, point Alire at the folder `ada`:

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
alr with ricemath_plates_shells --use=ricemath-plates-shells/ada
```

Without Alire, use the project file of the clone in your own project file:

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

`Real` in a call below is your floating type. `Support` has the value `Simply_Supported` or `Clamped`. `Pair` and `Quad` are arrays of 2 and 4 numbers, written `[x, y]`. `Count` is `Interfaces.Unsigned_32`. Check `Failed` of the result befo <<cut 19 chars by kit>>

Use one system of units for all inputs, for example newtons and metres. The results are then in the same system. Angles are in radians. Lengths and deflections use a length unit. Young's modulus and pressures use force on each area. Poisson <<cut 333 chars by kit>>

Series functions take `Terms` from you and return that partial sum. They do not choose a tolerance for you.

## Errors

A function fails when an input is NaN, infinite or outside its range. The result record then has `Failed` set to True, and `Failure` holds the name of the input and the reason. The checks follow the order of the arguments, and the first fau <<cut 172 chars by kit>>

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
- `Siz
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 23698 bytes)
