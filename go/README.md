# platesshells, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

This package is the Go version of the library. It is pure Go and uses the standard library only. It has one function for each calculation, and each function works with `float32` and `float64`. Use one consistent system of units, for example newtons and metres. Angles are in radians.

## Install

Go 1.24 or later is needed on Linux, macOS and Windows. The package needs no cgo and no other module. Install it with `go get ricemath.com/plates-shells@v0.1.2`, or build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-plates-shells
cd ricemath-plates-shells/go
go test ./...
```

To use the package in your own program, add the checkout to a Go workspace. Run this command in the folder of your program, and give the path of the `go` folder of the checkout:

```sh
go work init . /path/to/ricemath-plates-shells/go
```

Import the package with this line:

```go
import platesshells "ricemath.com/plates-shells"
```

## Quick start

This program makes a steel plate, and it calculates a round plate under an even pressure:

```go
package main

import (
	"fmt"

	platesshells "ricemath.com/plates-shells"
)

func main() {
	plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
	if err != nil {
		panic(err)
	}
	v, err := platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("CircularUniform [w slope mr mt qr]: %.10g\n", v)
}
```

```text
CircularUniform [w slope mr mt qr]: [0.02096191406 -0 4640.625 4640.625 -0]
```

This program shows an error. The thickness is negative, so `NewPlate` gives an error:

```go
package main

import (
	"errors"
	"fmt"

	platesshells "ricemath.com/plates-shells"
)

func main() {
	_, err := platesshells.NewPlate(210e9, -0.02, 0.3)
	var bad *platesshells.InvalidInputError
	fmt.Println(errors.Is(err, platesshells.ErrInvalidInput))
	if errors.As(err, &bad) {
		fmt.Println(bad.Name, "|", bad.Reason)
	}
	fmt.Println(err)
}
```

```text
true
h | must be finite and greater than 0
invalid input h: must be finite and greater than 0
```

## Functions

The type set `Float` accepts `~float32 | ~float64`. Use `NewPlate` first to make a plate, because the plate functions need it. Each function returns a fixed array and an error. The two series functions `SeriesSumST` and `SeriesSumAitken` return the sum, the number of terms and an error.

| Name | Use |
|---|---|
| `Float` | Type set `~float32 \| ~float64`. |
| `Plate[T]` | A plate with the fields `E`, `H`, `Nu`, `D`. |
| [`NewPlate`](#newplate) | Make a plate. Returns `(*Plate[T], error)`. |
| `Edge` | The edge support. |
| `EdgeSimplySupported` | A simply supported edge. |
| `EdgeClamped` | A clamped edge. |
| `Version` | The version of the Rust crate that this package ports. |
| [`CircularUniform`](#circularuniform) | Tells you how a solid round plate bends when the same pressure pushes on all of it. |
| [`CircularPoint`](#circularpoint) | Tells you how a solid round plate bends when one force pushes on its centre. |
| [`CircularPatch`](#circularpatch) | Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. |
| [`CircularOffcentre`](#circularoffcentre) | Tells you how a solid round plate bends when one force pushes on it away from the centre. |
| [`AnnularUniform`](#annularuniform) | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`AnnularInnerLoad`](#annularinnerload) | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`NavierUniform`](#navieruniform) | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`NavierPatch`](#navierpatch) | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`NavierPoint`](#navierpoint) | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`LevySimplySupported`](#levysimplysupported) | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`LevyClamped`](#levyclamped) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`LevyEdgesUniform`](#levyedgesuniform) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall. |
| [`LevyEdgesHydrostatic`](#levyedgeshydrostatic) | Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel. |
| [`LevyEdgesPoint`](#levyedgespoint) | Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported. |
| [`SpherePressure`](#spherepressure) | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`CylinderPressure`](#cylinderpressure) | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`ConePressure`](#conepressure) | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`EllipsoidPressure`](#ellipsoidpressure) | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`TorusPressure`](#toruspressure) | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`SphericalDomeWeight`](#sphericaldomeweight) | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`SphericalDomeSnow`](#sphericaldomesnow) | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`ConicalRoofWeight`](#conicalroofweight) | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`CylinderEdge`](#cylinderedge) | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |
| [`SeriesSumST`](#seriessumst) | Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges. |
| [`SeriesSumAitken`](#seriessumaitken) | Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio. |
| [`AnnularUniformEdges`](#annularuniformedges) | Finds how a ring-shaped plate bends under pressure with a choice of support at each edge. |
| [`AnnularRing`](#annularring) | Finds how a ring-shaped plate bends under a force spread around a circle. |

### `NewPlate`

- **In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

- **Call:** `NewPlate[T Float](e, h, nu T) (*Plate[T], error)`. Use `float32` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `T` | force per area | Young's modulus of the material. | Finite and more than 0. |
  | `h` | `T` | length | The thickness of the plate. | Finite and more than 0. |
  | `nu` | `T` | none | Poisson's ratio. | More than -1 and not more than 0.5. |

- **Result:** `*Plate[T]` with the fields `E`, `H`, `Nu` and `D`. `D` is the flexural rigidity, in force times length. The edge values are `EdgeSimplySupported` and `EdgeClamped`.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. Cause: `e` or `h` is not finite or not more than 0, `nu` is not finite or outside its range, or the rigidity is too large or too small for the number type. Correct the argument that `Name` gives.
- **Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.
- **Example:**

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", plate.D)
```

