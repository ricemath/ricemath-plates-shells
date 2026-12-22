# platesshells, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1721 chars by kit>>

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the mat <<cut 318 chars by kit>>

This package is the Go version of the library. It is pure Go and uses the standard library only. It has one function for each calculation, and each function works with `float32` and `float64`. Use one consistent system of units, for example <<cut 43 chars by kit>>

## Install

Go 1.24 or later is needed on Linux, macOS and Windows. The package needs no cgo and no other module. The Go package is not released yet, so `go get` does not work yet. Build it from a checkout:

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

The type set `Float` accepts `~float32 | ~float64`. Use `NewPlate` first to make a plate, because the plate functions need it. Every function returns a fixed array and an error.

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
| [`AnnularUniform`](#annularuniform) | Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. |
| [`AnnularInnerLoad`](#annularinnerload) | Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. |
| [`NavierUniform`](#navieruniform) | Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. |
| [`NavierPatch`](#navierpatch) | Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. |
| [`NavierPoint`](#navierpoint) | Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. |
| [`LevySimplySupported`](#levysimplysupported) | Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. |
| [`LevyClamped`](#levyclamped) | Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. |
| [`SpherePressure`](#spherepressure) | Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. |
| [`CylinderPressure`](#cylinderpressure) | Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. |
| [`ConePressure`](#conepressure) | Tells you the pull in the wall of a thin cone when the pressure inside pushes out. |
| [`EllipsoidPressure`](#ellipsoidpressure) | Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. |
| [`TorusPressure`](#toruspressure) | Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. |
| [`SphericalDomeWeight`](#sphericaldomeweight) | Tells you the forces in the skin of a round dome that carries only its own weight. |
| [`SphericalDomeSnow`](#sphericaldomesnow) | Tells you the forces in the skin of a round dome that carries a load such as snow. |
| [`ConicalRoofWeight`](#conicalroofweight) | Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. |
| [`CylinderEdge`](#cylinderedge) | Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. |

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
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. Cause: `e` or `h` is not finite or not more than 0, `nu` is not finite or outside its range, or the rigidity is too large or too  <<cut 66 chars by kit>>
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

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, sl <<cut 73 chars by kit>>
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or <<cut 172 chars by kit>>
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

- **Result:** `[5]T`, a fixed array. `w` is the deflection, `slope` is the slope, `mr` is the radial moment, `mt` is the tangential moment, `shear` is the shear force. The units follow the units of the inputs. five numbers: `[deflection, sl <<cut 73 chars by kit>>
- **Errors:** the error is a `*InvalidInputError`, and `errors.Is(err, platesshells.ErrInvalidInput)` is true. The array holds zeros. Cause: `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or <<cut 134 chars by kit>>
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
  | `q` | `T` | force per area | The pressure on th
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 39833 bytes)
