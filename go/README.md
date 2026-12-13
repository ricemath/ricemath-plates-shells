# platesshells, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

## Words to know

- **Plate:** a thin flat slab. Its thickness is small when you compare it with its width.
- **Shell:** a thin curved skin, such as a dome, a cone, a pipe or a tank.
- **Load:** a force that pushes on the part. A pressure is a load that spreads over an area. A point force pushes on one spot.
- **Pressure:** force on each unit of area, for example newtons on each square metre.
- **Deflection:** how far a point of the plate moves out of its flat plane.
- **Slope:** how steeply the plate surface tilts at a point.
- **Bending moment:** the turning effort inside a plate, for each unit of length. It makes the plate curve.
- **Shear force:** the effort inside a plate that tries to cut it across, for each unit of length.
- **Membrane force:** a pull or push that acts along the skin of a thin shell. In this theory the shell does not bend.
- **Meridian force:** the membrane force along a line from the top of a shell to its base.
- **Hoop force:** the membrane force around the shell, like the pull in a barrel hoop.
- **Young's modulus:** a number for the stiffness of a material. A high number means a stiff material.
- **Poisson's ratio:** a number for how much a material gets thinner when you stretch it.
- **Flexural rigidity:** a number for how much a plate resists bending. Thicker and stiffer plates have a higher number.
- **Simply supported edge:** an edge that rests on a support. It cannot move down, but it can turn.
- **Clamped edge:** an edge that is held fixed. It can neither move nor turn.
- **Series:** a long sum of simple terms. More terms give a more exact answer. The library lets you choose how many terms.
- **Radian:** a unit for angles. A half turn is about 3.14159 radians. To change degrees to radians, multiply by 3.14159 and divide by 180.

Use double precision when you can. Use one system of units for all inputs, for example newtons and metres. The results are then in the same system.


## Install

The package is in this repository. It has no released Go module today. Use Go 1.24 or later. It uses only the standard library. It needs no C compiler.

From a checkout, build and check the package:

```sh
cd go
go build ./...
go test ./...
```

Import with `import platesshells "ricemath.com/plates-shells"`.
Put a standalone program in a folder such as `go/cmd/demo/main.go`.
Run it from `go/` with `go run ./cmd/demo`.
The package builds for Linux, macOS, Windows and JavaScript/WebAssembly.
The checked targets include arm64, amd64 and big-endian s390x.

## Quick start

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

This complete program shows how to read an error.

```go
package main

import (
 "errors"
 "fmt"
 platesshells "ricemath.com/plates-shells"
)

func main() {
 _, err := platesshells.NewPlate(0.0, 0.02, 0.3)
 fmt.Println("Invalid input:", errors.Is(err, platesshells.ErrInvalidInput))
 var detail *platesshells.InvalidInputError
 if errors.As(err, &detail) { fmt.Printf("%s: %s\n", detail.Name, detail.Reason) }
}
```

```text
Invalid input: true
e: must be finite and greater than 0
```

## Functions

Use one consistent unit system. The tables use newtons (N), metres (m), and pascals (Pa).
The unit `1` means no unit. A positive deflection follows a positive load.
A positive membrane force is a pull. A negative membrane force is a push.
Series return the requested partial sum. Check convergence by increasing `terms`.
Navier moments near a point load can need many terms.

`Float` accepts `~float32 | ~float64`, including named types.
`Plate[T]` has fields `E`, `H`, `Nu`, `D`. Use `NewPlate` to construct it.
`Edge` is `EdgeSimplySupported` or `EdgeClamped`.
`Version` names the version of the Rust API used by this package.