```text
153846.1538
```

### `CircularUniform`

- **In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

- **Call:** `CircularUniform[T Float](plate *Plate[T], edge Edge, a, q, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | `Edge` | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | `T` | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `q` | `T` | force per area | The pressure, in force on each area. A positive value pushes in the direction of positive deflection. | It must be finite. |
  | `r` | `T` | length | The distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.018125 -0.01109375 4125 4343.75 -2500]
```

### `CircularPoint`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

- **Call:** `CircularPoint[T Float](plate *Plate[T], edge Edge, a, p, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | `Edge` | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | `T` | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `p` | `T` | force | The total force at the centre, in a force unit. | It must be finite. |
  | `r` | `T` | length | The distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the closed formulas for a force at the centre of a round plate.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.CircularPoint(plate, platesshells.EdgeSimplySupported, 1.5, 5000, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.002927407499 -0.002415371202 568.2611229 846.7822733 -1591.549431]
```

### `CircularPatch`

- **In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

- **Call:** `CircularPatch[T Float](plate *Plate[T], edge Edge, a, q, c, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | `Edge` | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | `T` | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `q` | `T` | force per area | The pressure on the disk, in force on each area. | It must be finite. |
  | `c` | `T` | length | The radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
  | `r` | `T` | length | The distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.CircularPatch(plate, platesshells.EdgeClamped, 1.5, 10000, 0.4, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.0008749175504 -0.001243307086 225.3228346 415.7228346 -1600]
```

### `CircularOffcentre`

- **In plain words:** Tells you how a solid round plate bends when one force pushes on it away from the centre. Use it when the force is not at the middle of the plate.

- **Call:** `CircularOffcentre[T Float](plate *Plate[T], edge Edge, a, p, c T, at [2]T, terms int) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `NewPlate`. | Finite number. |
  | `edge` | `Edge` | none | How the rim is held: simply supported or clamped. | Finite number. |
  | `a` | `T` | length | The radius of the plate, in a length unit. | It must be finite and more than 0. |
  | `p` | `T` | force | The force, in force units. | It must be finite. |
  | `c` | `T` | length | The distance of the force from the centre, in the same length unit. | It must be from 0 up to but not including `a`. |
  | `at` | `[2]T` | length, radians | The point of the result: the distance `r` from the centre and the angle `theta` from the line of the force. | `r` must be more than 0 and not more than `a`. `theta` must be finite. The point must not be the point of the force. |
  | `terms` | `int` | none | The last harmonic of the series. | It must be at least 1. Use more terms when `r` is close to `c`. |

- **Result:** `[4]T`, a fixed array: `[deflection, radial moment, tangential moment, twisting moment]` at the point `at`. The units follow the units of the inputs. With `c` equal to 0, the values are those of `CircularPoint`, and the twisting moment is 0.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `p` is not finite, `c` is outside 0 up to `a`, `at` is outside its limits or is the point of the force, or `terms` is 0. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses a Fourier series in the angle. Each harmonic has a closed form that fits the edge condition.

- **Example:**

```go
  plate, err := platesshells.NewPlate(12, 1, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.CircularOffcentre(plate, platesshells.EdgeClamped, 1, 500, 0.5, [2]float64{0.25, 1}, 60)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [3.791773646 28.57013402 10.9257358 -1.143862188]
```

### `AnnularUniform`

- **In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

- **Call:** `AnnularUniform[T Float](plate *Plate[T], edge Edge, a, b, q, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | `Edge` | none | How the outer rim is held: simply supported or clamped. | Finite number. |
  | `a` | `T` | length | The outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | `T` | length | The inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `q` | `T` | force per area | The pressure, in force on each area. | It must be finite. |
  | `r` | `T` | same system as the other inputs | The distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the closed formulas of a ring plate with a free inner edge.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.AnnularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 0.3, 10000, 0.8)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.01560129236 -0.01984659615 2719.138123 4288.895762 -3437.5]
