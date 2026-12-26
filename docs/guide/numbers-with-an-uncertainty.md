# Use numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

Use this page when you know how well you know an input, for example a pressure of 10000 N/m^2 that is good to 500 N/m^2. The library then gives each result with a standard deviation. Use the plain call when you do not need that. Start with the [circular plate guide](circular-plate-deflection-and-moments.md) if you have not used the library before.

In Rust, the measured-number types (`Measured`, `Uncertain`, `Warning`, `Unavailable`) are shared by the ricemath libraries: they come from `ricemath-core` (`ricemath_core::measured`). A measured value from one library goes into this library with no conversion.

## When to use it

Use an uncertain call when each input is a measurement with a known spread. Use a plain call when the inputs are exact or you do not know their spread. You can change from one to the other later, one call at a time.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its argument types, its error messages and its result type. It gives the same result bits and is not slower. It has no new argument, and you install nothing more. A program that never uses an uncertain number does not see any of the new names.

## What std_dev means

Each input becomes one measured number: a value and its `std_dev`, in the order of the plain function. The `std_dev` is the standard deviation of that input. It has the unit of the input. For a temperature it is a difference. A `std_dev` of 0 is an exact input. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The value of an uncertain result has the same bits as the plain result. Its `std_dev` is a first-order estimate: the library combines the slopes of the result with the standard deviations of the inputs. If all inputs are exact, the `std_dev` of the result is 0.

## Worked example: plain and uncertain side by side

The plain call of a clamped round plate under an even pressure:

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, _slope, _mr, _mt, _qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
    println!("deflection {w:.6e}");
    Ok(())
}
```

Printed result:

```text
deflection 2.856445e-4
```

The uncertain call. The pressure is 10000 N/m^2 with a `std_dev` of 500 N/m^2. The other inputs are exact:

```rust
use ricemath_plates_shells::circular::circular_uniform_u;
use ricemath_plates_shells::uncertain::Measured;
use ricemath_plates_shells::{Edge, Plate};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let plate = Plate::new_u(
        Measured::exact(210e9_f64),
        Measured::exact(0.01),
        Measured::exact(0.3),
    )?;
    let q = Measured::new(1e4, 500.0)?;
    let result = circular_uniform_u(
        &plate,
        Edge::Clamped,
        Measured::exact(0.5),
        q,
        Measured::exact(0.25),
    )?;
    let w = result.w.map_err(|e| e.to_string())?;
    println!("deflection {:.6e} +/- {:.6e}", w.value, w.std_dev);
    Ok(())
}
```

Printed result:

```text
deflection 2.856445e-4 +/- 1.428223e-5
```

The value is the same in both calls. The `std_dev` is 5 percent of it, as the pressure has 5 percent of spread and the deflection is in proportion to the pressure.

The same step in each language that has it. The plain call is first; the uncertain call needs only the measured numbers:

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `plates.circular_uniform(plate, edge, a, q, r)` | the same call, with `(value, std_dev)` objects for the numbers |
| R | `circular_uniform(p, "clamped", a, q, r)` | the same call, with `uncertain(value, std_dev)` for the numbers |
| Go | `CircularUniform(plate, edge, a, q, r)` | `CircularUniformU(mplate, edge, Exact(a), Measured{Value: q, StdDev: s}, Exact(r))` |
| Java | `PlatesShells.circularUniform(plate, edge, a, q, r)` | the same name, with `Measured` and `MeasuredPlate` |
| C# | `PlatesShells.CircularUniform(plate, edge, a, q, r)` | the same name, with `Measured` and `MeasuredPlate` |
| JavaScript | `f.circularUniform(...)` with numbers | the same call, with `{value, stdDev}` objects |
| C | `rm_platesshells_*` with `double` | the `_u` call with `rm_measured` |
| Excel | `PLATESSHELLS.CIRCULAR_UNIFORM` | `PLATESSHELLS.CIRCULAR_UNIFORM_U` with value and std_dev cells |

Each language page shows a complete example: [Python](../../python/README.md), [R](../../r/README.md), [Go](../go.md), [Java](../../java/README.md), [C#](../../csharp/README.md), [C](../c-api.md), [Excel](../excel.md), [Perl](../perl.md), [MATLAB and Octave](../matlab.md), [Ada](../ada.md), [Fortran](../../fortran/README.md), [COBOL](../../cobol/README.md).

In JavaScript, Perl and MATLAB the inputs count as independent. These languages take no correlation matrix.

## Read a warning

A warning tells you that an input is near an end of its range: the value plus or minus 2 standard deviations leaves the range. You still get the full result. The warning names the input. It is never silent. A value that is outside the range is an error, as in the plain call.

In Rust the result has a warning and its text names the input:

```rust
use ricemath_plates_shells::circular::circular_uniform_u;
use ricemath_plates_shells::uncertain::Measured;
use ricemath_plates_shells::{Edge, Plate};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let plate = Plate::new_u(
        Measured::exact(210e9_f64),
        Measured::exact(0.01),
        Measured::exact(0.3),
    )?;
    let result = circular_uniform_u(
        &plate,
        Edge::Clamped,
        Measured::exact(0.5),
        Measured::exact(1e4),
        Measured::new(0.0, 0.01)?,
    )?;
    let w = result.w.map_err(|e| e.to_string())?;
    println!("{}", w.warning.map_or(String::new(), |x| x.to_string()));
    Ok(())
}
```

Printed result:

```text
near_limit: r
```

In the other languages the warning is a field or an object of the result that names the input: `NearLimitWarning` in Python, `near_limit_warning` in R, `Warning` in Go, `warnings()` in Java, `Warnings` in C#, and a note in C. See the language pages.

Near a corner, where the formula changes but the result is continuous to within 1 percent of its spread, you get the result with the same warning. The larger of the `std_dev` values of the two sides is given.

## An output that is not available

Near a jump of the result, the first-order estimate cannot give a correct `std_dev`. Then that output is not available, and it comes with a reason. The other outputs are normal. In Rust the field is an `Err` that holds the reason; in Python it is `None`, in R `NA`, in Go `NaN` with an error. A function that has one output, or no output left, gives an error. To go on, move the nominal value away from the jump, or reduce its `std_dev`, or use the plain call for that result. The library never gives a wrong +/- value.

## Correlated inputs

Without more information the inputs count as independent. If two inputs have linked errors, use the `propagate` form of the function (`_propagate` in Rust and C, `Propagate` in Go, Java and C#). It takes all values, all standard deviations and a correlation matrix. It also gives the slope of each result with respect to each input. The variance of a result is the sum over all pairs i and j of the slope of i, the slope of j, the `std_dev` of i, the `std_dev` of j and the correlation of i and j. A missing matrix is the identity matrix.

## The method is first order

The `std_dev` comes from the slopes of the result at the nominal point. It is accurate when the inputs have a small spread, so that the result is almost a straight line over 2 standard deviations. If the spread is large, or the result bends strongly, check the answer with the plain call at the two ends of the range.

## Functions

Only the functions with real number inputs take uncertain numbers. [The function reference](../pages/functions.md) lists, for each function, the uncertain form, the limits and corners that give a warning, and the jumps where an output is not available. Functions with arrays of numbers take plain numbers only.

## Related

[Index of guides](index.md), [circular plate guide](circular-plate-deflection-and-moments.md), [all function signatures](../../README.md#function-index).

## Release notes

Numbers with an uncertainty are new in release 0.1.2. The plain calls do not change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