| Function | Use |
|---|---|
| [`NewPlate`](#newplate) | Make a plate. |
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

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**Call:** `func NewPlate[T Float](e, h, nu T) (*Plate[T], error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `T` | Pa = N/m² | Young's modulus of the material, in a pressure unit such as pascals. | Finite and > 0. |
| `h` | `T` | m | the thickness of the plate, in a length unit such as metres. | Finite and > 0; computed D finite and > 0. |
| `nu` | `T` | 1 | Poisson's ratio, with no unit. | Finite; -1 < nu ≤ 0.5. |

**Result:** `*Plate[T]` and a nil error on success.
`E` is Young's modulus (Pa). `H` is thickness (m).
`Nu` is Poisson's ratio (1). `D` is flexural rigidity (N·m).

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `e` or `h` is not finite or is not more than 0. It also fails when `nu` is not finite or is outside the range. It fails when the rigidity is too large or too small for the number type. Correct the named field to the limits above.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
fmt.Printf("D = %.10g N m\n", plate.D)
```

```text
D = 153846.1538 N m
```

**Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.

### `CircularUniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Call:** `func CircularUniform[T Float](plate *Plate[T], edge Edge, a, q, r T) ([5]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `Edge` | 1 | how the rim is held: simply supported or clamped. | EdgeSimplySupported or EdgeClamped. |
| `a` | `T` | m | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | `T` | Pa = N/m² | the pressure, in force on each area. | It must be finite. A positive value pushes in the direction of positive deflection. |
| `r` | `T` | m | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

**Result:** `[5]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | 1 | slope |
| `2` | N | radial moment per length |
| `3` | N | tangential moment per length |
| `4` | N/m | radial shear force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.02096191406 -0 4640.625 4640.625 -0]
```

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `CircularPoint`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Call:** `func CircularPoint[T Float](plate *Plate[T], edge Edge, a, p, r T) ([5]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `Edge` | 1 | how the rim is held: simply supported or clamped. | EdgeSimplySupported or EdgeClamped. |
| `a` | `T` | m | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `p` | `T` | N | the total force at the centre, in a force unit. | It must be finite. |
| `r` | `T` | m | the distance from the centre where you want the result, in the same length unit. | It must be more than 0 and not more than `a`. |

**Result:** `[5]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | 1 | slope |
| `2` | N | radial moment per length |
| `3` | N | tangential moment per length |
| `4` | N/m | radial shear force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.CircularPoint(plate, platesshells.EdgeSimplySupported, 1.5, 1000, 0.5)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.0005854814999 -0.0004830742403 113.6522246 169.3564547 -318.3098862]
```

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `CircularPatch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Call:** `func CircularPatch[T Float](plate *Plate[T], edge Edge, a, q, c, r T) ([5]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `Edge` | 1 | how the rim is held: simply supported or clamped. | EdgeSimplySupported or EdgeClamped. |
| `a` | `T` | m | the radius of the plate, in a length unit. | It must be finite and more than 0. |
| `q` | `T` | Pa = N/m² | the pressure on the disk, in force on each area. | It must be finite. |
| `c` | `T` | m | the radius of the loaded disk, in the same length unit. | It must be more than 0 and not more than `a`. |
| `r` | `T` | m | the distance from the centre where you want the result, in the same length unit. | It must be from 0 to `a`. |

**Result:** `[5]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | 1 | slope |
| `2` | N | radial moment per length |
| `3` | N | tangential moment per length |
| `4` | N/m | radial shear force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.CircularPatch(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0.5, 0.25)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.00490483218 -0.001818360571 1376.563457 1431.250957 -1250]
```

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `AnnularUniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Call:** `func AnnularUniform[T Float](plate *Plate[T], edge Edge, a, b, q, r T) ([5]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `Edge` | 1 | how the outer rim is held: simply supported or clamped. | EdgeSimplySupported or EdgeClamped. |
| `a` | `T` | m | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | `T` | m | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `q` | `T` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `r` | `T` | m | the distance from the centre where you want the result. | It must be from `b` to `a`. |

**Result:** `[5]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | 1 | slope |
| `2` | N | radial moment per length |
| `3` | N | tangential moment per length |
| `4` | N/m | radial shear force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.AnnularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 0.3, 10000, 0.8)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.01560129236 -0.01984659615 2719.138123 4288.895762 -3437.5]
```

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `AnnularInnerLoad`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Call:** `func AnnularInnerLoad[T Float](plate *Plate[T], edge Edge, a, b, p, r T) ([5]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `edge` | `Edge` | 1 | how the outer rim is held: simply supported or clamped. | EdgeSimplySupported or EdgeClamped. |
| `a` | `T` | m | the outer radius, in a length unit. | It must be finite and more than 0. |
| `b` | `T` | m | the inner radius, in the same length unit. | It must be more than 0 and less than `a`. |
| `p` | `T` | N | the total force on the whole inner edge, in a force unit. | It must be finite. Do not give a force for each length. |
| `r` | `T` | m | the distance from the centre where you want the result. | It must be from `b` to `a`. |

**Result:** `[5]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | 1 | slope |
| `2` | N | radial moment per length |
| `3` | N | tangential moment per length |
| `4` | N/m | radial shear force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.AnnularInnerLoad(plate, platesshells.EdgeSimplySupported, 1.5, 0.3, 1000, 0.8)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.0005434806873 -0.0007873570502 47.57812767 152.0609221 -198.9436789]
```

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `NavierUniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Call:** `func NavierUniform[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `[2]T` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `q` | `T` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `at` | `[2]T` | m | the point `[x, y]` where you want the result. The origin is at one corner. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `terms` | `uint32` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** `[4]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | N | x moment per length |
| `2` | N | y moment per length |
| `3` | N | twisting moment per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.NavierUniform(plate, [2]float64{2, 3}, 1000, [2]float64{1, 1.5}, 25)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.0008032985889 324.664939 199.4080644 -8.248835494e-31]
```

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `NavierPatch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Call:** `func NavierPatch[T Float](plate *Plate[T], size [2]T, q T, patch [4]T, at [2]T, terms uint32) ([4]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `[2]T` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `q` | `T` | Pa = N/m² | the pressure on the patch, in force on each area. | It must be finite. |
| `patch` | `[4]T` | m | four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. | The sides must be more than 0. The whole patch must be inside the plate. |
| `at` | `[2]T` | m | the point `[x, y]` where you want the result. The origin is at one corner. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `terms` | `uint32` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** `[4]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | N | x moment per length |
| `2` | N | y moment per length |
| `3` | N | twisting moment per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.NavierPatch(plate, [2]float64{2, 3}, 1000, [4]float64{1, 1.5, 0.5, 0.5}, [2]float64{1, 1.5}, 25)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[9.24296988e-05 55.24704403 46.04323734 -2.767323654e-31]
```

**Method:** It adds the terms of a double sine series with the load of the patch.

### `NavierPoint`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Call:** `func NavierPoint[T Float](plate *Plate[T], size [2]T, p T, load, at [2]T, terms uint32) ([4]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `[2]T` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `p` | `T` | N | the force, in a force unit. | It must be finite. It is a force and not a pressure. |
| `load` | `[2]T` | m | the point `[x, y]` where the force acts. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `at` | `[2]T` | m | the point `[x, y]` where you want the result. | Finite; 0 ≤ x ≤ a and 0 ≤ y ≤ b. |
| `terms` | `uint32` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** `[4]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | N | x moment per length |
| `2` | N | y moment per length |
| `3` | N | twisting moment per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.NavierPoint(plate, [2]float64{2, 3}, 1000, [2]float64{0.5, 1}, [2]float64{1, 1.5}, 25)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.0002015882381 71.98034708 44.53757426 -17.32167972]
```

**Method:** It adds the terms of a double sine series with the load of one force.

### `LevySimplySupported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Call:** `func LevySimplySupported[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `[2]T` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. |
| `q` | `T` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `at` | `[2]T` | m | the point `[x, y]` where you want the result. | The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. |
| `terms` | `uint32` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** `[4]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | N | x moment per length |
| `2` | N | y moment per length |
| `3` | N | twisting moment per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.LevySimplySupported(plate, [2]float64{2, 3}, 1000, [2]float64{1, 0}, 25)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.0008032983048 324.6549226 199.3751956 0]
```

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `LevyClamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Call:** `func LevyClamped[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `size` | `[2]T` | m | the two side lengths `[a, b]`, in a length unit. | Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. |
| `q` | `T` | Pa = N/m² | the pressure, in force on each area. | It must be finite. |
| `at` | `[2]T` | m | the point `[x, y]` where you want the result. | The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. |
| `terms` | `uint32` | 1 | how many terms of the series to add. | 1 to 4294967295; choose enough terms for convergence. |

**Result:** `[4]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | N | x moment per length |
| `2` | N | y moment per length |
| `3` | N | twisting moment per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.LevyClamped(plate, [2]float64{2, 3}, 1000, [2]float64{1, 0}, 25)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[0.0005539506394 233.9359709 183.7819685 0]
```

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `SpherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Call:** `func SpherePressure[T Float](p, radius T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `radius` | `T` | m | the radius of the ball, in a length unit. | It must be finite and more than 0. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.SpherePressure(100000.0, 2.0)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[100000 100000]
```

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `CylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Call:** `func CylinderPressure[T Float](p, radius T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `radius` | `T` | m | the radius of the cylinder, in a length unit. | It must be finite and more than 0. Do not give the diameter. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | axial force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `p` is not finite. It also fails when `radius` is not finite or not more than 0. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.CylinderPressure(100000.0, 2.0)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[100000 200000]
```

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `ConePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Call:** `func ConePressure[T Float](p, alpha, r0 T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `alpha` | `T` | rad | the half angle at the tip of the cone, in radians. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). |
| `r0` | `T` | m | the radius of the ring where you want the result, in a length unit. | It must be finite and more than 0. Do not give the slant length. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.ConePressure(100000.0, 0.5, 2.0)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[113949.3927 227898.7855]
```

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `EllipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Call:** `func EllipsoidPressure[T Float](p, a, b, phi T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `a` | `T` | m | the radius at the equator, in a length unit. | It must be finite and more than 0. |
| `b` | `T` | m | the half height from the equator to a pole, in the same length unit. | It must be finite and more than 0. |
| `phi` | `T` | rad | the angle between the wall normal and the axis, in radians. | It must be from 0 to about 3.14159. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.EllipsoidPressure(100000.0, 2.0, 3.0, 0.5)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[71379.62504 80494.36089]
```

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `TorusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Call:** `func TorusPressure[T Float](p, a, r0, phi T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | Pa = N/m² | the inner pressure, in force on each area. | It must be finite. |
| `a` | `T` | m | the radius of the tube, in a length unit. | It must be finite and more than 0. |
| `r0` | `T` | m | the distance from the axis of the ring to the centre of the tube, in the same length unit. | It must be finite and more than `a`. |
| `phi` | `T` | rad | the angle round the tube, in radians. | It must be finite. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.TorusPressure(100000.0, 1.0, 3.0, 0.5)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[93110.56476 50000]
```

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `SphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Call:** `func SphericalDomeWeight[T Float](g, radius, phi T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `T` | Pa = N/m² | the weight of the dome skin on each area, in a force unit on each area. | It must be finite. A weight that pulls down is positive. |
| `radius` | `T` | m | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | `T` | rad | the angle from the top of the dome, in radians. | It must be from 0 up to, but not including, 3.14159. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.SphericalDomeWeight(1000.0, 10.0, 0.5)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[-5325.997484 -3449.828135]
```

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `SphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Call:** `func SphericalDomeSnow[T Float](s, radius, phi T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | Pa = N/m² | the load on each area of the ground, in a force unit on each area. | It must be finite. |
| `radius` | `T` | m | the radius of the sphere, in a length unit. | It must be finite and more than 0. |
| `phi` | `T` | rad | the angle from the top of the dome, in radians. | It must be from 0 to 1.5708 (a quarter turn). |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.SphericalDomeSnow(1000.0, 10.0, 0.5)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[-5000 -2701.511529]
```

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `ConicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Call:** `func ConicalRoofWeight[T Float](g, alpha, s T) ([2]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `T` | Pa = N/m² | the weight of the roof skin on each area, in a force unit on each area. | It must be finite. |
| `alpha` | `T` | rad | the half angle at the tip of the cone, in radians. | It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground. |
| `s` | `T` | m | the distance from the tip along the roof surface, in a length unit. | It must be finite and not negative. |

**Result:** `[2]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | N/m | meridian force per length |
| `1` | N/m | hoop force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order. Correct the named field to the limits above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
v, err := platesshells.ConicalRoofWeight(1000.0, 0.5, 3.0)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[-1709.240891 -785.7340963]
```

**Method:** It uses the balance of forces of a thin cone with no bending.

### `CylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Call:** `func CylinderEdge[T Float](plate *Plate[T], radius T, loads [2]T, x T) ([4]T, error)`.

Use `T = float64` for double precision or `T = float32` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `plate` | `*Plate[T]` | mixed; see below | Material and thickness; use NewPlate first. | E and h finite and > 0; -1 < nu ≤ 0.5; finite positive rigidity. |
| `radius` | `T` | m | the radius of the pipe, in a length unit. | It must be finite and more than 0. |
| `loads` | `[2]T` | [N, N/m] | two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. | Both numbers finite. |
| `x` | `T` | m | the distance from the loaded end along the pipe, in the same length unit. | It must be finite and not negative. |

**Result:** `[4]T` and a nil error on success. Array order follows this table.

| Index | Unit | Meaning |
|---|---|---|
| `0` | m | deflection |
| `1` | 1 | slope |
| `2` | N | axial moment per length |
| `3` | N/m | axial shear force per length |

**Errors:** `*InvalidInputError`, which matches `ErrInvalidInput` with `errors.Is`. `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative. Correct the named field to the limits above.

The plate must also pass the material checks described above.

A nonfinite computed result also gives `*InvalidInputError`. Reduce the load or use a larger number range.

**Example:** Use `fmt` and the `platesshells` import from Quick start.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil { panic(err) }
v, err := platesshells.CylinderEdge(plate, 2, [2]float64{100, 200}, 0.5)
if err != nil { panic(err) }
fmt.Printf("%.10g\n", v)
```

```text
[3.91060445e-07 -4.733288954e-06 -4.390020441 -3.729422501]
```

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

There is one sentinel, `ErrInvalidInput`, and one concrete error type, `*InvalidInputError`. An input that is NaN, infinite or outside its domain gives an error. The checks follow the argument order and report the first failure.

Use `errors.Is(err, platesshells.ErrInvalidInput)` to classify an error. Use `errors.As` with a `*platesshells.InvalidInputError` to read `Name` and `Reason`. The text of the error is `invalid input {name}: {reason}`, the same as the Rust `Display`.

Checks report the first failure in argument order. Plate functions require a plate from `NewPlate`.

## Number types

Use `float64` for double precision and `float32` for single precision.
The type parameter sets the type of the plate, arrays, inputs and result.
Go computes transcendental functions in float64, then converts to T.
Go math and Rust libm can differ in the last bits.

## Accuracy

Tests compare every numeric function with high-precision reference values.
The reference arithmetic uses 60 decimal digits. Rectangular Navier sums also
have a separate double-precision comparison. Tests compare the same partial
sum, so these bounds measure arithmetic error, not the terms left out of a series.

The Go tests use the measured bounds for both number types.
No separate largest measured Go error is recorded. All tested values must stay
within their row bounds. Go results can differ from Rust in the last bits.

## Release notes

### 0.1.1 (2026-12-08)

The Go package is available in this repository. Build from a checkout.
It is not in a Go module registry.

The 0.1.0 Rust release introduced the plate, shell, dome and cylinder formulas
available through this API. It supports both number types.

See the [full release notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

## Technical notes

The Go functions follow the operation steps of the Rust code. Go's `math`
transcendental functions use different algorithms from Rust's `libm`; the Go
wrappers evaluate those functions in `float64` even for `float32`, then convert
back. A Go result can therefore differ from the Rust result in the last bits;
results are not guaranteed to be bit-identical to Rust.

The Go tests hold every result within the tolerance of each fixture row, using
the same bounds as the Rust tests: `|y - o| <= k * eps * scale`. Route X also
checks `|y - x| <= k * eps * scale + |x - o|`. Here `eps` is the precision's
machine epsilon, and `k`, `scale`, `o` and `x` come from that row.

Products that feed a sum are written `T(x*y) + z`: the explicit conversion
rounds the product so no architecture fuses the operations into an FMA. These
operation steps preserve the bounds; they do not promise equal last bits
between Go's math functions and Rust's libm functions.

## Tests

Go tests replay `tests/fixtures/cases.tsv` and `tests/fixtures/cases_f32.tsv`
from the repository root. These generated files cover all numeric functions,
valid values, errors and per-row tolerance bounds. Tests also check mechanical
properties and the correspondence of the 19 numeric exports. The examples in
`go/example_test.go` use the first good row of each example's function in
`cases.tsv`; the error example uses the first `circular_uniform` error row,
`InvalidInput:e`. Numeric output is printed with 10 significant digits.

`TestDocsGoHoldsTheExample` checks both marked example bodies and their output
against this document, and reports the document line for an output mismatch.
`TestDocsGoNamesEveryFunction` checks the names from the existing port map.
Run these focused checks from the repository root:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

Run the complete project gate from the repository root with
`nice -n 10 tools/gate.sh`. Its Go steps use the following commands (the
formatting tools must print no paths):

```sh
# From the repository root:
gofumpt -l go
goimports -l go
# From go/:
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...  # reads go/.golangci.yml from the repository
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The cross builds include big-endian linux/s390x. The gate checks that there is
no `require` directive or `go.sum` in the library module. Missing optional lint
tools are reported as SKIPPED. Without a C compiler, it runs the tests and
benchmarks with `CGO_ENABLED=0` instead of the race detector.



The package follows the Rust operation order. Products that feed a sum use
`T(x*y) + z` to prevent fused operations. Version v0 makes no API stability promise.
Release tags have the form `go/vX.Y.Z` when a Go release is made.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