```

### `AnnularInnerLoad`

- **In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

- **Call:** `AnnularInnerLoad[T Float](plate *Plate[T], edge Edge, a, b, p, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `edge` | `Edge` | none | How the outer rim is held: simply supported or clamped. | Finite number. |
  | `a` | `T` | length | The outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | `T` | length | The inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `p` | `T` | force | The total force on the whole inner edge, in a force unit. Do not give a force for each length. | It must be finite. |
  | `r` | `T` | same system as the other inputs | The distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.AnnularInnerLoad(plate, platesshells.EdgeSimplySupported, 1.5, 0.3, 500, 0.8)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.0002717403437 -0.0003936785251 23.78906384 76.03046104 -99.47183943]
```

### `NavierUniform`

- **In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

- **Call:** `NavierUniform[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `size` | `[2]T` | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | `T` | force per area | The pressure, in force on each area. | It must be finite. |
  | `at` | `[2]T` | same system as the other inputs | The point `[x, y]` where you want the result. The origin is at one corner. | The point must be inside the plate. |
  | `terms` | `uint32` | none | How many terms of the series to add. More terms give a better answer. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.NavierUniform(plate, [2]float64{2, 3}, 1000, [2]float64{1, 1.5}, 25)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.0008032985889 324.664939 199.4080644 -8.248835494e-31]
