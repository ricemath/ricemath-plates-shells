# pyrmathplatesshells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1721 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

## Install

```sh
pip install pyrmathplatesshells
```

- The package needs Python 3.11 or later.
- Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It holds the compiled library, so you do not need a compiler or Rust.

Import the package like this:

```python
import pyrmathplatesshells as plates
```

Read the [install guide](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-wheels.md) and the [Python notes](http <<cut 79 chars by kit>>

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

A simply supported edge cannot move down, but it can turn. A slope tells how steeply the surface tilts. A shear force tries to cut the plate across. A membrane force acts along a shell skin. A meridian runs from the top to the base. A hoop  <<cut 22 chars by kit>>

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

- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type <<cut 98 chars by kit>>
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
- **Errors:** `InvalidInputError` (also a `ValueError`). Cause: `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct: change the input that `erro <<cut 60 chars by kit>>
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

- **Result:** a `Result5`. It has five fields: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 44635 bytes)
