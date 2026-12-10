# platesshells

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/plates-shells.svg)](https://pkg.go.dev/ricemath.com/plates-shells)

This package calculates the deflection, slope, moments and shears of elastic plates, and the membrane forces of thin shells. It is a port of the Rust crate `ricemath-plates-shells` of the same repository. It is pure Go and uses the standard library only.

## Install

```sh
go get ricemath.com/plates-shells@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `Float` | Type set `~float32 \| ~float64`. |
| `Plate[T]` | A plate with the fields `E`, `H`, `Nu`, `D`. |
| `NewPlate` | Make a plate. Returns `(*Plate[T], error)`. |
| `Edge` | The edge support. |
| `EdgeSimplySupported` | A simply supported edge. |
| `EdgeClamped` | A clamped edge. |
| `Version` | The version of the Rust crate that this package ports. |
| `CircularUniform` | Circular plate, uniform load. |
| `CircularPoint` | Circular plate, point load. |
| `CircularPatch` | Circular plate, patch load. |
| `AnnularUniform` | Annular plate, uniform load. |
| `AnnularInnerLoad` | Annular plate, load on the inner edge. |
| `NavierUniform` | Rectangular plate, Navier series, uniform load. |
| `NavierPatch` | Rectangular plate, Navier series, patch load. |
| `NavierPoint` | Rectangular plate, Navier series, point load. |
| `LevySimplySupported` | Rectangular plate, Levy series, simply supported. |
| `LevyClamped` | Rectangular plate, Levy series, clamped. |
| `SpherePressure` | Membrane forces of a sphere under pressure. |
| `CylinderPressure` | Membrane forces of a cylinder under pressure. |
| `ConePressure` | Membrane forces of a cone under pressure. |
| `EllipsoidPressure` | Membrane forces of an ellipsoid under pressure. |
| `TorusPressure` | Membrane forces of a torus under pressure. |
| `SphericalDomeWeight` | Spherical dome under its own weight. |
| `SphericalDomeSnow` | Spherical dome under snow. |
| `ConicalRoofWeight` | Conical roof under its own weight. |
| `CylinderEdge` | Edge bending of a long cylinder. |

## Errors

There is one sentinel, `ErrInvalidInput`, and one concrete error type, `*InvalidInputError`. An input that is NaN, infinite or outside its domain gives an error. The checks follow the argument order and report the first failure.

Use `errors.Is(err, platesshells.ErrInvalidInput)` to classify an error. Use `errors.As` with a `*platesshells.InvalidInputError` to read `Name` and `Reason`. The text of the error is `invalid input {name}: {reason}`, the same as the Rust `Display`.

## Accuracy

The Go tests hold every result within the tolerance of each fixture row. The bound is `|y - o| <= k * eps * scale`, where `eps` is the machine epsilon of the precision. Go `math` functions use other algorithms than Rust `libm`. A Go result can differ from the Rust result in the last bits. The results are not bit-identical to Rust.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/plates-shells
- https://github.com/ricemath/ricemath-plates-shells/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