```

### `NavierPatch`

- **In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

- **Call:** `NavierPatch[T Float](plate *Plate[T], size [2]T, q T, patch [4]T, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `size` | `[2]T` | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | `T` | force per area | The pressure on the patch, in force on each area. | It must be finite. |
  | `patch` | `[4]T` | same system as the other inputs | Four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. | The sides must be more than 0. The whole patch must be inside the plate. |
  | `at` | `[2]T` | same system as the other inputs | The point `[x, y]` where you want the result. The origin is at one corner. | The point must be inside the plate. |
  | `terms` | `uint32` | none | How many terms of the series to add. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It adds the terms of a double sine series with the load of the patch.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.NavierPatch(plate, [2]float64{2, 3}, 1000, [4]float64{1, 1.5, 0.5, 0.4}, [2]float64{1, 1.5}, 25)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [7.46891626e-05 45.69491759 39.68448569 -2.653132205e-31]
```

### `NavierPoint`

- **In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

- **Call:** `NavierPoint[T Float](plate *Plate[T], size [2]T, p T, load, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `size` | `[2]T` | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `p` | `T` | force per area | The force, in a force unit. It is a force and not a pressure. | It must be finite. |
  | `load` | `[2]T` | force | The point `[x, y]` where the force acts. | It must be inside the plate. |
  | `at` | `[2]T` | same system as the other inputs | The point `[x, y]` where you want the result. | It must be inside the plate. |
  | `terms` | `uint32` | none | How many terms of the series to add. Use many terms near the load. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It adds the terms of a double sine series with the load of one force.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.NavierPoint(plate, [2]float64{2, 3}, 5000, [2]float64{1, 1.5}, [2]float64{0.8, 1.2}, 25)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.001641107353 776.4293717 505.5985272 -140.2556742]
```

### `LevySimplySupported`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

- **Call:** `LevySimplySupported[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `size` | `[2]T` | length | The two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
  | `q` | `T` | force per area | The pressure, in force on each area. | It must be finite. |
  | `at` | `[2]T` | same system as the other inputs | The point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | Finite number. |
  | `terms` | `uint32` | none | How many terms of the series to add. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.LevySimplySupported(plate, [2]float64{2, 3}, 1000, [2]float64{1, 0.5}, 25)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.000711715684 291.1876596 192.1125632 3.759590963e-15]
```

### `LevyClamped`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

- **Call:** `LevyClamped[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `Plate::new`. | Finite number. |
  | `size` | `[2]T` | length | The two side lengths `[a, b]`, in a length unit. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. | Each must be finite and more than 0. |
  | `q` | `T` | force per area | The pressure, in force on each area. | It must be finite. |
  | `at` | `[2]T` | same system as the other inputs | The point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. | Finite number. |
  | `terms` | `uint32` | none | How many terms of the series to add. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array. `w` is the deflection, `mx` is the moment in x, `my` is the moment in y, `mxy` is the twisting moment. The units follow the units of the inputs. four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.LevyClamped(plate, [2]float64{2, 3}, 1000, [2]float64{1, 0.5}, 25)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [0.0004550220557 190.7722621 151.8730891 3.898191245e-15]
```

### `LevyEdgesUniform`

- **In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

- **Call:** `LevyEdgesUniform[T Float](plate *Plate[T], edges [2]LevyEdge, size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `NewPlate`. | Finite number. |
  | `edges` | `[2]LevyEdge` | none | The support of the edges at `y = -b/2` and `y = b/2`: `LevyEdgeSimplySupported`, `LevyEdgeClamped` or `LevyEdgeFree`. The edges at `x = 0` and `x = a` are simply supported. | Finite number. |
  | `size` | `[2]T` | length | The plate size `[a, b]`, in one length unit. | Both must be finite and more than 0. |
  | `q` | `T` | force per area | The even pressure. | It must be finite. |
  | `at` | `[2]T` | length | The place `[x, y]` where you want the result, measured from the middle in `y`. | `x` is from 0 to `a`. `y` is from `-b/2` to `b/2`. |
  | `terms` | `uint32` | none | How many terms of the series to add. More terms give a better answer. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array: `[deflection, mx, my, mxy]` at the place `at`. The deflection is a length. The moments are moments for each unit of length. The result is the partial sum of the series.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. The checks run in this order: `size`, `q`, `at`, `terms`. The error can also name `result` when the equations are singular or the sum is not finite. Correct the argument that the field `Name` gives.
- **Method:** It adds the terms of a Levy series in `x` and solves the shape across `y` for each term, with the edge conditions that you choose.

- **Example:**

```go
  plate, err := platesshells.NewPlate(12, 1, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.LevyEdgesUniform(plate,
  	[2]platesshells.LevyEdge{platesshells.LevyEdgeClamped, platesshells.LevyEdgeFree},
  	[2]float64{2, 3}, 1, [2]float64{1, 0}, 21)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10f\n", v[0])
```

```text
  0.1271466928
```


### `LevyEdgesHydrostatic`

- **In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

- **Call:** `LevyEdgesHydrostatic[T Float](plate *Plate[T], edges [2]LevyEdge, size, q, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `NewPlate`. | Finite number. |
  | `edges` | `[2]LevyEdge` | none | The support of the edges at `y = -b/2` and `y = b/2`: `LevyEdgeSimplySupported`, `LevyEdgeClamped` or `LevyEdgeFree`. The edges at `x = 0` and `x = a` are simply supported. | Finite number. |
  | `size` | `[2]T` | length | The plate size `[a, b]`, in one length unit. | Both must be finite and more than 0. |
  | `q` | `[2]T` | force per area | The pressure `[q_lo, q_hi]` at `y = -b/2` and at `y = b/2`. The pressure changes in a straight line between them. | Both must be finite. |
  | `at` | `[2]T` | length | The place `[x, y]` where you want the result, measured from the middle in `y`. | `x` is from 0 to `a`. `y` is from `-b/2` to `b/2`. |
  | `terms` | `uint32` | none | How many terms of the series to add. More terms give a better answer. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array: `[deflection, mx, my, mxy]` at the place `at`. The deflection is a length. The moments are moments for each unit of length. The result is the partial sum of the series.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. The checks run in this order: `size`, `q` (either value), `at`, `terms`. The error can also name `result` when the equations are singular or the sum is not finite. Correct the argument that the field `Name` gives.
- **Method:** It adds the terms of a Levy series in `x` and solves the shape across `y` for each term, with the edge conditions that you choose.

- **Example:**

```go
  plate, err := platesshells.NewPlate(12, 1, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.LevyEdgesHydrostatic(plate,
  	[2]platesshells.LevyEdge{platesshells.LevyEdgeClamped, platesshells.LevyEdgeFree},
  	[2]float64{2, 3}, [2]float64{1, 2}, [2]float64{1, 0}, 21)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10f\n", v[0])
```

```text
  0.2025362161
```


### `LevyEdgesPoint`

- **In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

- **Call:** `LevyEdgesPoint[T Float](plate *Plate[T], edges [2]LevyEdge, size [2]T, p T, loadAt, at [2]T, terms uint32) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `NewPlate`. | Finite number. |
  | `edges` | `[2]LevyEdge` | none | The support of the edges at `y = -b/2` and `y = b/2`: `LevyEdgeSimplySupported`, `LevyEdgeClamped` or `LevyEdgeFree`. The edges at `x = 0` and `x = a` are simply supported. | Finite number. |
  | `size` | `[2]T` | length | The plate size `[a, b]`, in one length unit. | Both must be finite and more than 0. |
  | `p` | `T` | force | The force that pushes on one spot. | It must be finite. |
  | `loadAt` | `[2]T` | length | The place `[xi, eta]` of the force, measured from the middle in `eta`. | `xi` is from 0 to `a`. `eta` is inside `(-b/2, b/2)`. |
  | `at` | `[2]T` | length | The place `[x, y]` where you want the result, measured from the middle in `y`. | `x` is from 0 to `a`. `y` is from `-b/2` to `b/2`. |
  | `terms` | `uint32` | none | How many terms of the series to add. More terms give a better answer. | It must be 1 or more. |

- **Result:** `[4]T`, a fixed array: `[deflection, mx, my, mxy]` at the place `at`. The deflection is a length. The moments are moments for each unit of length. The result is the partial sum of the series. The moments are infinite at the place of the force: do not ask for them there.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. The checks run in this order: `size`, `p`, `loadAt`, `at`, `terms`. The error can also name `result` when the equations are singular or the sum is not finite. Correct the argument that the field `Name` gives.
- **Method:** It adds the terms of a Levy series in `x` and solves the shape across `y` for each term, with the edge conditions that you choose.

- **Example:**

```go
  plate, err := platesshells.NewPlate(12, 1, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.LevyEdgesPoint(plate,
  	[2]platesshells.LevyEdge{platesshells.LevyEdgeClamped, platesshells.LevyEdgeFree},
  	[2]float64{2, 3}, 1, [2]float64{1, 0.3}, [2]float64{1, 0}, 21)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10f\n", v[0])
```

```text
  0.0529118730
```

### `SpherePressure`

- **In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

- **Call:** `SpherePressure[T Float](p, radius T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `radius` | `T` | length | The radius of the ball, in a length unit. | It must be finite and more than 0. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

- **Example:**

```go
  v, err := platesshells.SpherePressure(100000.0, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [100000 100000]
```

### `CylinderPressure`

- **In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

- **Call:** `CylinderPressure[T Float](p, radius T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `radius` | `T` | length | The radius of the cylinder, in a length unit. Do not give the diameter. | It must be finite and more than 0. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin cylinder with closed ends.

- **Example:**

```go
  v, err := platesshells.CylinderPressure(100000.0, 2)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [100000 200000]
```

### `ConePressure`

- **In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

- **Call:** `ConePressure[T Float](p, alpha, r0 T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `alpha` | `T` | radians | The half angle at the tip of the cone, in radians. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
  | `r0` | `T` | length | The radius of the ring where you want the result, in a length unit. Do not give the slant length. | It must be finite and more than 0. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

- **Example:**

```go
  v, err := platesshells.ConePressure(100000.0, 0.5, 1.2)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [68369.63564 136739.2713]
```

### `EllipsoidPressure`

- **In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

- **Call:** `EllipsoidPressure[T Float](p, a, b, phi T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `a` | `T` | length | The radius at the equator, in a length unit. | It must be finite and more than 0. |
  | `b` | `T` | length | The half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
  | `phi` | `T` | radians | The angle between the wall normal and the axis, in radians. | It must be from 0 to about 3.14159. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

- **Example:**

```go
  v, err := platesshells.EllipsoidPressure(100000.0, 2, 1, 0.7)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [133480.2637 -32709.24326]
```

### `TorusPressure`

- **In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

- **Call:** `TorusPressure[T Float](p, a, r0, phi T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `T` | force per area | The inner pressure, in force on each area. | It must be finite. |
  | `a` | `T` | length | The radius of the tube, in a length unit. | It must be finite and more than 0. |
  | `r0` | `T` | length | The distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
  | `phi` | `T` | radians | The angle round the tube, in radians. | It must be finite. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

- **Example:**

```go
  v, err := platesshells.TorusPressure(100000.0, 0.5, 2, 0.7)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [46532.15175 25000]
```

### `SphericalDomeWeight`

- **In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

- **Call:** `SphericalDomeWeight[T Float](g, radius, phi T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | force | The weight of the dome skin on each area, in a force unit on each area. A weight that pulls down is positive. | It must be finite. |
  | `radius` | `T` | length | The radius of the sphere, in a length unit. | It must be finite and more than 0. |
  | `phi` | `T` | radians | The angle from the top of the dome, in radians. | It must be from 0 up to, but not including, 3.14159. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

- **Example:**

```go
  v, err := platesshells.SphericalDomeWeight(1000, 10, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [-5325.997484 -3449.828135]
```

### `SphericalDomeSnow`

- **In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

- **Call:** `SphericalDomeSnow[T Float](s, radius, phi T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `T` | force | The load on each area of the ground, in a force unit on each area. | It must be finite. |
  | `radius` | `T` | length | The radius of the sphere, in a length unit. | It must be finite and more than 0. |
  | `phi` | `T` | radians | The angle from the top of the dome, in radians. | It must be from 0 to 1.5708 (a quarter turn). |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

- **Example:**

```go
  v, err := platesshells.SphericalDomeSnow(800, 10, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [-4000 -2161.209223]
```

### `ConicalRoofWeight`

- **In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

- **Call:** `ConicalRoofWeight[T Float](g, alpha, s T) ([2]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `g` | `T` | force | The weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
  | `alpha` | `T` | radians | The half angle at the tip of the cone, in radians. It is not the angle to the ground. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
  | `s` | `T` | length | The distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

- **Result:** `[2]T`, a fixed array. `n_meridian` is the meridian force, `n_hoop` is the hoop force. The units follow the units of the inputs. two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the balance of forces of a thin cone with no bending.

- **Example:**

```go
  v, err := platesshells.ConicalRoofWeight(1000, 0.5, 4)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [-2278.987855 -1047.645462]
```

### `CylinderEdge`

- **In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

- **Call:** `CylinderEdge[T Float](plate *Plate[T], radius T, loads [2]T, x T) ([4]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The wall material and thickness, from `Plate::new`. | Its thickness must be the thickness of the shell. |
  | `radius` | `T` | length | The radius of the pipe, in a length unit. | It must be finite and more than 0. |
  | `loads` | `[2]T` | force | Two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. | Both must be finite. |
  | `x` | `T` | length | The distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

- **Result:** `[4]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mx` is the bending moment, `qx` is the shear force. The units follow the units of the inputs. four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Correct the argument that the field `Name` gives, so that it follows the limits in the table.
- **Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

- **Example:**

```go
  plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.CylinderEdge(plate, 1, [2]float64{100, 50}, 0.2)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.10g\n", v)
```

```text
  [7.841907449e-07 -2.6080074e-06 12.64002667 -296.0698541]
```

### `SeriesSumST`

- **In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

- **Call:** `SeriesSumST[T Float](maxTerms uint32, relTol T, term func(k uint32) T) (sum T, terms uint32, err error)`. Use `float64` for `T`. For single precision, use `float32` and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `maxTerms` | `uint32` | none | The most terms to add. | It must be 1 or more. |
  | `relTol` | `T` | none | The relative size of the last term against the sum, at which to stop. | It must be finite and more than 0. |
  | `term` | `func(k uint32) T` | none | The function that gives the term with index `k`, counted from 0. | Each term and the sum must be finite. |

- **Result:** the sum, and `terms`, the number of terms used.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `relTol` is not finite or not more than 0, `maxTerms` is 0, a term or the sum is not finite, or the stop rule does not hold within `maxTerms` terms (the name is then `max_terms`). The sum is 0 and `terms` is 0.
- **Method:** It stops after term `k` when `abs(term) <= relTol * abs(sum)`. This is not a test of convergence: a slow divergent series can stop it. Check convergence yourself.

- **Example:**

```go
  term := func(k uint32) float64 { return math.Pow(0.5, float64(k)) }
  sum, terms, err := platesshells.SeriesSumST(200, 1e-4, term)
  if err != nil {
	panic(err)
  }
  fmt.Println(sum, terms)
```

```text
  1.9998779296875 14
```

### `SeriesSumAitken`

- **In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

- **Call:** `SeriesSumAitken[T Float](maxTerms uint32, relTol T, term func(k uint32) T) (sum T, terms uint32, err error)`. Use `float64` for `T`. For single precision, use `float32` and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `maxTerms` | `uint32` | none | The most terms to add. | It must be 3 or more. |
  | `relTol` | `T` | none | The relative size of two successive guesses of the sum, at which to stop. | It must be finite and more than 0. |
  | `term` | `func(k uint32) T` | none | The function that gives the term with index `k`, counted from 0. | Each term and the sum must be finite. |

- **Result:** the extrapolated sum, and `terms`, the number of terms used.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `relTol` is not finite or not more than 0, `maxTerms` is less than 3, a term, the sum or the extrapolated sum is not finite, or two guesses do not agree within `maxTerms` terms. The sum is 0 and `terms` is 0.
- **Method:** The guess from the partial sums `p(n-2)`, `p(n-1)`, `p(n)` is `p(n) - (p(n) - p(n-1))**2 / (p(n) - 2 p(n-1) + p(n-2))`. It stops when two guesses agree to `relTol`.

- **Example:**

```go
  term := func(k uint32) float64 { return math.Pow(0.5, float64(k)) }
  sum, terms, err := platesshells.SeriesSumAitken(200, 1e-4, term)
  if err != nil {
	panic(err)
  }
  fmt.Println(sum, terms)
```

```text
  2 4
```

### `AnnularUniformEdges`

- **In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

- **Call:** `AnnularUniformEdges[T Float](plate *Plate[T], edges [2]AnnularEdge, a, b, q, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `NewPlate`. | Finite number. |
  | `edges` | `[2]AnnularEdge` | none | The support of the edges, in the order `[inner, outer]`: `AnnularSimplySupported`, `AnnularClamped`, `AnnularGuided` or `AnnularFree`. | At least one edge must be simply supported or clamped. |
  | `a` | `T` | length | The outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | `T` | length | The inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `q` | `T` | force per area | The pressure, in force on each area. | It must be finite. |
  | `r` | `T` | length | The distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** `[5]T`, a fixed array: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The deflection is a length, the slope is in radians, the moments are moments for each unit of length, and the shear force is a force for each unit of length. At `r` equal to `c` the shear force is the limit from the outer side.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. The checks run in this order: `edges`, `a`, `b`, `q`, `r`. The error can also name `result` when the equations are singular or a number is not finite. Correct the argument that the field `Name` gives.
- **Method:** It integrates the radial plate equation of the ring and solves four edge conditions, two on each rim.

- **Example:**

```go
  plate, err := platesshells.NewPlate(12, 1, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.AnnularUniformEdges(plate,
  	[2]platesshells.AnnularEdge{platesshells.AnnularClamped, platesshells.AnnularFree},
  	1, 0.2, 1, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", v)
```

```text
  [0.0132129 0.0658099 -0.106644 -0.163613 0.75]
```


### `AnnularRing`

- **In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

- **Call:** `AnnularRing[T Float](plate *Plate[T], edges [2]AnnularEdge, a, b, p, c, r T) ([5]T, error)`. Use `float64` for `T`. For single precision, use `float32` for all numbers, and the call stays the same.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `plate` | `*Plate[T]` | none | The plate from `NewPlate`. | Finite number. |
  | `edges` | `[2]AnnularEdge` | none | The support of the edges, in the order `[inner, outer]`: `AnnularSimplySupported`, `AnnularClamped`, `AnnularGuided` or `AnnularFree`. | At least one edge must be simply supported or clamped. |
  | `a` | `T` | length | The outer radius, in a length unit. | It must be finite and more than 0. |
  | `b` | `T` | length | The inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
  | `p` | `T` | force | The total force on the ring. | It must be finite. |
  | `c` | `T` | length | The radius of the ring. | It must be from `b` to `a`. |
  | `r` | `T` | length | The distance from the centre where you want the result. | It must be from `b` to `a`. |

- **Result:** `[5]T`, a fixed array: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The deflection is a length, the slope is in radians, the moments are moments for each unit of length, and the shear force is a force for each unit of length. At `r` equal to `c` the shear force is the limit from the outer side.
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. The checks run in this order: `edges`, `a`, `b`, `p`, `c`, `r`. The error can also name `result` when the equations are singular or a number is not finite. Correct the argument that the field `Name` gives.
- **Method:** It integrates the radial plate equation with the jump of the shear force at the ring and solves four edge conditions.

- **Example:**

```go
  plate, err := platesshells.NewPlate(12, 1, 0.3)
  if err != nil {
  	panic(err)
  }
  v, err := platesshells.AnnularRing(plate,
  	[2]platesshells.AnnularEdge{platesshells.AnnularClamped, platesshells.AnnularFree},
  	1, 0.2, 1, 0.6, 0.5)
  if err != nil {
  	panic(err)
  }
  fmt.Printf("%.6g\n", v)
```

```text
  [0.00372269 0.0173048 -0.0121308 -0.0382487 0.31831]
```

## Errors

There is one sentinel, `ErrInvalidInput`, and one concrete error type, `*InvalidInputError`. An input that is NaN, infinite or outside its domain gives an error. The checks follow the argument order and report the first failure. The result array holds zeros when there is an error.

- `errors.Is(err, platesshells.ErrInvalidInput)` is true for each error of this package.
- `errors.As` with a `*platesshells.InvalidInputError` gives the fields `Name` (the argument) and `Reason` (what is wrong).
- The text of the error is `invalid input {name}: {reason}`, the same as the Rust `Display`.

## Number types

Each function is generic. The type set `Float` accepts `~float32 | ~float64`, with named types too. All numbers in one call have the same type `T`. Use `float64` when you can. Use `float32` for single precision, and the results are `float32`. The count `terms` is always a `uint32`.

## Accuracy

The tests compare every result with reference values that come from a high-precision calculation of the same formulas. The reference was made with 60 digits. The largest difference is 80.20 units of rounding for `float64` and 58.97 units of rounding for `float32`. A unit of rounding is the size of the last digit that the number type keeps. The tests of this package also hold every result inside a limit for each test row. The limit is `|y - o| <= k * eps * scale`, where `eps` is the rounding unit of the type. The Go `math` functions use other methods than the Rust `libm` library. A Go result can differ from the Rust result in the last bits. The results are not the same bit for bit.

## Release notes

Newest first. This list shows only what a Go user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

- **0.1.1 (2026-12-08):** The Go package is in the repository. Build it from a checkout, as the Install section shows. It was not yet on the module proxy in 0.1.1; v0.1.2 is.
- **0.1.0 (2026-12-08):** First release of the Rust crate. The Go package ports its 19 functions, and the types `Plate` and `Edge`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

## Technical notes

The release tags of this package have the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/CHANGELOG.md).

The tests replay the reference rows of the repository. Go tests run the examples of this page: each example block is compiled and run, and its output is compared with the text block after it. The docs of the binding are in https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/go.md and on https://pkg.go.dev/ricemath.com/plates-shells.

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`, `circular_offcentre`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
