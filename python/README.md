# pyrmathplatesshells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

## Install

```sh
pip install pyrmathplatesshells
```

- The package needs Python 3.11 or later.
- Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It holds the compiled library, so you do not need a compiler or Rust.

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (Python 3.11 or later) | Wheel | On PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Source package only |
| Free-threaded Python 3.14t | Free-threaded wheel | Built on a release tag |

Import the package like this:

```python
import pyrmathplatesshells as plates
```

Read the [install guide](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-notes.md).

## Quick start

Deflection is how far a point moves out of the plate plane. A bending moment is a turning effort per unit length. A radial moment acts along a radius. A clamped edge cannot move or turn.

This program calculates the centre deflection and the radial moment of a clamped round plate under an even pressure:

```python
import pyrmathplatesshells as plates

plate = plates.Plate(210e9, 0.01, 0.3)
result = plates.circular_uniform(plate, plates.Edge.Clamped, 0.5, 1e4, 0.0)
print(f"w={result.w:.15g} mr={result.mr:.15g}")
```

The program prints this:

```text
w=0.0005078125 mr=203.125
```

The package has no fixed units. Give every value in one consistent unit system. For example, use lengths in m, pressures in N/m^2 and moments per unit length in N m/m. Angles are in radians.

This program gives an error, because a radius must be more than 0:

```python
import pyrmathplatesshells as plates

try:
    plates.sphere_pressure(1e5, -2.0)
except plates.InvalidInputError as error:
    print(error.name, error.reason)
```

The program prints this:

```text
radius must be finite and greater than 0
```

## Functions

Each function returns a frozen dataclass (a small read-only record). Each function has a twin with the suffix `_f32`. Click a name to read its section.

