# Java plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1721 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

## Install

Use JDK 22 or later. No Java package dependency is needed. Get the [Java sources](https://github.com/ricemath/ricemath-plates-shells/tree/main/java) and the C shared library for your operating system.

From a source checkout, build the native library and compile the Java package:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-plates-shells-capi
javac --release 22 -d java-classes java/src/main/java/com/ricemath/platesshells/*.java
```

On Linux the native file is `libricemath_plates_shells_capi.so`. On macOS it is `libricemath_plates_shells_capi.dylib`. On Windows it is `ricemath_plates_shells_capi.dll`.

The loader tries the file in `ricemath.plates-shells.lib`, then `RICEMATH_PLATES_SHELLS_LIB`, then a native file inside the jar, then `java.library.path`. A jar can carry the file at its root or under `native/<platform>/<file>`. Platform is <<cut 222 chars by kit>>

## Complete example

Save this as `Example.java`:

```java
import com.ricemath.platesshells.PlatesShells;
import com.ricemath.platesshells.PlatesException;

public class Example {
    public static void main(String[] args) {
        var plate = new PlatesShells.Plate(210e9, 0.01, 0.3);
        var result = PlatesShells.circularUniform(
            plate, PlatesShells.Edge.CLAMPED, 0.5, 1e4, 0.0);
        System.out.printf(java.util.Locale.ROOT,
            "w=%.10f mr=%.3f%n", result.w(), result.mr());
        try {
            PlatesShells.spherePressure(100.0, -1.0);
        } catch (PlatesException error) {
            System.out.println(error.kind() + ": " + error.detail().field());
        }
    }
}
```

Compile and run it on Linux:

```sh
javac --release 22 -cp java-classes Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.plates-shells.lib="$PWD/target/release/libricemath_plates_shells_capi.so" -cp java-classes:. Example
```

Output:

```text
w=0.0005078125 mr=203.125
INVALID_INPUT: radius
```

Use one consistent system of units. With metres and newtons, deflection is in m, slope is dimensionless, bending moments per length are in N m/m, and shear and membrane forces per length are in N/m. Angles are in radians.

## Errors and result types

Every native failure throws the unchecked `PlatesException`. Its `kind()` is an enum: `INVALID_INPUT`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. Its `detail()` holds `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValu <<cut 396 chars by kit>>

Each calculation has `double` and `float` overloads. Use `Plate` with doubles or `PlateF32` with floats. Material values are checked by the native calculation. `Result5` contains `w`, `slope`, `mr`, `mt`, `shear`; `Result4` contains `w`, `s <<cut 192 chars by kit>>

## Functions

All methods are static on `PlatesShells`. Array inputs use `double[]` or `float[]`. `size`, `at`, `load` and `loads` have two entries; `patch` has four. The `terms` argument is a Java `int` carrying an unsigned 32-bit count. The result is t <<cut 25 chars by kit>>

### `Plate`

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**Inputs:**
- `e`: Young's modulus of the material, in a pressure unit such as pascals. It must be finite and more than 0.
- `h`: the thickness of the plate, in a length unit such as metres. It must be finite and more than 0.
- `nu`: Poisson's ratio, with no unit. It must be more than -1 and not more than 0.5.

**Result:** a `Plate` record with `e`, `h` and `nu`. Use `new PlateF32(e, h, nu)` for floats.

**It fails when:** a later native calculation rejects the material inputs. Construction stores the values.

**Method:** stores the three material inputs; the native calculation computes rigidity.

### `circularUniform`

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

### `circularPoint`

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

### `circularPatch`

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

### `annularUniform`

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

### `annularInnerLoad`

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

### `navierUniform`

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

### `navierPatch`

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

### `navierPoint`

**In plain words:** Tells you how a rectangular plate 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 16253 bytes)
