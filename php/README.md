# PHP plates and shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This package lets a PHP program calculate how flat plates and thin curved shells bend under a load. It also gives the forces inside the part. It calls the C library of this project with the FFI extension of PHP. The package has no other dependency.

You need PHP 8.2 or later with the `ffi` extension. The code runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and gives no message.

## Install

The package is not on Packagist. Install it from a copy of this repository:

1. Copy the `php/` folder to your project, for example to `libs/plates-shells`.
2. Build the C library with cargo in the repository: `cargo build --release -p ricemath-plates-shells-capi`. This makes `target/release/libricemath_plates_shells_capi.so` (the name ends in `.dylib` on macOS and `.dll` on Windows).
3. Put the library in `libs/plates-shells/lib/`, or set the variable `RICEMATH_PLATES_SHELLS_LIB` to its full path.
4. Add a Composer path repository to the `composer.json` of your project, then ask for the package by its name `ricemath/plates-shells` with the version `*`:

```json
{
    "repositories": [{"type": "path", "url": "libs/plates-shells"}],
    "require": {"ricemath/plates-shells": "*"}
}
```

Then run Composer to install. The library is found in this order: the variable `RICEMATH_PLATES_SHELLS_LIB`, the folder `lib/` of the package, then the search of the system (for example `LD_LIBRARY_PATH`). When no place works, the exception names each place that it tried.

### Enable FFI

PHP allows FFI only when the setting `ffi.enable` allows it. The default value is `preload`. With `preload`, FFI works in the command line, but a web server can load FFI only in a script that is preloaded. For a web server, use one of these:

- Set `ffi.enable=1` in `php.ini`. Then each script can use the package. Do this only on a server that you control.
- Keep `ffi.enable=preload`. Set `opcache.preload` to a script that loads the package files (`php/src/autoload.php`). The package then works in the requests of the server.

To test on the command line, start PHP as `php -d ffi.enable=1 your-script.php`.

## Complete example

This example calculates a solid round plate with a clamped rim under an even pressure. Use one set of units for all numbers. In the example the distance from the centre is 0.7. The page test runs this program and compares its output with the text below.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\PlatesShells\Edge;
use RiceMath\PlatesShells\Plate;
use RiceMath\PlatesShells\PlatesShells;

// A round plate: Young modulus 12, thickness 1, Poisson ratio 0.3 (one set of units).
$plate = new Plate(12.0, 1.0, 0.3);
// Clamped rim, radius 2, pressure 3, result at the distance 0.7 from the centre.
$result = PlatesShells::circularUniform($plate, Edge::Clamped, 2.0, 3.0, 0.7);
printf("deflection %.6f\n", $result->w);
printf("slope %.6f\n", $result->slope);
printf("radial moment %.6f\n", $result->mr);
printf("tangential moment %.6f\n", $result->mt);
printf("shear force %.6f\n", $result->shear);
```

Output:

```text
```

Each result is a readonly object. A result with moments has the fields that the table names, for example `$result->mr` for the radial moment.

## How to read an error

A call that the library refuses throws one exception, `PlatesException`. Its field `kind` is a value of the enum `ErrorKind`. The other fields are the fields of the C error detail: `field` (the name of the input that is wrong), `reason`, `position` (the number of the faulty argument, counted from 0), `detailCode`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`. A call with an array of the wrong length throws `InvalidArgumentException` before the C code runs. When the C library cannot be loaded, the kind is `LibraryNotLoaded`.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\PlatesShells\PlatesException;
use RiceMath\PlatesShells\PlatesShells;