| Function | Use |
|---|---|
| [`circular_uniform`](#circular_uniform) | Tells you how a solid round plate bends when the same pressure pushes on all of it. |
| [`circular_point`](#circular_point) | Tells you how a solid round plate bends when one force pushes on its centre. |
| [`circular_patch`](#circular_patch) | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. |
| [`annular_uniform`](#annular_uniform) | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`annular_inner_load`](#annular_inner_load) | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`navier_uniform`](#navier_uniform) | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`navier_patch`](#navier_patch) | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`navier_point`](#navier_point) | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`levy_simply_supported`](#levy_simply_supported) | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`levy_clamped`](#levy_clamped) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`sphere_pressure`](#sphere_pressure) | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`cylinder_pressure`](#cylinder_pressure) | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`cone_pressure`](#cone_pressure) | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`ellipsoid_pressure`](#ellipsoid_pressure) | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`torus_pressure`](#torus_pressure) | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`spherical_dome_weight`](#spherical_dome_weight) | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`spherical_dome_snow`](#spherical_dome_snow) | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`conical_roof_weight`](#conical_roof_weight) | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`cylinder_edge`](#cylinder_edge) | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |

A simply supported edge cannot move down, but it can turn. A slope tells how steeply the surface tilts. A shear force tries to cut the plate across. A membrane force acts along a shell skin. A meridian runs from the top to the base. A hoop runs around the shell.

A finite number is neither NaN (not a number) nor infinity. Angles use radians. A half turn is `math.pi` radians.

The tables show the type of each input. `Plate` and `Edge` are in [Number types](#number-types).

### `circular_uniform`

- **In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

- **Call:** `def circular_uniform(plate: Plate, edge: int, a: float, q: float, r: float) -> Result5`. The twin `circular_uniform_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `edge` | `Edge` | none | how the rim is held: simply supported or clamped. | `Edge.SimplySupported` or `Edge.Clamped` |
  | `a` | `float` | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `q` | `float` | force per area | the pressure, in force on each area. | It must be finite. A positive value pushes in the direction of positive deflection. |
  | `r` | `float` | length | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** a `Result5`. It has five fields: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

  Fields of `Result5` (each is a Python `float`):

  | Field | Unit | Meaning |
  |---|---|---|
  | `w` | length | deflection: how far the point moves out of the flat plane |
  | `slope` | radians | slope of the surface |
  | `mr` | moment per length | radial bending moment |
  | `mt` | moment per length | tangential bending moment |
  | `shear` | force per length | shear force |

- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0. An invalid `edge` raises the same error; use one of the two `Edge` values.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.circular_uniform(plates.Plate(210e9, 0.01, 0.3), plates.Edge.Clamped, 0.5, 1e4, 0.0)
  print(result)
  ```

  It prints this:

  ```text
  Result5(w=0.0005078124999999999, slope=-0.0, mr=203.12499999999997, mt=203.12499999999997, shear=-0.0)
  ```

- **Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

- **Call:** `def circular_point(plate: Plate, edge: int, a: float, p: float, r: float) -> Result5`. The twin `circular_point_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `edge` | `Edge` | none | how the rim is held: simply supported or clamped. | `Edge.SimplySupported` or `Edge.Clamped` |
  | `a` | `float` | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `p` | `float` | force | the total force at the centre, in a force unit. | It must be finite. |
  | `r` | `float` | length | the distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

- **Result:** a `Result5`. It has five fields: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
  The fields of `Result5` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0. An invalid `edge` raises the same error; use one of the two `Edge` values.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.circular_point(
      plates.Plate(210e9, 0.01, 0.3), plates.Edge.SimplySupported, 0.5, 1000.0, 0.25
  )
  print(result)
  ```

  It prints this:

  ```text
  Result5(w=0.00040275239262853644, slope=-0.0015128404159555943, mr=71.70657004961177, mt=127.41080013177513, shear=-636.6197723675814)
  ```

- **Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

- **In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

- **Call:** `def circular_patch(plate: Plate, edge: int, a: float, q: float, c: float, r: float) -> Result5`. The twin `circular_patch_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `edge` | `Edge` | none | how the rim is held: simply supported or clamped. | `Edge.SimplySupported` or `Edge.Clamped` |
  | `a` | `float` | length | the radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `q` | `float` | force per area | the pressure on the disk, in force on each area. | It must be finite. |
  | `c` | `float` | length | the radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
  | `r` | `float` | length | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** a `Result5`. It has five fields: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
  The fields of `Result5` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0. An invalid `edge` raises the same error; use one of the two `Edge` values.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.circular_patch(
      plates.Plate(210e9, 0.01, 0.3), plates.Edge.Clamped, 0.5, 1e4, 0.2, 0.1
  )
  print(result)
  ```

  It prints this:

  ```text
  Result5(w=0.000214301822913816, slope=-0.0004647711805745606, mr=103.69279514364018, mt=112.4427951436402, shear=-500.0)
  ```

- **Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

- **In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

- **Call:** `def annular_uniform(plate: Plate, edge: int, a: float, b: float, q: float, r: float) -> Result5`. The twin `annular_uniform_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `edge` | `Edge` | none | how the outer rim is held: simply supported or clamped. | `Edge.SimplySupported` or `Edge.Clamped` |
  | `a` | `float` | length | the outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | `float` | length | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `q` | `float` | force per area | the pressure, in force on each area. | It must be finite. |
  | `r` | `float` | length | the distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** a `Result5`. It has five fields: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
  The fields of `Result5` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0. An invalid `edge` raises the same error; use one of the two `Edge` values.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.annular_uniform(
      plates.Plate(210e9, 0.01, 0.3), plates.Edge.SimplySupported, 0.5, 0.1, 1e4, 0.3
  )
  print(result)
  ```

  It prints this:

  ```text
  Result5(w=0.0013398976299945824, slope=-0.0061739921966059135, mr=280.60607331309467, mt=444.33136679593997, shear=-1333.3333333333333)
  ```

- **Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

- **In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

- **Call:** `def annular_inner_load(plate: Plate, edge: int, a: float, b: float, p: float, r: float) -> Result5`. The twin `annular_inner_load_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `edge` | `Edge` | none | how the outer rim is held: simply supported or clamped. | `Edge.SimplySupported` or `Edge.Clamped` |
  | `a` | `float` | length | the outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | `float` | length | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `p` | `float` | force | the total force on the whole inner edge, in a force unit. | It must be finite. Do not give a force for each length. |
  | `r` | `float` | length | the distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** a `Result5`. It has five fields: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
  The fields of `Result5` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0. An invalid `edge` raises the same error; use one of the two `Edge` values.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.annular_inner_load(
      plates.Plate(210e9, 0.01, 0.3), plates.Edge.Clamped, 0.5, 0.1, 1000.0, 0.3
  )
  print(result)
  ```

  It prints this:

  ```text
  Result5(w=8.186908152383969e-05, slope=-0.0007623657527386588, mr=-41.73257963340418, mt=31.951561686400513, shear=-530.5164769729845)
  ```

- **Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

- **In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

- **Call:** `def navier_uniform(plate: Plate, size: tuple[float, float], q: float, at: tuple[float, float], terms: int) -> RectangularResult`. The twin `navier_uniform_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `size` | `tuple[float, float]` | length | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | `float` | force per area | the pressure, in force on each area. | It must be finite. |
  | `at` | `tuple[float, float]` | length | the point `[x, y]` where you want the result. | The origin is at one corner. Both coordinates must be finite: `0 <= x <= a`, `0 <= y <= b`. |
  | `terms` | `int` | count | the largest index in the series sum. | It must be from 1 to 4294967295. More terms give a better answer. |

- **Result:** a `RectangularResult`. It has four fields: `[deflection, moment in x, moment in y, twisting moment]` at the point.

  Fields of `RectangularResult` (each is a Python `float`):

  | Field | Unit | Meaning |
  |---|---|---|
  | `w` | length | deflection |
  | `mx` | moment per length | bending moment in x |
  | `my` | moment per length | bending moment in y |
  | `mxy` | moment per length | twisting moment |

- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: a side length in `size` is not finite or is not more than 0. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0.

A tuple with the wrong number of values raises `ValueError`. A value that cannot supply numbers can raise `TypeError`. Use the tuple types and lengths in the table.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.navier_uniform(plates.Plate(210e9, 0.01, 0.3), (2.0, 1.0), 1e4, (1.0, 0.5), 25)
  print(result)
  ```

  It prints this:

  ```text
  RectangularResult(w=0.00526690955132339, mx=463.659710626863, my=1016.9115012366311, mxy=-1.9456228057717212e-30)
  ```

- **Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

- **In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

- **Call:** `def navier_patch(plate: Plate, size: tuple[float, float], q: float, patch: tuple[float, float, float, float], at: tuple[float, float], terms: int) -> RectangularResult`. The twin `navier_patch_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `size` | `tuple[float, float]` | length | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | `float` | force per area | the pressure on the patch, in force on each area. | It must be finite. |
  | `patch` | `tuple[float, float, float, float]` | length | four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. | All four values must be finite. The sides must be more than 0. The whole patch must be inside the plate, including its boundary. |
  | `at` | `tuple[float, float]` | length | the point `[x, y]` where you want the result. | The origin is at one corner. Both coordinates must be finite: `0 <= x <= a`, `0 <= y <= b`. |
  | `terms` | `int` | count | the largest index in the series sum. | It must be from 1 to 4294967295. |

- **Result:** a `RectangularResult`. It has four fields: `[deflection, moment in x, moment in y, twisting moment]` at the point.
  The fields of `RectangularResult` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: a side length in `size` is not finite or is not more than 0. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0.

A tuple with the wrong number of values raises `ValueError`. A value that cannot supply numbers can raise `TypeError`. Use the tuple types and lengths in the table.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.navier_patch(
      plates.Plate(210e9, 0.01, 0.3), (2.0, 1.0), 1e4, (1.0, 0.5, 0.4, 0.2), (1.0, 0.5), 25
  )
  print(result)
  ```

  It prints this:

  ```text
  RectangularResult(w=0.0006272716367693747, mx=121.98269011717966, my=176.9858793881714, mxy=-7.197516015961476e-31)
  ```

- **Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

- **In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

- **Call:** `def navier_point(plate: Plate, size: tuple[float, float], p: float, load: tuple[float, float], at: tuple[float, float], terms: int) -> RectangularResult`. The twin `navier_point_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `size` | `tuple[float, float]` | length | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `p` | `float` | force | the force, in a force unit. | It must be finite. It is a force and not a pressure. |
  | `load` | `tuple[float, float]` | length | the point `[x, y]` where the force acts. | Both coordinates must be finite: `0 <= x <= a`, `0 <= y <= b`. |
  | `at` | `tuple[float, float]` | length | the point `[x, y]` where you want the result. | Both coordinates must be finite: `0 <= x <= a`, `0 <= y <= b`. |
  | `terms` | `int` | count | the largest index in the series sum. | It must be from 1 to 4294967295. Use many terms near the load. |

- **Result:** a `RectangularResult`. It has four fields: `[deflection, moment in x, moment in y, twisting moment]` at the point.
  The fields of `RectangularResult` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: a side length in `size` is not finite or is not more than 0. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0.

A tuple with the wrong number of values raises `ValueError`. A value that cannot supply numbers can raise `TypeError`. Use the tuple types and lengths in the table.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.navier_point(
      plates.Plate(210e9, 0.01, 0.3), (2.0, 1.0), 1000.0, (1.0, 0.5), (0.5, 0.5), 25
  )
  print(result)
  ```

  It prints this:

  ```text
  RectangularResult(w=0.0004041369439797209, mx=13.437652767731658, my=77.86908066392164, mxy=-1.7795432509790485e-15)
  ```

- **Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

- **Call:** `def levy_simply_supported(plate: Plate, size: tuple[float, float], q: float, at: tuple[float, float], terms: int) -> RectangularResult`. The twin `levy_simply_supported_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `size` | `tuple[float, float]` | length | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | `float` | force per area | the pressure, in force on each area. | It must be finite. |
  | `at` | `tuple[float, float]` | length | the point `[x, y]` where you want the result. | Both coordinates must be finite. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. |
  | `terms` | `int` | count | the largest index in the series sum. | It must be from 1 to 4294967295. |

- **Result:** a `RectangularResult`. It has four fields: `[deflection, moment in x, moment in y, twisting moment]` at the point.
  The fields of `RectangularResult` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: a side length in `size` is not finite or is not more than 0. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0.

A tuple with the wrong number of values raises `ValueError`. A value that cannot supply numbers can raise `TypeError`. Use the tuple types and lengths in the table.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.levy_simply_supported(
      plates.Plate(210e9, 0.01, 0.3), (2.0, 1.0), 1e4, (1.0, 0.0), 25
  )
  print(result)
  ```

  It prints this:

  ```text
  RectangularResult(w=0.005266909267025036, mx=463.6484836313105, my=1016.8745079993877, mxy=0.0)
  ```

- **Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

- **Call:** `def levy_clamped(plate: Plate, size: tuple[float, float], q: float, at: tuple[float, float], terms: int) -> RectangularResult`. The twin `levy_clamped_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `size` | `tuple[float, float]` | length | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. |
  | `q` | `float` | force per area | the pressure, in force on each area. | It must be finite. |
  | `at` | `tuple[float, float]` | length | the point `[x, y]` where you want the result. | Both coordinates must be finite. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. |
  | `terms` | `int` | count | the largest index in the series sum. | It must be from 1 to 4294967295. |

- **Result:** a `RectangularResult`. It has four fields: `[deflection, moment in x, moment in y, twisting moment]` at the point.
  The fields of `RectangularResult` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: a side length in `size` is not finite or is not more than 0. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0.

A tuple with the wrong number of values raises `ValueError`. A value that cannot supply numbers can raise `TypeError`. Use the tuple types and lengths in the table.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.levy_clamped(plates.Plate(210e9, 0.01, 0.3), (2.0, 1.0), 1e4, (1.0, 0.0), 25)
  print(result)
  ```

  It prints this:

  ```text
  RectangularResult(w=0.001357623066194286, mx=141.8622307546576, my=420.6727274867226, mxy=0.0)
  ```

- **Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

- **Call:** `def sphere_pressure(p: float, radius: float) -> Result2`. The twin `sphere_pressure_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | force per area | the inner pressure, in force on each area. | It must be finite. |
  | `radius` | `float` | length | the radius of the ball, in a length unit. | It must be finite and more than 0. |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

  Fields of `Result2` (each is a Python `float`):

  | Field | Unit | Meaning |
  |---|---|---|
  | `n_meridian` | force per length | meridian force, along the skin from the top to the bottom |
  | `n_hoop` | force per length | hoop force, round the skin |

- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.sphere_pressure(1e5, 2.0)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=100000.0, n_hoop=100000.0)
  ```

- **Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

- **In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

- **Call:** `def cylinder_pressure(p: float, radius: float) -> Result2`. The twin `cylinder_pressure_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | force per area | the inner pressure, in force on each area. | It must be finite. |
  | `radius` | `float` | length | the radius of the cylinder, in a length unit. | It must be finite and more than 0. Do not give the diameter. |

- **Result:** a `Result2`. It has two fields: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.cylinder_pressure(1e5, 2.0)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=100000.0, n_hoop=200000.0)
  ```

- **Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

- **In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

- **Call:** `def cone_pressure(p: float, alpha: float, r0: float) -> Result2`. The twin `cone_pressure_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | force per area | the inner pressure, in force on each area. | It must be finite. |
  | `alpha` | `float` | radians | the half angle at the tip of the cone, in radians. | It must be finite and from 0 up to, but not including, `math.pi / 2` (a quarter turn). |
  | `r0` | `float` | length | the radius of the ring where you want the result, in a length unit. | It must be finite and more than 0. Do not give the slant length. |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.cone_pressure(1e5, 0.5, 1.0)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=56974.69636622745, n_hoop=113949.3927324549)
  ```

- **Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

- **In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

- **Call:** `def ellipsoid_pressure(p: float, a: float, b: float, phi: float) -> Result2`. The twin `ellipsoid_pressure_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | force per area | the inner pressure, in force on each area. | It must be finite. |
  | `a` | `float` | length | the radius at the equator, in a length unit. | It must be finite and more than 0. |
  | `b` | `float` | length | the half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
  | `phi` | `float` | radians | the angle between the wall normal and the axis, in radians. | It must be finite and from 0 to `math.pi` (a half turn). |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.ellipsoid_pressure(1e5, 2.0, 1.0, 1.0)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=113151.20252730127, n_hoop=-127206.8737385128)
  ```

- **Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

- **In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

- **Call:** `def torus_pressure(p: float, a: float, r0: float, phi: float) -> Result2`. The twin `torus_pressure_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | force per area | the inner pressure, in force on each area. | It must be finite. |
  | `a` | `float` | length | the radius of the tube, in a length unit. | It must be finite and more than 0. |
  | `r0` | `float` | length | the distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
  | `phi` | `float` | radians | the angle round the tube, in radians. | It must be finite. |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.torus_pressure(1e5, 0.5, 2.0, 1.0)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=45654.87954255867, n_hoop=25000.0)
  ```

- **Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

- **In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

- **Call:** `def spherical_dome_weight(g: float, radius: float, phi: float) -> Result2`. The twin `spherical_dome_weight_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `float` | force per area | the weight of the dome skin on each area, in a force unit on each area. | It must be finite. A weight that pulls down is positive. |
  | `radius` | `float` | length | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
  | `phi` | `float` | radians | the angle from the top of the dome, in radians. | It must be finite and from 0 up to, but not including, `math.pi` (a half turn). |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.spherical_dome_weight(2000.0, 10.0, 0.5)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=-10651.9949673285, n_hoop=-6899.656270478956)
  ```

- **Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

- **In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

- **Call:** `def spherical_dome_snow(s: float, radius: float, phi: float) -> Result2`. The twin `spherical_dome_snow_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `float` | force per area | the load on each area of the ground, in a force unit on each area. | It must be finite. |
  | `radius` | `float` | length | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
  | `phi` | `float` | radians | the angle from the top of the dome, in radians. | It must be from 0 to 1.5708 (a quarter turn). |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.spherical_dome_snow(1000.0, 10.0, 0.5)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=-5000.0, n_hoop=-2701.511529340699)
  ```

- **Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

- **In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

- **Call:** `def conical_roof_weight(g: float, alpha: float, s: float) -> Result2`. The twin `conical_roof_weight_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `float` | force per area | the weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
  | `alpha` | `float` | radians | the half angle at the tip of the cone, in radians. | It must be finite and from 0 up to, but not including, `math.pi / 2` (a quarter turn). It is not the angle to the ground. |
  | `s` | `float` | length | the distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

- **Result:** a `Result2`. It has two fields: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
  The fields of `Result2` are in the first section that uses it.
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.conical_roof_weight(2000.0, 0.5, 5.0)
  print(result)
  ```

  It prints this:

  ```text
  Result2(n_meridian=-5697.469636622745, n_hoop=-2619.1136543417642)
  ```

- **Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

- **In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

- **Call:** `def cylinder_edge(plate: Plate, radius: float, loads: tuple[float, float], x: float) -> Result4`. The twin `cylinder_edge_f32` has the same arguments and result. It passes the numbers to the library as 32-bit numbers.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `Plate` | none | the plate: material and thickness. | all finite; `e > 0`, `h > 0`, `-1 < nu <= 0.5` |
  | `radius` | `float` | length | the radius of the pipe, in a length unit. | It must be finite and more than 0. |
  | `loads` | `tuple[float, float]` | moment per length; force per length | two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. | Both must be finite. |
  | `x` | `float` | length | the distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

- **Result:** a `Result4`. It has four fields: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

  Fields of `Result4` (each is a Python `float`):

  | Field | Unit | Meaning |
  |---|---|---|
  | `w` | length | deflection of the wall |
  | `slope` | radians | slope of the wall |
  | `mx` | moment per length | bending moment |
  | `qx` | force per length | shear force |

- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Correct: change the input that `error.name` names, so that it is inside the limits of the table.
An invalid plate raises `InvalidInputError` (`ValueError`); correct `e`, `h` or `nu` to the table limits. The computed stiffness must also be finite and more than 0.

A tuple with the wrong number of values raises `ValueError`. A value that cannot supply numbers can raise `TypeError`. Use the tuple types and lengths in the table.

- **Example:**

  ```python
  import pyrmathplatesshells as plates

  result = plates.cylinder_edge(plates.Plate(210e9, 0.01, 0.3), 0.5, (100.0, 50.0), 0.1)
  print(result)
  ```

  It prints this:

  ```text
  Result4(w=1.5597884725018266e-06, slope=-1.0895212711488671e-05, mx=12.206967939738957, qx=-582.2820330594752)
  ```

- **Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

Use `AnnularEdge` for inner/outer choices and `LevyEdge` for lower/upper choices.

### `annular_uniform_edges`

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**Call:** `def annular_uniform_edges(plate: Plate, edges: tuple[int, int] | list[int], a: float, b: float, q: float, r: float) -> Result5`. Use `annular_uniform_edges_f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | Plate | 1 | material (E, h, nu) | E,h positive; -1 < nu <= .5 |
| `edges` | tuple[int, int] or list[int] | 1 | edges | two integer edge codes above |
| `a` | float | consistent length | a | finite; geometry limits above |
| `b` | float | consistent length | b | finite; geometry limits above |
| `q` | float | force/area | q | finite; geometry limits above |
| `r` | float | consistent length | r | finite; geometry limits above |

**Result:** `Result5(w, slope, mr, mt, shear)`. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length.

**Errors:** Invalid material, geometry, edge codes or nonfinite inputs/results raise `InvalidInputError`. Wrong array lengths raise `ValueError`; wrong argument types raise `TypeError`.

**Example:**

```python
import pyrmathplatesshells as plates

plate = plates.Plate(12, 1, 0.3)
result = plates.annular_uniform_edges(plate, (1, 3), 1, 0.2, 1, 0.5)
print(f"{result.w:.10f}")
```

```text
0.0132129412
```

**Method:** Calls the Rust expansion formula. The term count specifies the partial sum. Both ctypes and pyo3 supply this function.

### `annular_ring`

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Call:** `def annular_ring(plate: Plate, edges: tuple[int, int] | list[int], a: float, b: float, p: float, c: float, r: float) -> Result5`. Use `annular_ring_f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, slope, mr, mt, shear]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | Plate | 1 | material (E, h, nu) | E,h positive; -1 < nu <= .5 |
| `edges` | tuple[int, int] or list[int] | 1 | edges | two integer edge codes above |
| `a` | float | consistent length | a | finite; geometry limits above |
| `b` | float | consistent length | b | finite; geometry limits above |
| `p` | float | force | p | finite; geometry limits above |
| `c` | float | consistent length | c | finite; geometry limits above |
| `r` | float | consistent length | r | finite; geometry limits above |

**Result:** `Result5(w, slope, mr, mt, shear)`. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length.

**Errors:** Invalid material, geometry, edge codes or nonfinite inputs/results raise `InvalidInputError`. Wrong array lengths raise `ValueError`; wrong argument types raise `TypeError`.

**Example:**

```python
import pyrmathplatesshells as plates

plate = plates.Plate(12, 1, 0.3)
result = plates.annular_ring(plate, (1, 3), 1, 0.2, 1, 0.6, 0.5)
print(f"{result.w:.10f}")
```

```text
0.0037226879
```

**Method:** Calls the Rust expansion formula. The term count specifies the partial sum. Both ctypes and pyo3 supply this function.

### `levy_edges_uniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**Call:** `def levy_edges_uniform(plate: Plate, edges: tuple[int, int] | list[int], size: tuple[float, float] | list[float], q: float, at: tuple[float, float] | list[float], terms: int) -> RectangularResult`. Use `levy_edges_uniform_f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | Plate | 1 | material (E, h, nu) | E,h positive; -1 < nu <= .5 |
| `edges` | tuple[int, int] or list[int] | 1 | edges | two integer edge codes above |
| `size` | tuple[float, float] or list[float] | consistent length | size | finite; geometry limits above |
| `q` | float | force/area | q | finite; geometry limits above |
| `at` | tuple[float, float] or list[float] | consistent length | at | finite; geometry limits above |
| `terms` | int | 1 | terms | 1..4294967295 |

**Result:** `RectangularResult(w, mx, my, mxy)`. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length.

**Errors:** Invalid material, geometry, edge codes or nonfinite inputs/results raise `InvalidInputError`. Wrong array lengths raise `ValueError`; wrong argument types raise `TypeError`.

**Example:**

```python
import pyrmathplatesshells as plates

plate = plates.Plate(12, 1, 0.3)
result = plates.levy_edges_uniform(plate, (1, 2), (2, 3), 1, (1, 0), 21)
print(f"{result.w:.10f}")
```

```text
0.1271466928
```

**Method:** Calls the Rust expansion formula. The term count specifies the partial sum. Both ctypes and pyo3 supply this function.

### `levy_edges_hydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Call:** `def levy_edges_hydrostatic(plate: Plate, edges: tuple[int, int] | list[int], size: tuple[float, float] | list[float], q: tuple[float, float] | list[float], at: tuple[float, float] | list[float], terms: int) -> RectangularResult`. Use `levy_edges_hydrostatic_f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | Plate | 1 | material (E, h, nu) | E,h positive; -1 < nu <= .5 |
| `edges` | tuple[int, int] or list[int] | 1 | edges | two integer edge codes above |
| `size` | tuple[float, float] or list[float] | consistent length | size | finite; geometry limits above |
| `q` | tuple[float, float] or list[float] | force/area | q | finite; geometry limits above |
| `at` | tuple[float, float] or list[float] | consistent length | at | finite; geometry limits above |
| `terms` | int | 1 | terms | 1..4294967295 |

**Result:** `RectangularResult(w, mx, my, mxy)`. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length.

**Errors:** Invalid material, geometry, edge codes or nonfinite inputs/results raise `InvalidInputError`. Wrong array lengths raise `ValueError`; wrong argument types raise `TypeError`.

**Example:**

```python
import pyrmathplatesshells as plates

plate = plates.Plate(12, 1, 0.3)
result = plates.levy_edges_hydrostatic(plate, (1, 2), (2, 3), (1, 2), (1, 0), 21)
print(f"{result.w:.10f}")
```

```text
0.2025362161
```

**Method:** Calls the Rust expansion formula. The term count specifies the partial sum. Both ctypes and pyo3 supply this function.

### `levy_edges_point`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Call:** `def levy_edges_point(plate: Plate, edges: tuple[int, int] | list[int], size: tuple[float, float] | list[float], p: float, load_at: tuple[float, float] | list[float], at: tuple[float, float] | list[float], terms: int) -> RectangularResult`. Use `levy_edges_point_f32` for float calculations.

**Inputs:** Use consistent units. The result is [w, mx, my, mxy]; deflection has length units, slope is dimensionless, moments are moment per length, and shear is force per length. Invalid geometry, nonfinite loads, invalid edges or a nonfinite result return an error code and detail. Null input/output pointers return their argument-position code. Outputs change only on success; detail may be null. The `_f32` variant uses float inputs and results with the same edge codes.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | Plate | 1 | material (E, h, nu) | E,h positive; -1 < nu <= .5 |
| `edges` | tuple[int, int] or list[int] | 1 | edges | two integer edge codes above |
| `size` | tuple[float, float] or list[float] | consistent length | size | finite; geometry limits above |
| `p` | float | force | p | finite; geometry limits above |
| `load_at` | tuple[float, float] or list[float] | consistent length | load at | finite; geometry limits above |
| `at` | tuple[float, float] or list[float] | consistent length | at | finite; geometry limits above |
| `terms` | int | 1 | terms | 1..4294967295 |

**Result:** `RectangularResult(w, mx, my, mxy)`. Deflection has length units, slope is dimensionless, moments are moment per length, shear is force per length.

**Errors:** Invalid material, geometry, edge codes or nonfinite inputs/results raise `InvalidInputError`. Wrong array lengths raise `ValueError`; wrong argument types raise `TypeError`.

**Example:**

```python
import pyrmathplatesshells as plates

plate = plates.Plate(12, 1, 0.3)
result = plates.levy_edges_point(plate, (1, 2), (2, 3), 1, (1, 0.3), (1, 0), 21)
print(f"{result.w:.10f}")
```

```text
0.0529118730
```

**Method:** Calls the Rust expansion formula. The term count specifies the partial sum. Both ctypes and pyo3 supply this function.

### `circular_offcentre`

**In plain words:** Tells you how a round plate bends when one force pushes on it away from the centre.

**Call:** `def circular_offcentre(plate: Plate, edge: Edge, a: float, p: float, c: float, at: tuple[float, float], terms: int) -> OffcentreResult`. Use `circular_offcentre_f32` for single precision.

**Inputs:** Use consistent units. `edge` is `Edge.SimplySupported` or `Edge.Clamped`. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `(r, theta)`: `r` is more than 0 and at most `a`, `theta` is in radians, and the point must not be the load point. `terms` is 1 or more (use more when `r` is near `c`).

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | Plate | 1 | material (E, h, nu) | E,h positive; -1 < nu <= .5 |
| `edge` | Edge | 1 | edge support | `Edge.SimplySupported` or `Edge.Clamped` |
| `a` | float | consistent length | plate radius | finite, a > 0 |
| `p` | float | force | concentrated force | finite |
| `c` | float | consistent length | load circle radius | finite, 0 <= c < a |
| `at` | tuple[float, float] | consistent length, rad | point `(r, theta)` | finite, 0 < r <= a, not load point |
| `terms` | int | 1 | last harmonic | 1..4294967295 |

**Result:** `OffcentreResult` (`w`, `mr`, `mt`, `mrt`): deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`.

**Errors:** Invalid material, geometry, edge code, load-point coincidence, zero terms or nonfinite inputs/results raise `InvalidInputError` (a `ValueError`). Wrong array lengths raise `ValueError`; wrong argument types raise `TypeError`.

**Example:**

```python
import pyrmathplatesshells as plates

result = plates.circular_offcentre(
    plates.Plate(12, 1, 0.3), plates.Edge.Clamped, 1, 1, 0.5, (0.5, 1), 60
)
print(f"{result.w:.10f}")
```

```text
0.0050336094
```

**Method:** Calls the Rust Fourier-series formula. The term count specifies the last harmonic of the partial sum. Both ctypes and pyo3 supply this function.

## Errors

A function raises an error when an input is NaN, infinite or outside its limits. It checks the inputs in the order of its arguments and names the first input that fails.

| Class | Built-in base class | Meaning | What to do |
|---|---|---|---|
| `PlatesShellsError` | `Exception` | the base of the classes below | Catch this class to handle any package calculation error. |
| `InvalidInputError` | `ValueError` | an input is not finite or is outside its limits | Read `name` and `reason`. Correct the named input to its table limits. |
| `NullPointerError` | `ValueError` | the library got a missing value | Report the call and package version on the issues page. |
| `PanicError` | `ArithmeticError` | the library stopped on an internal fault | Report the call and package version on the issues page. |
| `UnknownError` | `ArithmeticError` | the library gave an unknown fault | Report the call and package version on the issues page. |
| `LibraryNotFoundError` | `OSError` | the compiled library file was not found | Reinstall a wheel for your platform. |

The five classes from `PlatesShellsError` to `UnknownError` have these attributes: `status`, `kind`, `kind_name`, `name` (the argument), `reason` and `position` (the place of the argument, from 0).

LibraryNotFoundError has no detail attributes. It can occur during import. Reinstall a wheel for your platform. If the problem continues, use the Python guide below.

Wrong argument names or missing arguments raise `TypeError`. A tuple with the wrong length raises `ValueError`. Supply the arguments and tuple lengths in the call table. These built-in errors have no package detail attributes.

```python
import pyrmathplatesshells as plates

try:
    plates.cone_pressure(1e5, 2.0, 1.0)
except plates.InvalidInputError as error:
    print(error.kind_name, error.name, error.position)
    print(error.reason)
    print(isinstance(error, ValueError))
```

The program prints this:

```text
invalid_input alpha 1
must be in [0, pi / 2)
True
```

The [Python guide](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python.md) has build instructions and technical details.

## Number types

- All Python `float` inputs use the unchanged 64-bit calculation. Counts and edge choices use integers and do not select a number form.
- `Plate(e, h, nu)` holds the material and the thickness of a plate: `e` is Young's modulus, which measures material stiffness in pressure units. `h` is the thickness, in length units. `nu` is Poisson's ratio, which describes how the material gets thinner when stretched. It has no unit. All three are `float`. Plate stores inputs without checking them. The function that uses the plate checks them. Use finite `e > 0`, `h > 0` and `-1 < nu <= 0.5`. The computed resistance to bending must be finite and more than 0.
- `Edge` is an integer enumeration: `Edge.SimplySupported` is 0 and `Edge.Clamped` is 1.
- A pair (`size`, `at`, `load`, `loads`) is a tuple of two floats. `patch` is a tuple of four floats.
- `terms` is an `int` from 1 to 4294967295. It sets the largest series index. Navier sums indices in both directions. Uniform and patch loads use odd indices only. Levy uses odd indices in one direction. The result is a partial sum. Increase `terms` and compare results to check convergence, especially for moments near a point load.
- A function with the suffix `_f32` passes the numbers to the library as 32-bit numbers. The result is still a Python `float`.

The same function name accepts `int` and `fractions.Fraction` in its real arguments,
including the fields of a `Plate` and fixed tuples. With only integers and Fractions,
it uses the C ratio form. A float beside an exact input selects the plain form.
An integer must convert to a float without changing its value; `2**53 + 1` raises
`ValueError`. Fractions with denominator one follow the same rule. Other Fractions
round once. The C ratio numerator and denominator must fit signed 64-bit integers;
larger values raise `OverflowError`. A zero denominator raises `ZeroDivisionError`
when the Fraction is made. `bool` is refused as a real input.

When every real input is a `numpy.float32`, the same name selects the 32-bit form.
This package does not import NumPy. The explicit `_f32` names remain available.
Finite inputs above the 32-bit range raise `ValueError` before conversion.
The current index has only rounded result records: their fields remain floats.
If the index gains an exact scalar result, its Python value must be a `Fraction`.

```python
from fractions import Fraction
import pyrmathplatesshells as plates

print(plates.sphere_pressure(4.0, 2.0))
print(plates.sphere_pressure(4, 2))
print(plates.sphere_pressure(Fraction(1, 3), Fraction(2)))
print(plates.sphere_pressure_f32(4.0, 2.0))
```

```text
Result2(n_meridian=4.0, n_hoop=4.0)
Result2(n_meridian=4.0, n_hoop=4.0)
Result2(n_meridian=0.3333333333333333, n_hoop=0.3333333333333333)
Result2(n_meridian=4.0, n_hoop=4.0)
```

With NumPy already imported, `plates.sphere_pressure(numpy.float32(4),
numpy.float32(2))` also returns `Result2(n_meridian=4.0, n_hoop=4.0)`.

The following forms cannot be carried by the current binding. The coverage test
checks this list against the number-form index. Fixed tuples and Plate records
otherwise support every form provided by their C functions, using caller-owned
fixed-size native storage.

| Function | Unavailable forms | Reason |
| --- | --- | --- |
| `sphere_pressure_batch` | f32, ratio, integer | No Python batch binding; its mutable output slice is outside the fixed-size call interface. |
| `cylinder_pressure_batch` | f32, ratio, integer | No Python batch binding; its mutable output slice is outside the fixed-size call interface. |
| `series_sum_st` | f32, ratio, integer | The present callback ABI carries only double arguments and results. |
| `series_sum_aitken` | f32, ratio, integer | The present callback ABI carries only double arguments and results. |
| `levy_edges_hydrostatic` | ratio, integer | The index marks these forms absent; the C generator cannot convert its fixed-size load array in this position. |

## Uncertainty

Plain calls do not change. A caller who wants an uncertainty can pass numbers that have the attributes `nominal` and `std_dev`, such as `pyrmathuncertain.Uncertain`. This package does not import that library and does not depend on it. Use one measured number for each input, in the order of the plain function.

```python
import pyrmathplatesshells as plates

plain = plates.circular_uniform(
    plates.Plate(2.1e11, 0.01, 0.3), plates.Edge.Clamped, 1.0, 1000.0, 0.5
)
# With measured numbers: replace the numbers by (value, std_dev) objects.
# measured = plates.circular_uniform(plate, plates.Edge.Clamped, a, q, r)
```

The value of an uncertain result has the same bits as the plain result. If an input is within 2 standard deviations of its limit, the call gives the result and a `NearLimitWarning` that names the input. A result field that is not available is `None`, and the result has `unavailable`, which maps the field name to the reason. Array inputs of the batch functions do not take uncertain numbers. See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Accuracy

The project compares closed formulas and the same partial series sums with mpmath at 60 digits. It also compares Navier sums with numpy in `float64`. Neither reference uses this package or its core.

The error measure divides the absolute difference by `epsilon * scale`. Here, epsilon is the spacing above 1 for the number type. The scale is the sum of the absolute formula terms. For a series, the scale uses 1 for each sine and cosine. This measure also works when terms cancel and the result is near zero.

- The largest difference of each function is in the validation report, for the functions that have reference rows. It is below 25 in this measure, except for `cylinder_edge` (80.2 for the default 64-bit form and at most 59.0 for the `_f32` twin) and `annular_ring` (179.5 for the default 64-bit form).
- The series helpers `series_sum_st` and `series_sum_aitken` have no reference rows and are not in the report.
- The package returns the same bits as its Rust core.

The [validation report](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/validation-report.json) has the values of the functions that have reference rows. These checks measure rounding for the chosen sums. They do not measure the difference between a partial sum and the full series, or the fit of thin-plate and thin-shell theory to a real part.

## Release notes

Newest first. Only changes that a Python user can see are here.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-12)

- First release of the Python package on PyPI.
- The package calls the compiled library. It has a documented example.
- It has all functions of this page, with a `_f32` twin for each, and type stubs.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

## Help

Found a fault or have a question? Open an issue on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
