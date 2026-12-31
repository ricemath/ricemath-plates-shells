# Java plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

## Install

Use JDK 22 or later and enable native access when running Java:
`java --enable-native-access=ALL-UNNAMED ...`.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-plates-shells</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-plates-shells:0.1.2'
```

If the registry does not have this version, build it from the source:

Run these steps in a copy of this repository:

```sh
cargo build --release -p ricemath-plates-shells-capi
mkdir java-classes
javac --release 22 -d java-classes java/src/main/java/com/ricemath/platesshells/*.java
jar --create --file ricemath-plates-shells.jar -C java-classes .
```

Put the jar on your class path. Set the system property `ricemath.plates-shells.lib` to the full path of the C library file, for example `java -Dricemath.plates-shells.lib=target/release/libricemath_plates_shells_capi.so --enable-native-access=ALL-UNNAMED ...`. On Linux the file is `libricemath_plates_shells_capi.so`. On macOS it is `libricemath_plates_shells_capi.dylib`. On Windows it is `ricemath_plates_shells_capi.dll`. The environment variable `RICEMATH_PLATES_SHELLS_LIB` also works.


Use these install commands:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-plates-shells</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-plates-shells:0.1.2'
```

The jar from the registry bundles the C library; no separate native installation or Java dependency is needed. Bundled platforms: Linux x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. Windows aarch64 is not bundled.
The native file is extracted to a private temporary directory, unloaded and removed at process exit.
An unavailable platform error names the platform and `ricemath.plates-shells.lib` override.

The loader tries the file in `ricemath.plates-shells.lib`, then `RICEMATH_PLATES_SHELLS_LIB`, then a native file inside the jar, then `java.library.path`. The jar carries files under `native/<os>-<arch>/<file>`, where `os` is `linux`, `macos` or `windows`, and `arch` is `x86_64` or `aarch64`. Java's `amd64` and `arm64` names are normalized. A root-level native resource remains supported for existing custom jars. All failures name the platform and the override property.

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

Every native failure throws the unchecked `PlatesException`. Its `kind()` is an enum: `INVALID_INPUT`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. Its `detail()` holds `code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field` and `reason`. Optional numeric fields are valid when the corresponding `set` bit is present: 1, 2, 4, 8 and 16 respectively. Unsigned 64-bit fields retain their bits in a Java `long`. The message includes the kind, field and reason. Array arguments must have the exact length stated below; a wrong length throws `IllegalArgumentException`. Null arguments throw `NullPointerException`.

Each calculation has `double` and `float` overloads. Use `Plate` with doubles or `PlateF32` with floats. Material values are checked by the native calculation. `Result5` contains `w`, `slope`, `mr`, `mt`, `shear`; `Result4` contains `w`, `slope`, `mx`, `qx`; `ResultMoments` contains `w`, `mx`, `my`, `mxy`; `Result2` contains `nMeridian`, `nHoop`. Float result records have the suffix `F32`. Records expose a method for each field.

## Functions

All methods are static on `PlatesShells`. Array inputs use `double[]` or `float[]`. `size`, `at`, `load` and `loads` have two entries; `patch` has four. The `terms` argument is a Java `int` carrying an unsigned 32-bit count. The result is the requested partial sum.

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

### `circularOffcentre`

**In plain words:** Tells you how a round plate bends when one force pushes on it away from the centre. Use it for a machine foot on a round cover.

**Inputs:**
- `plate`: the plate from `new Plate(e, h, nu)`.
- `edge`: `Edge.SIMPLY_SUPPORTED` or `Edge.CLAMPED`.
- `a`: the plate radius, in a length unit. It must be finite and more than 0.
- `p`: the force, in a force unit. It must be finite.
- `c`: the radius of the force. It must be 0 or more and less than `a`.
- `at`: the point `[r, theta]` where you want the result. `r` is more than 0 and not more than `a`. `theta` is in radians. The point must not be the load point.
- `terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** four numbers: `[deflection, radial moment, tangential moment, twisting moment]` at the point.

**It fails when:** an input breaks its rule above. The error names the input. The checks run in this order.

**Method:** It adds the terms of a Fourier series in the angle.

### `levySimplySupported`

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

### `levyClamped`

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

### `spherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `conePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `sphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Inputs:**
- `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `sphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Inputs:**
- `s`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Inputs:**
- `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Inputs:**
- `plate`: the wall material and thickness, from `new Plate(e, h, nu)`. Its thickness must be the thickness of the shell.
- `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite.
- `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

### `seriesSumSt`

**Inputs:** a `Term` callback, `maxTerms` (at least 1) and positive finite `relTol`. The callback receives a zero-based index as a `long`. Terms and sum are dimensionless unless the caller supplies units.

**Result:** `SeriesResult(sum, terms)`. Stops when the last term is at most `relTol` times the partial sum magnitude. This rule does not prove convergence. Invalid inputs, nonfinite terms or a missing stop throw `PlatesException`.

### `seriesSumAitken`

**Inputs:** a `Term` callback, `maxTerms` (at least 3) and positive finite `relTol`.

**Result:** `SeriesResult(sum, terms)` from Aitken delta-squared extrapolation. Stops when successive estimates agree within `relTol`. Units follow the terms. Invalid inputs or a missing stop throw `PlatesException`. For both series methods, a callback exception stops the native solve and is thrown again in Java. Runtime exceptions and errors retain their identity; other throwables are wrapped in `IllegalStateException`.

### `version`

No inputs. Returns the native version as a `String`.

### `errorKind`

Takes an encoded C error `int` and returns its `PlatesException.Kind`. No units. This is useful when interpreting details from a C caller.

### `errorKindName`

Takes an encoded C error `int` and returns its native name as a `String`. No units.

All functions in the C header are callable. There are no unsupported C exports. The batch functions are available in Rust only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

## Numbers with an uncertainty

Plain calls do not change. This section is for a reader who knows the standard deviation of an input. Each method listed above for circular and annular plates and for shells has an overload with the same name. All its arguments are `Measured(value, stdDev)`, in the order of the plain method; the plate is a `MeasuredPlate`. Use `Measured.exact(x)` for an exact input. The edge stays an enum.

```java
import com.ricemath.platesshells.*;

public class Example {
    public static void main(String[] args) {
        var plain = PlatesShells.circularUniform(
            new PlatesShells.Plate(210e9, 0.01, 0.3), PlatesShells.Edge.CLAMPED, 0.5, 1e4, 0.0);
        var plate = new MeasuredPlate(new Measured(210e9, 2e9), Measured.exact(0.01), Measured.exact(0.3));
        var result = PlatesShells.circularUniform(plate, PlatesShells.Edge.CLAMPED,
            new Measured(0.5, 0.001), new Measured(1e4, 100), Measured.exact(0.0));
        System.out.printf(java.util.Locale.ROOT, "plain w=%.10f%n", plain.w());
        System.out.printf(java.util.Locale.ROOT, "w=%.10f +/- %.10f%n", result.w().value(), result.w().stdDev());
        System.out.println("warnings=" + result.warnings());
    }
}
```

Output:

```text
plain w=0.0005078125
w=0.0005078125 +/- 0.0000081044
warnings=[]
```

The value of an uncertain result has the same bits as the plain result. A warning in `warnings()` means an input is near the end of its range; the result is still valid, and the library also writes one `System.Logger` warning. An output across a jump is not available: `isAvailable()` tests it, and reading it throws `PlatesException`. A negative, infinite or NaN `stdDev` throws `PlatesException` of kind `BAD_STD_DEV`. The methods with the ending `Propagate` take arrays and a correlation matrix. See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Version 0.1.2 provides Java 22 FFM methods for the C API, both number precisions, error details and series callbacks.

## Expanded plate cases

### `annularUniformEdges`

Call `annularUniformEdges(plate, edges, a, b, q, r)`. Both `Plate`/double and `PlateF32`/float overloads are available. The annular edge pair is [inner, outer]: SIMPLY_SUPPORTED, CLAMPED, GUIDED, FREE. At least one edge must restrain deflection. Radii obey a > b > 0 and b <= r <= a; c is the ring radius in [b,a]. Pressure q has force/area units; p is total ring force. At the ring, shear is the outer-side limit.

Returns `Result5` (or its `F32` record) in the consistent units described above. Invalid inputs throw `PlatesException`; arrays must have exactly two elements and non-null edge entries. Example: `annularUniformEdges(p, ae, 1, .2, 1, .5).w()` gives `0.0132129412`.

### `annularRing`

Call `annularRing(plate, edges, a, b, p, c, r)`. Both `Plate`/double and `PlateF32`/float overloads are available. The annular edge pair is [inner, outer]: SIMPLY_SUPPORTED, CLAMPED, GUIDED, FREE. At least one edge must restrain deflection. Radii obey a > b > 0 and b <= r <= a; c is the ring radius in [b,a]. Pressure q has force/area units; p is total ring force. At the ring, shear is the outer-side limit.

Returns `Result5` (or its `F32` record) in the consistent units described above. Invalid inputs throw `PlatesException`; arrays must have exactly two elements and non-null edge entries. Example: `annularRing(p, ae, 1, .2, 1, .6, .5).w()` gives `0.0037226879`.

### `levyEdgesUniform`

Call `levyEdgesUniform(plate, edges, size, q, at, terms)`. Both `Plate`/double and `PlateF32`/float overloads are available. The Levy edge pair is [lower, upper] at y = -b/2 and b/2: SIMPLY_SUPPORTED, CLAMPED, FREE. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Returns `ResultMoments` (or its `F32` record) in the consistent units described above. Invalid inputs throw `PlatesException`; arrays must have exactly two elements and non-null edge entries. Example: `levyEdgesUniform(p, le, size, 1, at, 21).w()` gives `0.1271466928`.

### `levyEdgesHydrostatic`

Call `levyEdgesHydrostatic(plate, edges, size, q, at, terms)`. Both `Plate`/double and `PlateF32`/float overloads are available. The Levy edge pair is [lower, upper] at y = -b/2 and b/2: SIMPLY_SUPPORTED, CLAMPED, FREE. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Returns `ResultMoments` (or its `F32` record) in the consistent units described above. Invalid inputs throw `PlatesException`; arrays must have exactly two elements and non-null edge entries. Example: `levyEdgesHydrostatic(p, le, size, new double[]{1,2}, at, 21).w()` gives `0.2025362161`.

### `levyEdgesPoint`

Call `levyEdgesPoint(plate, edges, size, p, loadAt, at, terms)`. Both `Plate`/double and `PlateF32`/float overloads are available. The Levy edge pair is [lower, upper] at y = -b/2 and b/2: SIMPLY_SUPPORTED, CLAMPED, FREE. The x edges are simply supported. size is [a,b], at is [x,y], and load_at is the interior force position. Hydrostatic q is [q_lo,q_hi]; scalar q is uniform pressure. Pressure has force/area units and p has force units. terms must be positive and specifies the partial sum. Point moments are singular at the load point.

Returns `ResultMoments` (or its `F32` record) in the consistent units described above. Invalid inputs throw `PlatesException`; arrays must have exactly two elements and non-null edge entries. Example: `levyEdgesPoint(p, le, size, 1, new double[]{1,.3}, at, 21).w()` gives `0.0529118730`.

Checked complete example:

```java
import static com.ricemath.platesshells.PlatesShells.*;
public class Example {
    public static void main(String[] args) {
        var p = new Plate(12,1,.3);
        var ae = new AnnularEdge[]{AnnularEdge.CLAMPED,AnnularEdge.FREE};
        var le = new LevyEdge[]{LevyEdge.CLAMPED,LevyEdge.FREE};
        double[] size = {2,3}, at = {1,0};
        System.out.printf(java.util.Locale.ROOT, "%.10f%n", annularUniformEdges(p, ae, 1, .2, 1, .5).w());
        System.out.printf(java.util.Locale.ROOT, "%.10f%n", annularRing(p, ae, 1, .2, 1, .6, .5).w());
        System.out.printf(java.util.Locale.ROOT, "%.10f%n", levyEdgesUniform(p, le, size, 1, at, 21).w());
        System.out.printf(java.util.Locale.ROOT, "%.10f%n", levyEdgesHydrostatic(p, le, size, new double[]{1,2}, at, 21).w());
        System.out.printf(java.util.Locale.ROOT, "%.10f%n", levyEdgesPoint(p, le, size, 1, new double[]{1,.3}, at, 21).w());
    }
}
```

Output:

```text
0.0132129412
0.0037226879
0.1271466928
0.2025362161
0.0529118730
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
