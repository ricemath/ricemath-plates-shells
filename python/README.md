# pyrmathplatesshells

This package calculates the deflection, slope, bending moment and shear force of thin elastic plates.
It also calculates the membrane forces and the edge bending of thin shells of revolution.
It is for Python users who need these values from tested formulas.
The plate functions use Kirchhoff plate theory: circular and annular plates, and the Navier and Levy series for rectangular plates.
It is a calculation library of pure mechanics, not a design tool.

## Install

```sh
pip install pyrmathplatesshells
```

The package needs Python 3.11 or later.
The project builds wheels for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
A wheel has no runtime dependency.
Each wheel holds the compiled library, so you do not need a compiler.
Read the [install guide](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python-notes.md).

## Example

Calculate the centre deflection and radial moment of a clamped circular plate under uniform pressure:

```python
import pyrmathplatesshells as plates

plate = plates.Plate(210e9, 0.01, 0.3)
result = plates.circular_uniform(plate, plates.Edge.Clamped, 0.5, 1e4, 0.0)
print(f"w={result.w:.15g} mr={result.mr:.15g}")
```

The example prints this:

```text
w=0.0005078125 mr=203.125
```

The package has no fixed units.
Give every value in one consistent unit system.
For example, use lengths in m, pressures in N/m^2 and moments per unit length in N m/m.
Angles are in radians.

## What you can calculate

Each function returns a frozen dataclass.
Each function has a twin with the suffix `_f32`. The twin passes `float` values to the library as 32-bit numbers.
The result is still a Python `float`.

- Circular plates: `circular_uniform`, `circular_point`, `circular_patch`.
- Annular plates (plates with a hole): `annular_uniform`, `annular_inner_load`.
- Rectangular plates, Navier series: `navier_uniform`, `navier_patch`, `navier_point`.
- Rectangular plates, Levy series: `levy_simply_supported`, `levy_clamped`.
- Pressure vessel shells: `sphere_pressure`, `cylinder_pressure`, `cone_pressure`, `ellipsoid_pressure`, `torus_pressure`.
- Domes and roofs under dead load and snow: `spherical_dome_weight`, `spherical_dome_snow`, `conical_roof_weight`.
- Long cylinder edge bending: `cylinder_edge`.
- Inputs and results: `Plate`, `Edge`, `Result5`, `Result4`, `Result2`, `RectangularResult`.

`Plate(e, h, nu)` is the plate argument.
`Edge` is `Edge.SimplySupported` or `Edge.Clamped`.
Pairs (`size`, `at`, `load`, `loads`) are tuples of two floats. `patch` is a tuple of four floats.
`terms` is an `int`.

## Errors and number types

A function raises an error when an input is NaN, infinite or outside its domain.
The function checks the inputs in the order of its arguments and names the first input that fails.
These error classes exist: `PlatesShellsError` (the base class), `InvalidInputError` (also a `ValueError`),
`NullPointerError` (also a `ValueError`), `PanicError` and `UnknownError` (both also an `ArithmeticError`).
`LibraryNotFoundError` (an `OSError`) means that the compiled library file was not found.
Every error has `status`, `kind`, `kind_name`, `name` (the argument), `reason` and `position`.

```python
import pyrmathplatesshells as plates

try:
    plates.sphere_pressure(1e5, -2.0)
except plates.InvalidInputError as error:
    print(error.name, error.reason)
```

The code prints `radius must be finite and greater than 0`.

## Accuracy

The project compares the results with references: mpmath at 60 digits and numpy in `float64`.
No reference calls this package or its Rust core.
The difference is less than 8 units of rounding of the type in all validated cases.
The exception is `cylinder_edge` (80.2 for `float` and 59.0 for the `_f32` twin).
The package returns the same bits as its Rust core.
The [validation report](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/validation-report.json) has all values.
The project makes no other accuracy claim.

## Rust core

The package calls the Rust crate [ricemath-plates-shells](https://crates.io/crates/ricemath-plates-shells).
The [Python guide](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/python.md) has the full function table and the build from source.

## Licence

MIT OR Apache-2.0.