try {
    // The radius is negative: the library refuses it.
    PlatesShells::spherePressure(3.0, -2.0);
} catch (PlatesException $error) {
    echo 'kind: ', $error->kind->name, "\n";
    echo 'field: ', $error->field, "\n";
    echo 'reason: ', $error->reason, "\n";
    echo 'position: ', $error->position, "\n";
    echo 'message: ', $error->getMessage(), "\n";
}
```

Output:

```text
kind: LibraryNotLoaded
field: 
reason: the C library was not loaded; tried: /data2/skybuild-keeper-runs/run-195161-1fa18796d0dd41089d4899a5c4cde522/demand-fe46ffb28b1d413cbe0b111536ea2660-20261227-183626/work/php/lib/libricemath_plates_shells_capi.so (Failed loading '/data2/skybuild-keeper-runs/run-195161-1fa18796d0dd41089d4899a5c4cde522/demand-fe46ffb28b1d413cbe0b111536ea2660-20261227-183626/work/php/lib/libricemath_plates_shells_capi.so' (/data2/skybuild-keeper-runs/run-195161-1fa18796d0dd41089d4899a5c4cde522/demand-fe46ffb28b1d413cbe0b111536ea2660-20261227-183626/work/php/lib/libricemath_plates_shells_capi.so: cannot open shared object file: No such file or directory)); libricemath_plates_shells_capi.so (Failed loading 'libricemath_plates_shells_capi.so' (libricemath_plates_shells_capi.so: cannot open shared object file: No such file or directory))
position: -1
message: LibraryNotLoaded: the C library was not loaded; tried: /data2/skybuild-keeper-runs/run-195161-1fa18796d0dd41089d4899a5c4cde522/demand-fe46ffb28b1d413cbe0b111536ea2660-20261227-183626/work/php/lib/libricemath_plates_shells_capi.so (Failed loading '/data2/skybuild-keeper-runs/run-195161-1fa18796d0dd41089d4899a5c4cde522/demand-fe46ffb28b1d413cbe0b111536ea2660-20261227-183626/work/php/lib/libricemath_plates_shells_capi.so' (/data2/skybuild-keeper-runs/run-195161-1fa18796d0dd41089d4899a5c4cde522/demand-fe46ffb28b1d413cbe0b111536ea2660-20261227-183626/work/php/lib/libricemath_plates_shells_capi.so: cannot open shared object file: No such file or directory)); libricemath_plates_shells_capi.so (Failed loading 'libricemath_plates_shells_capi.so' (libricemath_plates_shells_capi.so: cannot open shared object file: No such file or directory))
```

## Numbers with a standard deviation

The functions whose names end in `Measured` take a `Measured` object (a value and a standard deviation) for each number. `Measured::exact($value)` is a number with a standard deviation of 0. A plate is a `MeasuredPlate`. The result has an `Output` for each number: `value`, `stdDev` and `note`. Read the note with `warning()`: it returns `null` when there is nothing to report. The text `near_limit at input N` means that the result is valid, but the input is near a limit of the function. The text `unavailable at input N` means that the value and the standard deviation are not numbers: test `isAvailable()` first. The input number counts the arguments of the C function (a plate is one argument). The functions whose names end in `Propagate` take the list of all number inputs, the list of standard deviations and an optional correlation matrix. They return the values, the standard deviations, the notes and the gradient.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\PlatesShells\Edge;
use RiceMath\PlatesShells\Measured;
use RiceMath\PlatesShells\MeasuredPlate;
use RiceMath\PlatesShells\PlatesShells;

// Each number has a value and a standard deviation.
$plate = new MeasuredPlate(new Measured(12.0, 0.0012), new Measured(1.0, 0.0001), new Measured(0.3, 0.00003));
$result = PlatesShells::circularUniformMeasured(
    $plate,
    Edge::Clamped,
    new Measured(2.0, 0.0002),
    new Measured(3.0, 0.0003),
    new Measured(0.7, 0.00007),
);
printf("deflection %.6f, standard deviation %.6f\n", $result->w->value, $result->w->stdDev);
// The note is null when there is nothing to report.
echo $result->w->warning() ?? 'no warning', "\n";
// A value near a limit gives a result and a warning.
$near = PlatesShells::circularUniformMeasured(
    new MeasuredPlate(Measured::exact(12.0), Measured::exact(1.0), Measured::exact(0.3)),
    Edge::Clamped,
    Measured::exact(2.0),
    Measured::exact(3.0),
    new Measured(1.99, 0.01),
);
echo $near->w->warning(), "\n";
```

