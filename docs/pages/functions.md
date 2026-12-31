# ricemath-plates-shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin](https://github.com/ricemath/ricemath-plates-shells/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-plates-shells/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-plates-shells/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-plates-shells/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

## In plain words

In Rust, the `Measured` type of the uncertain functions (`*_u`) is the shared type of `ricemath-core` (`ricemath_core::measured`), the same for all ricemath libraries.

This library tells you how a flat plate or a thin curved shell bends under a load. It also gives the forces inside the part.

**What you can do with it:**
- Find how far a round lid bends under water pressure: [circular_uniform](#circular_uniform).
- Find the bending of a floor panel or a window pane: [navier_uniform](#navier_uniform) and [levy_clamped](#levy_clamped).
- Find the pull in the wall of a boiler, a gas bottle or a balloon: [cylinder_pressure](#cylinder_pressure) and [sphere_pressure](#sphere_pressure).
- Find the forces in a dome roof under its own weight or under snow: [spherical_dome_weight](#spherical_dome_weight) and [spherical_dome_snow](#spherical_dome_snow).
- See how far the bending of a pipe end reaches into the pipe: [cylinder_edge](#cylinder_edge).
- Run many pressure checks in one call: [sphere_pressure_batch](#sphere_pressure_batch).

**Who uses it:**
- Structural engineers check a floor slab or a roof dome before they build it.
- Mechanical engineers check the wall of a pressure vessel or a flange.
- Students compare a hand calculation with a trusted result.
- Makers check a 3D-printed lid or a tank before a test.

**Main topics:**
- [Plate theory](https://en.wikipedia.org/wiki/Bending_of_plates): how a thin flat slab bends under a load.
- [Thin shells](https://en.wikipedia.org/wiki/Thin-shell_structure): curved skins that carry a load along the skin.
- [Membrane stress](https://en.wikipedia.org/wiki/Membrane_stress): the pull and push inside a skin that does not bend.
- [Pressure vessels](https://en.wikipedia.org/wiki/Pressure_vessel): closed tanks and pipes that hold a gas or a liquid under pressure.
- [Fourier series](https://en.wikipedia.org/wiki/Fourier_series): a sum of sine waves that gives the bending of a rectangular plate.
- [Boundary value problems](https://en.wikipedia.org/wiki/Boundary_value_problem): the equations of a ring plate, solved with conditions at its two rims.

**Example:** A round steel lid has `a` = 0.5 m, `e` = 200e9 Pa, `h` = 0.02 m and `nu` = 0.3. Water pressure `q` = 10000 Pa pushes on it, and the rim is simply supported. Call `circular_uniform` with `r` = 0, and the first number of the result is the <abbr title="how far the plate moves out of its flat plane">deflection</abbr> at the centre.

## Words to know

- **[Plate](https://en.wikipedia.org/wiki/Bending_of_plates):** a thin flat slab. Its thickness is small when you compare it with its width.
- **[Shell](https://en.wikipedia.org/wiki/Shell_(structure)):** a thin curved skin, such as a dome, a cone, a pipe or a tank.
- **[Load](https://en.wikipedia.org/wiki/Structural_load):** a force that pushes on the part. A pressure is a load that spreads over an area. A point force pushes on one spot.
- **[Pressure](https://en.wikipedia.org/wiki/Pressure):** force on each unit of area, for example newtons on each square metre.
- **[Deflection](https://en.wikipedia.org/wiki/Deflection_(engineering)):** how far a point of the plate moves out of its flat plane.
- **[Slope](https://en.wikipedia.org/wiki/Slope):** how steeply the plate surface tilts at a point.
- **[Bending moment](https://en.wikipedia.org/wiki/Bending_moment):** the turning effort inside a plate, for each unit of length. It makes the plate curve.
- **[Shear force](https://en.wikipedia.org/wiki/Shear_force):** the effort inside a plate that tries to cut it across, for each unit of length.
- **[Membrane force](https://en.wikipedia.org/wiki/Membrane_stress):** a pull or push that acts along the skin of a thin shell. In this theory the shell does not bend.
- **<abbr title="the membrane force along a line from top to base">Meridian force</abbr>:** the membrane force along a line from the top of a shell to its base.
- **[Hoop force](https://en.wikipedia.org/wiki/Hoop_stress):** the membrane force around the shell, like the pull in a barrel hoop.
- **[Young's modulus](https://en.wikipedia.org/wiki/Young%27s_modulus):** a number for the stiffness of a material. A high number means a stiff material.
- **[Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio):** a number for how much a material gets thinner when you stretch it.
- **[Flexural rigidity](https://en.wikipedia.org/wiki/Flexural_rigidity):** a number for how much a plate resists bending. Thicker and stiffer plates have a higher number.
- **<abbr title="an edge that rests on a support">Simply supported edge</abbr>:** an edge that rests on a support. It cannot move down, but it can turn.
- **<abbr title="an edge that is held fixed">Clamped edge</abbr>:** an edge that is held fixed. It can neither move nor turn.
- **[Series](https://en.wikipedia.org/wiki/Series_(mathematics)):** a long sum of simple terms. More terms give a more exact answer. The library lets you choose how many terms.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** a unit for angles. A half turn is about 3.14159 radians. To change degrees to radians, multiply by 3.14159 and divide by 180.
- **[Fourier series](https://en.wikipedia.org/wiki/Fourier_series):** a sum of sine waves that adds up to a given shape. The rectangular plate functions use it.
- **[Thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure):** a curved skin whose thickness is small next to its other sizes.
- **<abbr title="the angle measured down from the top of a dome or an ellipsoid">Angle phi</abbr>:** the angle from the top of a shell to the ring where you want the result.

All functions work with `f32` and `f64` numbers. Use `f64` when you can. Use one system of units for all inputs, for example newtons and metres. The results are then in the same system.

Plain functions take `f64`; functions marked `native` also take `f32` directly. A generated `name_f32` takes `f32` and rounds once; `name_u` takes measured numbers; `name_ratio` takes integers and exact ratios. For example, `sphere_pressure(4.0_f64, 2.0)` and `sphere_pressure(4.0_f32, 2.0)` each give `[4.0, 4.0]`; `membrane::sphere_pressure_u(Measured::exact(4.0), Measured::exact(2.0))` gives two exact measured results; and `sphere_pressure_ratio(4_i32, 2_i32)` gives `[4.0, 4.0]`. A ratio result is exact when the listed formula uses only integer arithmetic and fits; otherwise inputs round once to `f64`. An integer that `f64` cannot hold is an error. See `docs/number-forms.tsv` for the list of forms.

## How the parts fit together

![Map of the function groups: Plate::new feeds the plate functions; the shell functions need no plate; the batch and series helpers sit beside them. Illustration, not to scale.](../images/function-map.svg)

- Plate functions: call [`Plate::new`](#platenew) first, then one of the groups below.
  - Round plates: [`circular_uniform`](#circular_uniform), [`circular_patch`](#circular_patch) and [`circular_point`](#circular_point). For a force off the centre, use [`circular_offcentre`](#circular_offcentre).
  - Ring plates: [`annular_uniform`](#annular_uniform) and [`annular_inner_load`](#annular_inner_load). For a choice of edges or a load on a circle, use [`annular_uniform_edges`](#annular_uniform_edges) and [`annular_ring`](#annular_ring).
  - Rectangular plates: the `navier_` functions are for four supported edges. The `levy_` functions are for two supported edges and a free choice for the other two. [`levy_simply_supported`](#levy_simply_supported) replaces [`navier_uniform`](#navier_uniform) with a shorter series.
- Shell functions need no plate. Use [`sphere_pressure`](#sphere_pressure), [`cylinder_pressure`](#cylinder_pressure), [`cone_pressure`](#cone_pressure), [`ellipsoid_pressure`](#ellipsoid_pressure) or [`torus_pressure`](#torus_pressure) for inner pressure. Use the dome and roof functions for weight and snow. Use [`cylinder_edge`](#cylinder_edge) for the bending near a pipe end.
- Helpers: the batch functions run [`sphere_pressure`](#sphere_pressure) or [`cylinder_pressure`](#cylinder_pressure) for many inputs. The series functions [`series_sum_st`](#series_sum_st) and [`series_sum_aitken`](#series_sum_aitken) add terms of your own series.
- Usual order: build the plate, pick the group that matches the shape and the load, call the function at each point you need, and check the result against your limits.

## Numbers with an uncertainty

The plain calls below do not change. Each function section ends with a line **With uncertainty** for a reader who knows the standard deviation of an input. The [guide](../guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

## Plate set-up

### `Plate::new`

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**More detail:** The plate keeps the flexural rigidity `d = e * h^3 / (12 * (1 - nu^2))`. This number tells how much the plate resists [bending](https://en.wikipedia.org/wiki/Bending). The rigidity grows with the cube of the thickness, so a plate twice as thick is eight times as stiff. The inputs are [Young's modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) and [Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio).

**How it fits:** Call it first. Pass the result to [`circular_uniform`](#circular_uniform), [`navier_uniform`](#navier_uniform), [`levy_clamped`](#levy_clamped), [`annular_uniform`](#annular_uniform), [`circular_offcentre`](#circular_offcentre) and the other plate functions.

**Inputs:**
- `e`: Young's modulus of the material, in a pressure unit such as pascals. It must be finite and more than 0.
- `h`: the thickness of the plate, in a length unit such as metres. It must be finite and more than 0.
- `nu`: Poisson's ratio, with no unit. It must be more than -1 and not more than 0.5.

**Result:** a `Plate` that holds `e`, `h`, `nu` and the flexural rigidity `d`.

**It fails when:** `e` or `h` is not finite or is not more than 0. It also fails when `nu` is not finite or is outside the range. It fails when the rigidity is too large or too small for the number type.

**Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.

**Sources:** complete; see docs/methods/plate.md#plate-new and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `Plate::new_u` in Rust. Python, R, Java, JavaScript and Fortran use the same name; Ada has no separate call for it and takes a `Measured_Plate` in each plate function; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `e` > 0, `h` > 0 or -1 < `nu` <= 0.5. The result is the rigidity with its `std_dev`. This function has no seam, so no output is unavailable.

## Round plates

### `circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**More detail:** The result has five numbers at the distance `r` from the centre. Deflection is the sideways movement. Slope is the tilt. The two moments are the bending effort along the radius and around the centre, and the shear force is the cutting effort. The method is the classical [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory) for a thin round plate. Use `r = 0` for the centre and `r = a` for the rim.

**How it fits:** For a load on the centre only, use [`circular_point`](#circular_point) or [`circular_patch`](#circular_patch). For a ring-shaped plate, use [`annular_uniform`](#annular_uniform). Build the plate with [`Plate::new`](#platenew) first.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

**Sources:** complete; see docs/methods/circular.md#circular_uniform and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `circular_uniform_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, the plate inputs, or `r` from 0 to `a`. The edge choice is not a number and has no `std_dev`. This function has no seam, so no output is unavailable.

### `circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**More detail:** The result has five numbers at the distance `r` from the centre. Deflection is the sideways movement. Slope is the tilt. The two moments are the bending effort along the radius and around the centre, and the shear force is the cutting effort. The method is the classical [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory) for a thin round plate. The load is one force at the centre.

**How it fits:** For an even pressure, use [`circular_uniform`](#circular_uniform). For a force away from the centre, use [`circular_offcentre`](#circular_offcentre).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `p`: the total force at the centre, in a force unit. It must be finite.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.

**Sources:** complete; see docs/methods/circular_load.md#circular_point and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `circular_point_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, `r` from 0 (not included) to `a`, or the point `r` = `a` / 2. The edge choice is not a number and has no `std_dev`. The seam at `r` = `a` / 2 is where the form of the logarithm changes. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

### `circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**More detail:** The result has five numbers at the distance `r` from the centre. Deflection is the sideways movement. Slope is the tilt. The two moments are the bending effort along the radius and around the centre, and the shear force is the cutting effort. The method is the classical [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory) for a thin round plate. The load is a pressure on a disk at the centre. If the disk grows to the full plate, the answer matches the even pressure case.

**How it fits:** Use [`circular_uniform`](#circular_uniform) when the load covers the whole plate, and [`circular_point`](#circular_point) when the load is one force.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure on the disk, in force on each area. It must be finite.
- `c`: the radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

**Sources:** complete; see docs/methods/circular_load.md#circular_patch and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `circular_patch_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, 0 < `c` <= `a`, `r` from 0 to `a`, or the seams `r` = `c`, `c` = `a` / 2, `r` = `a` / 2 and `r` = 2 `c`. The edge choice is not a number and has no `std_dev`. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

### `annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**More detail:** The result has five numbers at the distance `r`, as for a solid round plate. The plate is a ring, so `r` lies between the inner and the outer radius. The inner edge is free. The method is the classical closed solution of the [bending of plates](https://en.wikipedia.org/wiki/Bending_of_plates) for an annulus.

**How it fits:** For other edge supports, use [`annular_uniform_edges`](#annular_uniform_edges). For a line load on the inner edge, use [`annular_inner_load`](#annular_inner_load).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `q`: the pressure, in force on each area. It must be finite.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

**Sources:** complete; see docs/methods/annular.md#annular_uniform and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `annular_uniform_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves 0 < `b` < `a`, `r` from `b` to `a`, or the seams `b` = `a` / 2 and `r` = `a` / 2. The edge choice is not a number and has no `std_dev`. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

### `annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**More detail:** The result has five numbers at the distance `r`. The load is a force for each unit of length along the inner edge of the ring. The method is the classical closed solution of the [bending of plates](https://en.wikipedia.org/wiki/Bending_of_plates) for an annulus.

**How it fits:** For an even pressure on the same ring, use [`annular_uniform`](#annular_uniform). For a load along a circle inside the ring, use [`annular_ring`](#annular_ring).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `p`: the total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

**Sources:** complete; see docs/methods/annular.md#annular_inner_load and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `annular_inner_load_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves 0 < `b` < `a`, `r` from `b` to `a`, or the seams `b` = `a` / 2 and `r` = `a` / 2. The edge choice is not a number and has no `std_dev`. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

## Rectangular plates

### `navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). Many terms give a more exact answer. This is the [Navier solution](https://en.wikipedia.org/wiki/Bending_of_plates) for a plate with four simply supported edges.

**How it fits:** For the same case with a shorter series, use [`levy_simply_supported`](#levy_simply_supported). For a load on a part of the plate, use [`navier_patch`](#navier_patch).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

**Sources:** complete; see docs/methods/navier.md#navier_uniform and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). The load is a pressure on a smaller rectangle. This is the [Navier solution](https://en.wikipedia.org/wiki/Bending_of_plates) with the load of the patch.

**How it fits:** For a load on the whole plate, use [`navier_uniform`](#navier_uniform). For one force, use [`navier_point`](#navier_point).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure on the patch, in force on each area. It must be finite.
- `patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of the patch.

**Sources:** open gap; see docs/methods/navier.md#navier_patch and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). The load is one force on a single spot. The moments near the load point converge slowly, so use more terms there.

**How it fits:** For a pressure, use [`navier_uniform`](#navier_uniform) or [`navier_patch`](#navier_patch). For other edges, use [`levy_edges_point`](#levy_edges_point).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `p`: the force, in a force unit. It must be finite. It is a force and not a pressure.
- `load`: the point `[x, y]` where the force acts. It must be inside the plate.
- `at`: the point `[x, y]` where you want the result. It must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of one force.

**Sources:** complete; see docs/methods/navier.md#navier_point and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). It gives the same answer as [`navier_uniform`](#navier_uniform) with fewer terms, because it solves the shape across the plate exactly. This is the [Lévy solution](https://en.wikipedia.org/wiki/Bending_of_plates).

**How it fits:** Use it in place of [`navier_uniform`](#navier_uniform) when you want speed. For other edges, use [`levy_clamped`](#levy_clamped) or [`levy_edges_uniform`](#levy_edges_uniform).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

**Sources:** complete; see docs/methods/levy.md#levy_simply_supported and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). Two opposite edges rest on supports. The other two are clamped. This is the [Lévy solution](https://en.wikipedia.org/wiki/Bending_of_plates) with a fit of the clamped edges for each term.

**How it fits:** For simply supported edges only, use [`levy_simply_supported`](#levy_simply_supported). For a free edge, use [`levy_edges_uniform`](#levy_edges_uniform).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

**Sources:** complete; see docs/methods/levy.md#levy_clamped and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_edges_uniform`

Import these three functions and `LevyEdge` from `ricemath_plates_shells::levy_edges`.
For the centre, pass `at = [a/2, 0.0]`.

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). Each of the two other edges can be supported, fixed or free. The shape across the plate comes from the plate equation and the two edge conditions. The derivation is in the module doc.

**How it fits:** It is the general form of [`levy_simply_supported`](#levy_simply_supported) and [`levy_clamped`](#levy_clamped). For a load that changes in a straight line, use [`levy_edges_hydrostatic`](#levy_edges_hydrostatic).

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edges`: the types of the two edges `[at y = -b/2, at y = b/2]`: `LevyEdge::SimplySupported`, `LevyEdge::Clamped` or `LevyEdge::Free`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**Example:** `levy_edges_uniform(&plate, [LevyEdge::SimplySupported, LevyEdge::Free], [2.0, 3.0], 1.0, [1.0, 0.0], 41)`.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order. Digits are lost when `b / a` is below about 0.1.

**Method:** It adds the terms of a single sine series. For each term it solves the shape across the plate from the plate equation and the two edge conditions. The derivation is in the module doc.

**Sources:** complete; see docs/methods/levy_edges.md#levy_edges_uniform and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_edges_hydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). The load grows in a straight line across the plate, as the push of a liquid does. The method is as in [`levy_edges_uniform`](#levy_edges_uniform).

**How it fits:** Use [`levy_edges_uniform`](#levy_edges_uniform) for an even pressure and [`levy_edges_point`](#levy_edges_point) for one force.

**Inputs:** as `levy_edges_uniform`, with `q` as two numbers `[pressure at y = -b/2, pressure at y = b/2]`. Both must be finite. `[q, q]` is the even pressure.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**Example:** `levy_edges_hydrostatic(&plate, [LevyEdge::Clamped, LevyEdge::Free], [2.0, 3.0], [0.0, 1.0], [1.0, 0.5], 41)`.

**It fails when:** `size` is not finite and positive, a value of `q` is not finite, `x` or `y` is outside its range, or `terms` is 0, in this order.

**Method:** As `levy_edges_uniform`; the load that is linear across the plate is its own particular solution for each term.

**Sources:** complete; see docs/methods/levy_edges.md#levy_edges_hydrostatic and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_edges_point`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**More detail:** The result has four numbers at one point of the plate. They are the deflection, the bending moment in x, the bending moment in y and the twisting moment. The plate follows [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory), and the load is written as a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series). The moments are infinite at the load point, and the series converges slowly near it. The shear force jumps across the load line by the size of the load.

**How it fits:** For a pressure, use [`levy_edges_uniform`](#levy_edges_uniform). For four supported edges, [`navier_point`](#navier_point) gives the same kind of answer.

**Inputs:** as `levy_edges_uniform`, with `p` (the force, finite) in place of `q`, and `load_at = [xi, eta]` after it: `xi` runs from 0 to `a`, `eta` is inside `(-b/2, b/2)`, measured from the middle.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. The moments are infinite at the load point and converge slowly near it.

**Example:** `levy_edges_point(&plate, [LevyEdge::Free, LevyEdge::Free], [2.0, 3.0], 1.0, [1.0, 0.0], [1.0, 0.5], 41)`.

**It fails when:** `size` is not finite and positive, `p` is not finite, the load point is outside the plate or on the edges `y = +-b/2`, the result point is outside its range, or `terms` is 0, in this order.

**Method:** It adds all `terms` terms of a single sine series. Each term is solved on the two sides of the load line, with a jump of the shear force across it equal to the load.

**Sources:** complete; see docs/methods/levy_edges.md#levy_edges_point and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Shells under inner pressure

### `sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**More detail:** The result is two forces for each unit of length of the wall, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure). The meridian force acts from top to base. The hoop force acts around the shell. For a ball both forces are equal to `p * radius / 2`. The [pressure](https://en.wikipedia.org/wiki/Pressure) `p` is the load inside.

**How it fits:** For a pipe, use [`cylinder_pressure`](#cylinder_pressure). For many inputs, use [`sphere_pressure_batch`](#sphere_pressure_batch).

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

**Sources:** complete; see docs/methods/membrane.md#sphere_pressure and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `sphere_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0. This function has no seam, so no output is unavailable.

### `cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**More detail:** The result is two forces for each unit of length of the wall, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure). The meridian force acts from top to base. The hoop force acts around the shell. For a closed [cylinder](https://en.wikipedia.org/wiki/Pressure_vessel) the hoop force is twice the axial force. This is the reason a boiler splits along its length first.

**How it fits:** For a ball, use [`sphere_pressure`](#sphere_pressure). For many inputs, use [`cylinder_pressure_batch`](#cylinder_pressure_batch). To see the effect of a fixed end, use [`cylinder_edge`](#cylinder_edge).

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

**Sources:** complete; see docs/methods/membrane.md#cylinder_pressure and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `cylinder_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0. This function has no seam, so no output is unavailable.

### `cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**More detail:** The result is two forces for each unit of length of the wall, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure). The meridian force acts from top to base. The hoop force acts around the shell. The radius at the chosen ring is divided by the cosine of the half angle of the [cone](https://en.wikipedia.org/wiki/Cone).

**How it fits:** For a pipe, use [`cylinder_pressure`](#cylinder_pressure). For a cone with a load of weight, use [`conical_roof_weight`](#conical_roof_weight).

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

**Sources:** complete; see docs/methods/membrane.md#cone_pressure and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `cone_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `r0` > 0 or 0 <= `alpha` < pi/2. This function has no seam, so no output is unavailable.

### `ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**More detail:** The result is two forces for each unit of length of the wall, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure). The meridian force acts from top to base. The hoop force acts around the shell. The shell is an [ellipsoid](https://en.wikipedia.org/wiki/Ellipsoid). The two radii of curvature depend on the angle `phi`.

**How it fits:** For a ball, use [`sphere_pressure`](#sphere_pressure), which is the special case of equal axes. For a ring-shaped tube, use [`torus_pressure`](#torus_pressure).

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

**Sources:** complete; see docs/methods/membrane.md#ellipsoid_pressure and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `ellipsoid_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, `b` > 0 or 0 <= `phi` <= pi. This function has no seam, so no output is unavailable.

### `torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**More detail:** The result is two forces for each unit of length of the wall, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure). The meridian force acts from top to base. The hoop force acts around the shell. The shell is a [torus](https://en.wikipedia.org/wiki/Torus). The two radii of curvature come from the radius of the ring and the radius of the tube.

**How it fits:** For a ball, use [`sphere_pressure`](#sphere_pressure). For a straight pipe, use [`cylinder_pressure`](#cylinder_pressure).

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

**Sources:** complete; see docs/methods/membrane.md#torus_pressure and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `torus_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0 or `r0` > `a`. This function has no seam, so no output is unavailable.

## Domes and roofs

### `spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**More detail:** The result is two forces for each unit of length of the skin, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [dome](https://en.wikipedia.org/wiki/Dome). A negative number is a push. The hoop force can change from a push to a pull at some angle from the top.

**How it fits:** For a load on the plan area, such as snow, use [`spherical_dome_snow`](#spherical_dome_snow). For a cone-shaped roof, use [`conical_roof_weight`](#conical_roof_weight).

**Inputs:**
- `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

**Sources:** complete; see docs/methods/dome.md#spherical_dome_weight and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `spherical_dome_weight_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0 or 0 <= `phi` < pi. This function has no seam, so no output is unavailable.

### `spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**More detail:** The result is two forces for each unit of length of the skin, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress). The load is counted on each area of the ground below the dome. A negative number is a push.

**How it fits:** For the own weight of the dome, use [`spherical_dome_weight`](#spherical_dome_weight). The two results add, because the theory is linear.

**Inputs:**
- `s`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

**Sources:** complete; see docs/methods/dome.md#spherical_dome_snow and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `spherical_dome_snow_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0 or 0 <= `phi` <= pi/2. This function has no seam, so no output is unavailable.

### `conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**More detail:** The result is two forces for each unit of length of the skin, found with [membrane theory](https://en.wikipedia.org/wiki/Membrane_stress) of a [cone](https://en.wikipedia.org/wiki/Cone). A negative number is a push.

**How it fits:** For a dome roof, use [`spherical_dome_weight`](#spherical_dome_weight). For a cone under inner pressure, use [`cone_pressure`](#cone_pressure).

**Inputs:**
- `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.

**Sources:** complete; see docs/methods/dome.md#conical_roof_weight and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** The uncertain form is `conical_roof_weight_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `s` >= 0 or 0 <= `alpha` < pi/2. This function has no seam, so no output is unavailable.

## Cylinder edge

### `cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**More detail:** The result has four numbers at the distance `x` from the end of the pipe. They are the deflection, the slope, the bending moment and the shear force. The bending fades out as `x` grows, so only a short part of the pipe near the end bends. The theory of the [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure) gives this decay.

**How it fits:** Membrane theory fails near an end that is held. Use [`cylinder_pressure`](#cylinder_pressure) for the force far from the end and this function for the end itself.

**Inputs:**
- `plate`: the wall material and thickness, from `Plate::new`. Its thickness must be the thickness of the shell.
- `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite.
- `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

**Sources:** complete; see docs/methods/cylinder_edge.md#cylinder_edge and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Series convergence helpers

Available in Rust, Go, C, Python, R (see the R page), Fortran (`rm_platesshells_series_sum_st` and `rm_platesshells_series_sum_aitken` with a `bind(c)` term function), [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md#series-convergence-helpers), [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md), and [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md). COBOL cannot offer them: a COBOL program receives arguments by reference and cannot be a C callback that returns a `double`.

### `series_sum_st`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**More detail:** The function adds terms in order. It stops when the last term is at most `rel_tol` times the size of the sum. The rule is a simple test of the size of the terms, so it is not a proof of [convergence](https://en.wikipedia.org/wiki/Convergent_series). Use it for terms that shrink fast.

**How it fits:** For a slow or an alternating series, use [`series_sum_aitken`](#series_sum_aitken). The plate series, such as the one in [`navier_uniform`](#navier_uniform), use a fixed number of terms.

**Inputs:** `term(k)` gives a real finite dimensionless term, counted from zero.
`max_terms` is an integer up to 2^32-1, at least 1.
`rel_tol` is a finite positive dimensionless relative tolerance.
In Perl, call `series_sum_st(max_terms, rel_tol, term)` with a code reference. It returns a hash reference with `sum` and `terms`. It uses double because the C library has only double callbacks and no `_f32` exports for these helpers.
In MATLAB and Octave, call `series_sum_st(max_terms, rel_tol, term)` with a function handle.
In R, call `series_sum_st(max_terms, rel_tol, term)` with an R function. It returns a named vector `c(sum, terms)`. Example: `series_sum_st(100, 1e-6, function(k) 0.5^k)` gives `sum` 1.999998 and `terms` 20.
In Ada, instantiate `Ricemath_Plates_Shells.Convergence` with `Float` or `Long_Float`
and the generic formal function `Term`, then call `Series_Sum_St(Max_Terms, Rel_Tol)`.

**Result:** the dimensionless sum and number of terms used. MATLAB and Octave return
`sum` and `terms` in a struct, both double scalars, through the double precision C export.

**It fails when:** an input is invalid, a term or sum is not finite, or the stop rule does
not hold within `max_terms`. A callback error is raised after the native call returns.

**Method:** ST adds terms in order and stops when the last term magnitude is at most `rel_tol` times the sum magnitude.

**Sources:** complete; see docs/methods/convergence.md#series_sum_st and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `series_sum_aitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**More detail:** The function applies [Aitken's delta-squared process](https://en.wikipedia.org/wiki/Aitken%27s_delta-squared_process) to the last three partial sums. It stops when two estimates agree to `rel_tol`. This speeds up a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) whose terms change sign or shrink by a fixed ratio. A zero denominator makes it use the partial sum.

**How it fits:** For terms that shrink fast, [`series_sum_st`](#series_sum_st) is simpler.

**Inputs:** `term(k)` gives a real finite dimensionless term, counted from zero.
`max_terms` is an integer up to 2^32-1, at least 3.
`rel_tol` is a finite positive dimensionless relative tolerance.
In Perl, call `series_sum_aitken(max_terms, rel_tol, term)` with a code reference. It returns a hash reference with `sum` and `terms`, in double precision only.
In MATLAB and Octave, call `series_sum_aitken(max_terms, rel_tol, term)` with a function handle.
In R, call `series_sum_aitken(max_terms, rel_tol, term)` with an R function. It returns a named vector `c(sum, terms)`. Example: `series_sum_aitken(50, 1e-12, function(k) 0.5^k)` gives `sum` 2 and `terms` 4.
In Ada, use the same generic instance and call `Series_Sum_Aitken(Max_Terms, Rel_Tol)`.

**Result:** the dimensionless sum and number of terms used. MATLAB and Octave return
`sum` and `terms` in a struct, both double scalars, through the double precision C export.

**It fails when:** an input is invalid, a term or sum is not finite, or the stop rule does
not hold within `max_terms`. A callback error is raised after the native call returns.

**Method:** A2 uses Aitken delta-squared on the last three partial sums and stops when two successive estimates agree to `rel_tol`. A zero denominator uses the partial sum.

**Sources:** complete; see docs/methods/convergence.md#series_sum_aitken and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Many inputs in one call

These functions are in the Rust library only. The pages of the other languages do not have them.

### `sphere_pressure_batch`

**In plain words:** Runs `sphere_pressure` for many pairs of inputs in one call. Each result has the same bits as the single call.

**More detail:** Each lane holds one pair of inputs. The function works in chunks of at most 64 lanes, and each result has the same bits as the single call. An error in one lane does not stop the other lanes. This design fits [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) code.

**How it fits:** It is the batch form of [`sphere_pressure`](#sphere_pressure). Use [`batch_kernel`](#batch_kernel) to see which lane code runs.

**Inputs:**
- `p`: a slice of inner pressures. Each must be finite.
- `radius`: a slice of radii. Each must be finite and more than 0.
- `out`: a slice for the results. The three slices must have the same length.

**Result:** `out[i]` holds `[meridian force, hoop force]` or the error of the single call for lane `i`.

**It fails when:** the three slices have different lengths. Then nothing is written.

**Method:** It does the same operations as `sphere_pressure`, in chunks of at most 64 lanes.

**Sources:** complete; see same as `sphere_pressure` and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `cylinder_pressure_batch`

**In plain words:** Runs `cylinder_pressure` for many pairs of inputs in one call. Each result has the same bits as the single call.

**More detail:** Each lane holds one pair of inputs. The function works in chunks of at most 64 lanes, and each result has the same bits as the single call. An error in one lane does not stop the other lanes.

**How it fits:** It is the batch form of [`cylinder_pressure`](#cylinder_pressure). Use [`batch_kernel`](#batch_kernel) to see which lane code runs.

**Inputs:**
- `p`: a slice of inner pressures. Each must be finite.
- `radius`: a slice of radii. Each must be finite and more than 0.
- `out`: a slice for the results. The three slices must have the same length.

**Result:** `out[i]` holds `[axial force, hoop force]` or the error of the single call for lane `i`.

**It fails when:** the three slices have different lengths. Then nothing is written.

**Method:** It does the same operations as `cylinder_pressure`, in chunks of at most 64 lanes.

**Sources:** complete; see same as `cylinder_pressure` and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `batch_kernel`

**In plain words:** Tells you which lane code runs. Today it gives `"scalar"`.

**More detail:** The name tells you which code does the lane work. Today it is `"scalar"`, a plain loop. A later version may name a faster [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data) kernel. The results do not depend on the name.

**How it fits:** It reports on [`sphere_pressure_batch`](#sphere_pressure_batch) and [`cylinder_pressure_batch`](#cylinder_pressure_batch).

**Inputs:** none.

**Result:** the name of the kernel, as text.

**It fails when:** it does not fail.

**Method:** It returns a fixed name.

**Sources:** complete; see docs/methods/batch.md#batch_kernel and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Annular edge options (Rust module)

These functions are in `ricemath_plates_shells::annular_edges`. Other language bindings will
add them separately. Use `AnnularEdge` to select each edge independently.

### `annular_uniform_edges`

```rust
let values = annular_uniform_edges(&plate, [AnnularEdge::Clamped, AnnularEdge::Free],
    0.5, 0.1, 1000.0, 0.3)?;
```

**In plain words:** Finds how a ring-shaped plate bends under pressure with a choice of support at each edge.

**More detail:** The result has five numbers at the distance `r`: deflection, slope, radial moment, hoop moment and shear force. The function integrates the radial plate equation of the ring and solves four edge conditions, two on each rim. Each rim can have its own support. This is a [boundary value problem](https://en.wikipedia.org/wiki/Boundary_value_problem) with a closed solution.

**How it fits:** It extends [`annular_uniform`](#annular_uniform), which has a free inner edge. For a line load on a ring, use [`annular_ring`](#annular_ring).

**Inputs:** A plate; `[inner, outer]` edges; outer radius `a` and inner radius `b` (length),
pressure `q` (force/area), and radius `r` (length). Choose simply supported, clamped, guided
or free edges. Guided edges keep zero slope and carry no transverse force.

**Result:** `[w, slope, mr, mt, qr]`: deflection (length), slope (radians), radial and hoop
moments per length, and radial shear force per length.

**It fails when:** Values are not finite, `a > b > 0` or `b <= r <= a` fails, both edges
are guided or free, or the numerical system or result is outside the finite range.

**Method:** Integrates the radial plate equation and solves four edge conditions.

**Sources:** complete; see docs/methods/annular_edges.md#annular_uniform_edges and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `annular_ring`

```rust
let values = annular_ring(&plate, [AnnularEdge::Free, AnnularEdge::Clamped],
    0.5, 0.1, 100.0, 0.3, 0.2)?;
```

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**More detail:** The result has five numbers at the distance `r`, as in [`annular_uniform_edges`](#annular_uniform_edges). The force acts along a circle on the plate. The shear force jumps across that circle by the size of the load. The function solves the edge conditions of a [boundary value problem](https://en.wikipedia.org/wiki/Boundary_value_problem).

**How it fits:** For an even pressure, use [`annular_uniform_edges`](#annular_uniform_edges). For a force on a solid round plate, use [`circular_point`](#circular_point).

**Inputs:** A plate; `[inner, outer]` edges; outer radius `a`, inner radius `b`, total
ring force `p`, ring radius `c`, and evaluation radius `r`. Radii are lengths, `p` is force.
The ring may lie on either edge. Support options are the same as above.

**Result:** `[w, slope, mr, mt, qr]` in length, radians, moment/length, moment/length,
force/length. At `r=c` shear is the outer-side limit. At `c=a`, interior shear differs
from the returned value by `p/(2 pi a)`. Other fields are continuous across the ring.

**It fails when:** Values are not finite, `a > b > 0`, `b <= c <= a`, or `b <= r <= a`
fails, neither edge restrains deflection, or the numerical solution is not finite.

**Method:** Integrates the radial plate equation with the ring's shear jump and solves

**Sources:** complete; see docs/methods/annular_edges.md#annular_ring and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).
four edge conditions. Simply supported or clamped edges restrain deflection.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## Off-centre point load on a circular plate (Rust module)

This function is in `ricemath_plates_shells::circular_offcentre`. The C library, C#, Java, Python, MATLAB and Octave, Perl, R, Fortran, COBOL, Go, Ada, JavaScript and TypeScript, the Excel XLL and the Excel add-in in `excel/` have it. In Go it is `CircularOffcentre`, in Ada `Circular_Offcentre`, in JavaScript `circularOffcentre` and in the Excel add-in `PLATESSHELLS.CIRCULAR_OFFCENTRE`.

### `circular_offcentre`

```rust
let values = circular_offcentre(&plate, Edge::Clamped, 1.0, 500.0, 0.5, [0.25, 1.0], 60)?;
```

**In plain words:** Finds how a round plate bends under one force that is not at its centre.

**More detail:** The result has four numbers: deflection, radial moment, tangential moment and twisting moment. The load is not at the centre, so the answer changes with the angle. The method is a [Fourier series](https://en.wikipedia.org/wiki/Fourier_series) in the angle, and each harmonic is solved in closed form with the edge condition.

**How it fits:** For a force at the centre, use [`circular_point`](#circular_point), which is simpler.

**Inputs:** A plate; the edge (simply supported or clamped); radius `a` (length); force `p`; load
radius `c` from `0` up to but not including `a` (length); the point `[r, theta]` with `r` in
`(0, a]` (length) and `theta` in radians from the load line; `terms`, the last harmonic of the
sum (at least 1; use more when `r` is close to `c`).

**Result:** `[w, mr, mt, mrt]`: deflection (length), radial and tangential bending moments and
twisting moment (force times length per length). With `c = 0` the values are those of `circular_point`.

**It fails when:** Values are not finite, `c` is not in `[0, a)`, `r` is not in `(0, a]`, the point
is the load point (the moments are infinite there), `terms` is 0, or the result is not finite.

**Method:** A Fourier series in the angle; each harmonic is solved in closed form with the edge

**Sources:** complete; see docs/methods/circular_offcentre.md#circular_offcentre and the [bibliography](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/bibliography.md).
conditions (module doc).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

