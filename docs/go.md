# Pure Go plates and shells

## Status

The pure Go package ports every numeric function of the Rust crate. Each release is the git tag `go/v<version>`.

| Part | Work | Status |
|---|---|---|
| 1 | Module, floating types, plates, errors, circular uniform load, fixture reader | done |
| 2 | Annular plates | done |
| 3 | Circular point and patch loads | done |
| 4 | Long cylinder edge bending | done |
| 5 | Dome loads and Levy series | done |
| 6 | Membrane pressure and Navier series | done |
| 7 | Document, checked examples and README link | done |

## Use

The module path is `ricemath.com/plates-shells` and the
package name is `platesshells`. Use Go 1.24 or newer. The package uses only the Go
standard library, with no third-party modules.

Install the module from the module proxy:

```sh
go get ricemath.com/plates-shells@latest
```

See [go/README.md](../go/README.md) for the install steps and an example.

Import it with:

```go
import platesshells "ricemath.com/plates-shells"
```

## API

The type set `Float` accepts `~float32 | ~float64`, including named types with
those underlying types. Generic numeric functions return a fixed array and an
`error`; `NewPlate` returns `(*Plate[T], error)`. Use `NewPlate` to construct the
plate before passing it to a function, and check the error before using it.

| Rust item | Go name |
|---|---|
| `Float` | `Float` |
| `Plate<T>` | `Plate[T]` (fields `E`, `H`, `Nu`, `D`) |
| `Plate::new` | `NewPlate` |
| `Edge` | `Edge` |
| `Edge::SimplySupported` | `EdgeSimplySupported` |
| `Edge::Clamped` | `EdgeClamped` |
| `Error` | `error` |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError` (fields `Name`, `Reason`), sentinel `ErrInvalidInput` |
| `VERSION` | `Version` |
| `circular_uniform` | `CircularUniform` |
| `circular_point` | `CircularPoint` |
| `circular_patch` | `CircularPatch` |
| `circular_offcentre` | `CircularOffcentre` |
| `annular_uniform` | `AnnularUniform` |
| `annular_inner_load` | `AnnularInnerLoad` |
| `navier_uniform` | `NavierUniform` |
| `navier_patch` | `NavierPatch` |
| `navier_point` | `NavierPoint` |
| `levy_simply_supported` | `LevySimplySupported` |
| `levy_clamped` | `LevyClamped` |
| `sphere_pressure` | `SpherePressure` |
| `cylinder_pressure` | `CylinderPressure` |
| `cone_pressure` | `ConePressure` |
| `ellipsoid_pressure` | `EllipsoidPressure` |
| `torus_pressure` | `TorusPressure` |
| `spherical_dome_weight` | `SphericalDomeWeight` |
| `spherical_dome_snow` | `SphericalDomeSnow` |
| `conical_roof_weight` | `ConicalRoofWeight` |
| `cylinder_edge` | `CylinderEdge` |

Use one consistent unit system throughout. Lengths and deflections use length;
Young's modulus and pressures use force/area; Poisson's ratio and slopes are
dimensionless; angles are radians. Plate moments are moments per unit length
(force), shears and membrane forces are force/length. Point loads and
`AnnularInnerLoad` take a total force. Dome weight is force per shell area; snow
is force per horizontal area.

Circular and annular results are `[w, slope, mr, mt, qr]`; rectangular results
are `[w, mx, my, mxy]`; membrane and dome results are `[meridian, hoop]` (axial,
hoop for the cylinder); cylinder edge results are `[w, slope, mx, qx]`; the off-centre circular result is
`[w, mr, mt, mrt]`.
Deflection is positive in the direction of positive load, and membrane tension
is positive. Series take `terms uint32` from the caller and return that partial
sum; they do not choose a convergence tolerance. See the Go function comments
for argument domains and coordinate conventions.

## Errors

There is one sentinel, `ErrInvalidInput`, and one concrete error type,
`*InvalidInputError`. A failing input is NaN, infinite or outside its domain.
Checks follow argument order and report the first failure. Plate material
inputs are checked by `NewPlate` before calling plate functions.

Use `errors.Is(err, platesshells.ErrInvalidInput)` to classify an error, including
one wrapped with `%w`. Use `errors.As(err, &detail)` with
`var detail *platesshells.InvalidInputError` to read `Name` and `Reason`.

`InvalidInputError.Error()` has the same text as Rust's `Display`:
`invalid input {name}: {reason}`. For example,
`invalid input e: must be finite and greater than 0`. The sentinel's own text is
`invalid input`; the concrete error holds the argument and reason. The checked
error example below shows both operations.

## Results and bits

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

## Example

The following marked bodies come from `go/example_test.go`. They run as
separate example functions; imports are `fmt`, `errors` (for the second body),
and the `platesshells` module above. Values use the units you supply.

```go
plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
if err != nil {
	panic(err)
}
v, err := platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0)
if err != nil {
	panic(err)
}
fmt.Printf("CircularUniform [w slope mr mt qr]: %.10g\n", v)
```

```go
// The circular_uniform bad_e row fails while constructing its plate.
plate, err := platesshells.NewPlate(0.0, 0.02, 0.3)
if err == nil {
	_, err = platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0.1)
}
fmt.Printf("Invalid input: %t\n", errors.Is(err, platesshells.ErrInvalidInput))
var detail *platesshells.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
	fmt.Printf("Error: %s\n", err)
}
```

<!-- expected output of go/example_test.go -->
```text
CircularUniform [w slope mr mt qr]: [0.02096191406 -0 4640.625 4640.625 -0]
Invalid input: true
Argument: e; reason: must be finite and greater than 0
Error: invalid input e: must be finite and greater than 0
```

## Uncertainty

Plain calls do not change: same signature, same result bits, no new argument.

A later, optional step gives each input as a measured number (`Measured{Value, StdDev}`, in the
order of the plain call). The plain call and the uncertain call side by side:

```go
plate, _ := platesshells.NewPlate(210e9, 0.02, 0.3)
plain, _ := platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0)

mplate, _ := platesshells.NewPlateU(platesshells.Exact(210e9), platesshells.Exact(0.02), platesshells.Exact(0.3))
res, _ := platesshells.CircularUniformU(mplate, platesshells.EdgeSimplySupported,
	platesshells.Exact(1.5), platesshells.Measured[float64]{Value: 10000, StdDev: 500}, platesshells.Exact(0))
// res[0].Value has the same bits as plain[0]; res[0].StdDev is the first-order deviation.
```

Each `U` function has a `Propagate` form that takes slices and a correlation matrix and gives the
full gradient. A nominal value within 2 standard deviations of a limit gives the result with a
`Warning` that names the input. An output that first-order uncertainty cannot give has NaN and an
`Err`. `errors.As` reads `*StdDevError`, `*CorrelationError` and `*UnavailableError`. See the
[guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md).