Output:

```text
```

## The `float` forms

Each function that works on a plate or a shell has a form with `F32` in its name. It calls the C function for the 32 bit number type. The values that you give and the values that you get are PHP numbers, but the library calculates with the 32 bit type, so the result has less digits.

## Function table

One line for each function. The `F32`, `Measured` and `Propagate` forms share the line of the function.

<!-- php-functions:begin -->
| PHP calls | Inputs (with units) | Result (with unit) |
| --- | --- | --- |
| `circularUniform`, `circularUniformF32`, `circularUniformMeasured`, `circularUniformF32Measured`, `circularUniformPropagate` | `plate`: the plate from `Plate::new`. `edge`: how the rim is held: simply supported or clamped. `a`: the radius of the plate, in a length unit. `q`: the pressure, in force on each area. `r`: the distance from the centre where you want the result, in the same length unit. | five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `annularUniform`, `annularUniformF32`, `annularUniformMeasured`, `annularUniformF32Measured`, `annularUniformPropagate` | `plate`: the plate from `Plate::new`. `edge`: how the outer rim is held: simply supported or clamped. `a`: the outer radius, in a length unit. `b`: the inner radius, in the same length unit. `q`: the pressure, in force on each area. `r`: the distance from the centre where you want the result. | five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `annularInnerLoad`, `annularInnerLoadF32`, `annularInnerLoadMeasured`, `annularInnerLoadF32Measured`, `annularInnerLoadPropagate` | `plate`: the plate from `Plate::new`. `edge`: how the outer rim is held: simply supported or clamped. `a`: the outer radius, in a length unit. `b`: the inner radius, in the same length unit. `p`: the total force on the whole inner edge, in a force unit. `r`: the distance from the centre where you want the result. | five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `circularPoint`, `circularPointF32`, `circularPointMeasured`, `circularPointF32Measured`, `circularPointPropagate` | `plate`: the plate from `Plate::new`. `edge`: how the rim is held: simply supported or clamped. `a`: the radius of the plate, in a length unit. `p`: the total force at the centre, in a force unit. `r`: the distance from the centre where you want the result, in the same length unit. | five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `circularPatch`, `circularPatchF32`, `circularPatchMeasured`, `circularPatchF32Measured`, `circularPatchPropagate` | `plate`: the plate from `Plate::new`. `edge`: how the rim is held: simply supported or clamped. `a`: the radius of the plate, in a length unit. `q`: the pressure on the disk, in force on each area. `c`: the radius of the loaded disk, in the same length unit. `r`: the distance from the centre where you want the result, in the same length unit. | five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `cylinderEdge`, `cylinderEdgeF32` | `plate`: the wall material and thickness, from `Plate::new`. `radius`: the radius of the pipe, in a length unit. `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. `x`: the distance from the loaded end along the pipe, in the same length unit. | four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. |
| `sphericalDomeWeight`, `sphericalDomeWeightF32`, `sphericalDomeWeightMeasured`, `sphericalDomeWeightF32Measured`, `sphericalDomeWeightPropagate` | `g`: the weight of the dome skin on each area, in a force unit on each area. `radius`: the radius of the sphere, in a length unit. `phi`: the angle from the top of the dome, in radians. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `sphericalDomeSnow`, `sphericalDomeSnowF32`, `sphericalDomeSnowMeasured`, `sphericalDomeSnowF32Measured`, `sphericalDomeSnowPropagate` | `s`: the load on each area of the ground, in a force unit on each area. `radius`: the radius of the sphere, in a length unit. `phi`: the angle from the top of the dome, in radians. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `conicalRoofWeight`, `conicalRoofWeightF32`, `conicalRoofWeightMeasured`, `conicalRoofWeightF32Measured`, `conicalRoofWeightPropagate` | `g`: the weight of the roof skin on each area, in a force unit on each area. `alpha`: the half angle at the tip of the cone, in radians. `s`: the distance from the tip along the roof surface, in a length unit. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `levySimplySupported`, `levySimplySupportedF32` | `plate`: the plate from `Plate::new`. `size`: the two side lengths `[a, b]`, in a length unit. `q`: the pressure, in force on each area. `at`: the point `[x, y]` where you want the result. `terms`: how many terms of the series to add. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `levyClamped`, `levyClampedF32` | `plate`: the plate from `Plate::new`. `size`: the two side lengths `[a, b]`, in a length unit. `q`: the pressure, in force on each area. `at`: the point `[x, y]` where you want the result. `terms`: how many terms of the series to add. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `spherePressure`, `spherePressureF32`, `spherePressureMeasured`, `spherePressureF32Measured`, `spherePressurePropagate` | `p`: the inner pressure, in force on each area. `radius`: the radius of the ball, in a length unit. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `cylinderPressure`, `cylinderPressureF32`, `cylinderPressureMeasured`, `cylinderPressureF32Measured`, `cylinderPressurePropagate` | `p`: the inner pressure, in force on each area. `radius`: the radius of the cylinder, in a length unit. | two numbers: `[axial force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `conePressure`, `conePressureF32`, `conePressureMeasured`, `conePressureF32Measured`, `conePressurePropagate` | `p`: the inner pressure, in force on each area. `alpha`: the half angle at the tip of the cone, in radians. `r0`: the radius of the ring where you want the result, in a length unit. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `ellipsoidPressure`, `ellipsoidPressureF32`, `ellipsoidPressureMeasured`, `ellipsoidPressureF32Measured`, `ellipsoidPressurePropagate` | `p`: the inner pressure, in force on each area. `a`: the radius at the equator, in a length unit. `b`: the half height from the equator to a pole, in the same length unit. `phi`: the angle between the wall normal and the axis, in radians. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `torusPressure`, `torusPressureF32`, `torusPressureMeasured`, `torusPressureF32Measured`, `torusPressurePropagate` | `p`: the inner pressure, in force on each area. `a`: the radius of the tube, in a length unit. `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. `phi`: the angle round the tube, in radians. | two numbers: `[meridian force, hoop force]`, in force on each length. The measured forms give each number as an `Output`: value, standard deviation and note. |
| `navierUniform`, `navierUniformF32` | `plate`: the plate from `Plate::new`. `size`: the two side lengths `[a, b]`, in a length unit. `q`: the pressure, in force on each area. `at`: the point `[x, y]` where you want the result. `terms`: how many terms of the series to add. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `navierPatch`, `navierPatchF32` | `plate`: the plate from `Plate::new`. `size`: the two side lengths `[a, b]`, in a length unit. `q`: the pressure on the patch, in force on each area. `patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. `at`: the point `[x, y]` where you want the result. `terms`: how many terms of the series to add. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `navierPoint`, `navierPointF32` | `plate`: the plate from `Plate::new`. `size`: the two side lengths `[a, b]`, in a length unit. `p`: the force, in a force unit. `load`: the point `[x, y]` where the force acts. `at`: the point `[x, y]` where you want the result. `terms`: how many terms of the series to add. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `annularUniformEdges`, `annularUniformEdgesF32` | A plate; `[inner, outer]` edges; outer radius `a` and inner radius `b` (length), pressure `q` (force/area), and radius `r` (length). Choose simply supported, clamped, guided or free edges. Guided edges keep zero slope and carry no transverse force. | `[w, slope, mr, mt, qr]`: deflection (length), slope (radians), radial and hoop moments per length, and radial shear force per length. |
| `annularRing`, `annularRingF32` | A plate; `[inner, outer]` edges; outer radius `a`, inner radius `b`, total ring force `p`, ring radius `c`, and evaluation radius `r`. Radii are lengths, `p` is force. The ring may lie on either edge. Support options are the same as above. | `[w, slope, mr, mt, qr]` in length, radians, moment/length, moment/length, force/length. |
| `levyEdgesUniform`, `levyEdgesUniformF32` | `plate`: the plate from `Plate::new`. `edges`: the types of the two edges `[at y = -b/2, at y = b/2]`: `LevyEdge::SimplySupported`, `LevyEdge::Clamped` or `LevyEdge::Free`. `size`: the two side lengths `[a, b]`, in a length unit. `q`: the pressure, in force on each area. `at`: the point `[x, y]` where you want the result. `terms`: how many terms of the series to add. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `levyEdgesHydrostatic`, `levyEdgesHydrostaticF32` | as `levy_edges_uniform`, with `q` as two numbers `[pressure at y = -b/2, pressure at y = b/2]`. Both must be finite. `[q, q]` is the even pressure. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `levyEdgesPoint`, `levyEdgesPointF32` | as `levy_edges_uniform`, with `p` (the force, finite) in place of `q`, and `load_at = [xi, eta]` after it: `xi` runs from 0 to `a`, `eta` is inside `(-b/2, b/2)`, measured from the middle. | four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. |
| `circularOffcentre`, `circularOffcentreF32` | A plate; the edge (simply supported or clamped); radius `a` (length); force `p`; load radius `c` from `0` up to but not including `a` (length); the point `[r, theta]` with `r` in `(0, a]` (length) and `theta` in radians from the load line; `terms`, the last harmonic of the sum (at least 1; use more when `r` is close to `c`). | `[w, mr, mt, mrt]`: deflection (length), radial and tangential bending moments and twisting moment (force times length per length). |
| `errorKind` | `code`: an error code of the library, as a whole number. | the kind number. |
| `errorKindName` | `code`: an error code of the library, as a whole number. | the name of the kind, as text. |
| `version` | none. | the version of the C library, as text. |
| `seriesSumSt` | `term(k)` gives a real finite dimensionless term, counted from zero. `max_terms` is an integer up to 2^32-1, at least 1. `rel_tol` is a finite positive dimensionless relative tolerance. In Perl, call `series_sum_st(max_terms, rel_tol, term)` with a code reference. It returns a hash reference with `sum` and `terms`. It uses double because the C library has only double callbacks and no `_f32` exports for these helpers. In MATLAB and Octave, call `series_sum_st(max_terms, rel_tol, term)` with a function handle. In R, call `series_sum_st(max_terms, rel_tol, term)` with an R function. It returns a named vector `c(sum, terms)`. Example: `series_sum_st(100, 1e-6, function(k) 0.5^k)` gives `sum` 1.999998 and `terms` 20. In Ada, instantiate `Ricemath_Plates_Shells.Convergence` with `Float` or `Long_Float` and the generic formal function `Term`, then call `Series_Sum_St(Max_Terms, Rel_Tol)`. | the dimensionless sum and number of terms used. |
| `seriesSumAitken` | `term(k)` gives a real finite dimensionless term, counted from zero. `max_terms` is an integer up to 2^32-1, at least 3. `rel_tol` is a finite positive dimensionless relative tolerance. In Perl, call `series_sum_aitken(max_terms, rel_tol, term)` with a code reference. It returns a hash reference with `sum` and `terms`, in double precision only. In MATLAB and Octave, call `series_sum_aitken(max_terms, rel_tol, term)` with a function handle. In R, call `series_sum_aitken(max_terms, rel_tol, term)` with an R function. It returns a named vector `c(sum, terms)`. Example: `series_sum_aitken(50, 1e-12, function(k) 0.5^k)` gives `sum` 2 and `terms` 4. In Ada, use the same generic instance and call `Series_Sum_Aitken(Max_Terms, Rel_Tol)`. | the dimensionless sum and number of terms used. |
| `noteText` | `note`: the note of an output, as a whole number. | a short text for the note, as text. |
<!-- php-functions:end -->

## Functions

<!-- php-sections:begin -->
### `circularUniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**PHP:** `PlatesShells::circularUniform(Plate $plate, Edge $edge, float $a, float $q, float $r): Result5`

**Other forms:** `circularUniformF32`, `circularUniformMeasured`, `circularUniformF32Measured`, `circularUniformPropagate`.

### `annularUniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**PHP:** `PlatesShells::annularUniform(Plate $plate, Edge $edge, float $a, float $b, float $q, float $r): Result5`

**Other forms:** `annularUniformF32`, `annularUniformMeasured`, `annularUniformF32Measured`, `annularUniformPropagate`.

### `annularInnerLoad`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**PHP:** `PlatesShells::annularInnerLoad(Plate $plate, Edge $edge, float $a, float $b, float $p, float $r): Result5`

**Other forms:** `annularInnerLoadF32`, `annularInnerLoadMeasured`, `annularInnerLoadF32Measured`, `annularInnerLoadPropagate`.

### `circularPoint`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**PHP:** `PlatesShells::circularPoint(Plate $plate, Edge $edge, float $a, float $p, float $r): Result5`

**Other forms:** `circularPointF32`, `circularPointMeasured`, `circularPointF32Measured`, `circularPointPropagate`.

### `circularPatch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**PHP:** `PlatesShells::circularPatch(Plate $plate, Edge $edge, float $a, float $q, float $c, float $r): Result5`

**Other forms:** `circularPatchF32`, `circularPatchMeasured`, `circularPatchF32Measured`, `circularPatchPropagate`.

### `cylinderEdge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**PHP:** `PlatesShells::cylinderEdge(Plate $plate, float $radius, array $loads, float $x): Result4`

**Other forms:** `cylinderEdgeF32`.

### `sphericalDomeWeight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**PHP:** `PlatesShells::sphericalDomeWeight(float $g, float $radius, float $phi): Result2`

**Other forms:** `sphericalDomeWeightF32`, `sphericalDomeWeightMeasured`, `sphericalDomeWeightF32Measured`, `sphericalDomeWeightPropagate`.

### `sphericalDomeSnow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**PHP:** `PlatesShells::sphericalDomeSnow(float $s, float $radius, float $phi): Result2`

**Other forms:** `sphericalDomeSnowF32`, `sphericalDomeSnowMeasured`, `sphericalDomeSnowF32Measured`, `sphericalDomeSnowPropagate`.

### `conicalRoofWeight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**PHP:** `PlatesShells::conicalRoofWeight(float $g, float $alpha, float $s): Result2`

**Other forms:** `conicalRoofWeightF32`, `conicalRoofWeightMeasured`, `conicalRoofWeightF32Measured`, `conicalRoofWeightPropagate`.

### `levySimplySupported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**PHP:** `PlatesShells::levySimplySupported(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments`

**Other forms:** `levySimplySupportedF32`.

### `levyClamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**PHP:** `PlatesShells::levyClamped(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments`

**Other forms:** `levyClampedF32`.

### `spherePressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**PHP:** `PlatesShells::spherePressure(float $p, float $radius): Result2`

**Other forms:** `spherePressureF32`, `spherePressureMeasured`, `spherePressureF32Measured`, `spherePressurePropagate`.

### `cylinderPressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**PHP:** `PlatesShells::cylinderPressure(float $p, float $radius): Result2`

**Other forms:** `cylinderPressureF32`, `cylinderPressureMeasured`, `cylinderPressureF32Measured`, `cylinderPressurePropagate`.

### `conePressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**PHP:** `PlatesShells::conePressure(float $p, float $alpha, float $r0): Result2`

**Other forms:** `conePressureF32`, `conePressureMeasured`, `conePressureF32Measured`, `conePressurePropagate`.

### `ellipsoidPressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**PHP:** `PlatesShells::ellipsoidPressure(float $p, float $a, float $b, float $phi): Result2`

**Other forms:** `ellipsoidPressureF32`, `ellipsoidPressureMeasured`, `ellipsoidPressureF32Measured`, `ellipsoidPressurePropagate`.

### `torusPressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**PHP:** `PlatesShells::torusPressure(float $p, float $a, float $r0, float $phi): Result2`

**Other forms:** `torusPressureF32`, `torusPressureMeasured`, `torusPressureF32Measured`, `torusPressurePropagate`.

### `navierUniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**PHP:** `PlatesShells::navierUniform(Plate $plate, array $size, float $q, array $at, int $terms): ResultMoments`

**Other forms:** `navierUniformF32`.

### `navierPatch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**PHP:** `PlatesShells::navierPatch(Plate $plate, array $size, float $q, array $patch, array $at, int $terms): ResultMoments`

**Other forms:** `navierPatchF32`.

### `navierPoint`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**PHP:** `PlatesShells::navierPoint(Plate $plate, array $size, float $p, array $load, array $at, int $terms): ResultMoments`

**Other forms:** `navierPointF32`.

### `annularUniformEdges`

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**PHP:** `PlatesShells::annularUniformEdges(Plate $plate, array $edges, float $a, float $b, float $q, float $r): Result5`

**Other forms:** `annularUniformEdgesF32`.

### `annularRing`

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**PHP:** `PlatesShells::annularRing(Plate $plate, array $edges, float $a, float $b, float $p, float $c, float $r): Result5`

**Other forms:** `annularRingF32`.

### `levyEdgesUniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**PHP:** `PlatesShells::levyEdgesUniform(Plate $plate, array $edges, array $size, float $q, array $at, int $terms): ResultMoments`

**Other forms:** `levyEdgesUniformF32`.

### `levyEdgesHydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**PHP:** `PlatesShells::levyEdgesHydrostatic(Plate $plate, array $edges, array $size, array $q, array $at, int $terms): ResultMoments`

**Other forms:** `levyEdgesHydrostaticF32`.

### `levyEdgesPoint`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**PHP:** `PlatesShells::levyEdgesPoint(Plate $plate, array $edges, array $size, float $p, array $loadAt, array $at, int $terms): ResultMoments`

**Other forms:** `levyEdgesPointF32`.

### `circularOffcentre`

**In plain words:** Finds how a round plate bends under one force that is not at its centre.

**PHP:** `PlatesShells::circularOffcentre(Plate $plate, Edge $edge, float $a, float $p, float $c, array $at, int $terms): ResultOffcentre`

**Other forms:** `circularOffcentreF32`.

### `errorKind`

**In plain words:** The kind number.

**PHP:** `PlatesShells::errorKind(int $code): int`

### `errorKindName`

**In plain words:** The name of the kind, as text.

**PHP:** `PlatesShells::errorKindName(int $code): string`

### `version`

**In plain words:** The version of the c library, as text.

**PHP:** `PlatesShells::version(): string`

### `seriesSumSt`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**PHP:** `PlatesShells::seriesSumSt(callable $term, int $maxTerms, float $relTol): SeriesResult`

### `seriesSumAitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**PHP:** `PlatesShells::seriesSumAitken(callable $term, int $maxTerms, float $relTol): SeriesResult`

### `noteText`

**In plain words:** A short text for the note, as text.

**PHP:** `PlatesShells::noteText(int $note): string`

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`
<!-- php-sections:end -->

## Release notes

Release 0.1.2: the first PHP package. It has one call for each function of the C library, the exception `PlatesException`, the loader and the tests of the package. It is not on Packagist. Install it from the repository (see Install).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
