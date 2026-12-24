# ricemath-plates-shells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

## In plain words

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

All functions work with `f32` and `f64` numbers. Use `f64` when you can. Use one system of units for all inputs, for example newtons and metres. The results are then in the same system.

## Numbers with an uncertainty

The plain calls below do not change. Each function section ends with a line **With uncertainty** for a reader who knows the standard deviation of an input. The [guide](../guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side.

## Plate set-up

### `Plate::new`

**In plain words:** Makes the description of a plate from its material and its thickness. You need it first, because the plate functions take it as an input.

**Inputs:**
- `e`: Young's modulus of the material, in a pressure unit such as pascals. It must be finite and more than 0.
- `h`: the thickness of the plate, in a length unit such as metres. It must be finite and more than 0.
- `nu`: Poisson's ratio, with no unit. It must be more than -1 and not more than 0.5.

**Result:** a `Plate` that holds `e`, `h`, `nu` and the flexural rigidity `d`.

**It fails when:** `e` or `h` is not finite or is not more than 0. It also fails when `nu` is not finite or is outside the range. It fails when the rigidity is too large or too small for the number type.

**Method:** It computes the rigidity as `e * h^3 / (12 * (1 - nu^2))`.

**With uncertainty:** The uncertain form is `Plate::new_u` in Rust. Python, R, Java, JavaScript and Fortran use the same name; Ada has no separate call for it and takes a `Measured_Plate` in each plate function; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `e` > 0, `h` > 0 or -1 < `nu` <= 0.5. The result is the rigidity with its `std_dev`. This function has no seam, so no output is unavailable.

## Round plates

### `circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

**With uncertainty:** The uncertain form is `circular_uniform_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, the plate inputs, or `r` from 0 to `a`. The edge choice is not a number and has no `std_dev`. This function has no seam, so no output is unavailable.

### `circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `p`: the total force at the centre, in a force unit. It must be finite.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.

**With uncertainty:** The uncertain form is `circular_point_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, `r` from 0 (not included) to `a`, or the point `r` = `a` / 2. The edge choice is not a number and has no `std_dev`. The seam at `r` = `a` / 2 is where the form of the logarithm changes. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

### `circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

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

**With uncertainty:** The uncertain form is `circular_patch_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, 0 < `c` <= `a`, `r` from 0 to `a`, or the seams `r` = `c`, `c` = `a` / 2, `r` = `a` / 2 and `r` = 2 `c`. The edge choice is not a number and has no `std_dev`. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

### `annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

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

**With uncertainty:** The uncertain form is `annular_uniform_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves 0 < `b` < `a`, `r` from `b` to `a`, or the seams `b` = `a` / 2 and `r` = `a` / 2. The edge choice is not a number and has no `std_dev`. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

### `annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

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

**With uncertainty:** The uncertain form is `annular_inner_load_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves 0 < `b` < `a`, `r` from `b` to `a`, or the seams `b` = `a` / 2 and `r` = `a` / 2. The edge choice is not a number and has no `std_dev`. A seam is a place where the formula changes. Its outputs are continuous there, so you get the result with the same warning. An output is unavailable only if its step across the seam is more than 1 percent of its `std_dev`.

## Rectangular plates

### `navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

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

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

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

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Inputs:**
- `plate`: the plate from `Plate::new`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_edges_uniform`

Import these three functions and `LevyEdge` from `ricemath_plates_shells::levy_edges`.
For the centre, pass `at = [a/2, 0.0]`.

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is supported, fixed or free. Use it for a panel with one free edge, such as a slab that cantilevers from a wall.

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

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_edges_hydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one edge to the other, such as the push of a liquid on a wall panel.

**Inputs:** as `levy_edges_uniform`, with `q` as two numbers `[pressure at y = -b/2, pressure at y = b/2]`. Both must be finite. `[q, q]` is the even pressure.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**Example:** `levy_edges_hydrostatic(&plate, [LevyEdge::Clamped, LevyEdge::Free], [2.0, 3.0], [0.0, 1.0], [1.0, 0.5], 41)`.

**It fails when:** `size` is not finite and positive, a value of `q` is not finite, `x` or `y` is outside its range, or `terms` is 0, in this order.

**Method:** As `levy_edges_uniform`; the load that is linear across the plate is its own particular solution for each term.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `levy_edges_point`

**In plain words:** Tells you how a rectangular plate bends under one concentrated force, with each of two opposite edges supported, fixed or free, and the other two supported.

**Inputs:** as `levy_edges_uniform`, with `p` (the force, finite) in place of `q`, and `load_at = [xi, eta]` after it: `xi` runs from 0 to `a`, `eta` is inside `(-b/2, b/2)`, measured from the middle.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point. The moments are infinite at the load point and converge slowly near it.

**Example:** `levy_edges_point(&plate, [LevyEdge::Free, LevyEdge::Free], [2.0, 3.0], 1.0, [1.0, 0.0], [1.0, 0.5], 41)`.

**It fails when:** `size` is not finite and positive, `p` is not finite, the load point is outside the plate or on the edges `y = +-b/2`, the result point is outside its range, or `terms` is 0, in this order.

**Method:** It adds all `terms` terms of a single sine series. Each term is solved on the two sides of the load line, with a jump of the shear force across it equal to the load.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Shells under inner pressure

### `sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

**With uncertainty:** The uncertain form is `sphere_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0. This function has no seam, so no output is unavailable.

### `cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

**With uncertainty:** The uncertain form is `cylinder_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0. This function has no seam, so no output is unavailable.

### `cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

**With uncertainty:** The uncertain form is `cone_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `r0` > 0 or 0 <= `alpha` < pi/2. This function has no seam, so no output is unavailable.

### `ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

**With uncertainty:** The uncertain form is `ellipsoid_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0, `b` > 0 or 0 <= `phi` <= pi. This function has no seam, so no output is unavailable.

### `torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

**With uncertainty:** The uncertain form is `torus_pressure_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `a` > 0 or `r0` > `a`. This function has no seam, so no output is unavailable.

## Domes and roofs

### `spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Inputs:**
- `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

**With uncertainty:** The uncertain form is `spherical_dome_weight_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0 or 0 <= `phi` < pi. This function has no seam, so no output is unavailable.

### `spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Inputs:**
- `s`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

**With uncertainty:** The uncertain form is `spherical_dome_snow_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `radius` > 0 or 0 <= `phi` <= pi/2. This function has no seam, so no output is unavailable.

### `conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Inputs:**
- `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.

**With uncertainty:** The uncertain form is `conical_roof_weight_u` in Rust. Python, R, Java, JavaScript, Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` names the input when the value plus or minus 2 standard deviations leaves `s` >= 0 or 0 <= `alpha` < pi/2. This function has no seam, so no output is unavailable.

## Cylinder edge

### `cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Inputs:**
- `plate`: the wall material and thickness, from `Plate::new`. Its thickness must be the thickness of the shell.
- `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite.
- `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Series convergence helpers

Available in Rust, Go, C, Python, R (see the R page), [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md#series-convergence-helpers), [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md), and [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md).

### `series_sum_st`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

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

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `series_sum_aitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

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

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

## Many inputs in one call

These functions are in the Rust library only. The pages of the other languages do not have them.

### `sphere_pressure_batch`

**In plain words:** Runs `sphere_pressure` for many pairs of inputs in one call. Each result has the same bits as the single call.

**Inputs:**
- `p`: a slice of inner pressures. Each must be finite.
- `radius`: a slice of radii. Each must be finite and more than 0.
- `out`: a slice for the results. The three slices must have the same length.

**Result:** `out[i]` holds `[meridian force, hoop force]` or the error of the single call for lane `i`.

**It fails when:** the three slices have different lengths. Then nothing is written.

**Method:** It does the same operations as `sphere_pressure`, in chunks of at most 64 lanes.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `cylinder_pressure_batch`

**In plain words:** Runs `cylinder_pressure` for many pairs of inputs in one call. Each result has the same bits as the single call.

**Inputs:**
- `p`: a slice of inner pressures. Each must be finite.
- `radius`: a slice of radii. Each must be finite and more than 0.
- `out`: a slice for the results. The three slices must have the same length.

**Result:** `out[i]` holds `[axial force, hoop force]` or the error of the single call for lane `i`.

**It fails when:** the three slices have different lengths. Then nothing is written.

**Method:** It does the same operations as `cylinder_pressure`, in chunks of at most 64 lanes.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `batch_kernel`

**In plain words:** Tells you which lane code runs. Today it gives `"scalar"`.

**Inputs:** none.

**Result:** the name of the kernel, as text.

**It fails when:** it does not fail.

**Method:** It returns a fixed name.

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

**Inputs:** A plate; `[inner, outer]` edges; outer radius `a` and inner radius `b` (length),
pressure `q` (force/area), and radius `r` (length). Choose simply supported, clamped, guided
or free edges. Guided edges keep zero slope and carry no transverse force.

**Result:** `[w, slope, mr, mt, qr]`: deflection (length), slope (radians), radial and hoop
moments per length, and radial shear force per length.

**It fails when:** Values are not finite, `a > b > 0` or `b <= r <= a` fails, both edges
are guided or free, or the numerical system or result is outside the finite range.

**Method:** Integrates the radial plate equation and solves four edge conditions.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

### `annular_ring`

```rust
let values = annular_ring(&plate, [AnnularEdge::Free, AnnularEdge::Clamped],
    0.5, 0.1, 100.0, 0.3, 0.2)?;
```

**In plain words:** Finds how a ring-shaped plate bends under a force spread around a circle.

**Inputs:** A plate; `[inner, outer]` edges; outer radius `a`, inner radius `b`, total
ring force `p`, ring radius `c`, and evaluation radius `r`. Radii are lengths, `p` is force.
The ring may lie on either edge. Support options are the same as above.

**Result:** `[w, slope, mr, mt, qr]` in length, radians, moment/length, moment/length,
force/length. At `r=c` shear is the outer-side limit. At `c=a`, interior shear differs
from the returned value by `p/(2 pi a)`. Other fields are continuous across the ring.

**It fails when:** Values are not finite, `a > b > 0`, `b <= c <= a`, or `b <= r <= a`
fails, neither edge restrains deflection, or the numerical solution is not finite.

**Method:** Integrates the radial plate equation with the ring's shear jump and solves
four edge conditions. Simply supported or clamped edges restrain deflection.

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## Off-centre point load on a circular plate (Rust module)

This function is in `ricemath_plates_shells::circular_offcentre`. Other language bindings do not have it yet.

### `circular_offcentre`

```rust
let values = circular_offcentre(&plate, Edge::Clamped, 1.0, 500.0, 0.5, [0.25, 1.0], 60)?;
```

**In plain words:** Finds how a round plate bends under one force that is not at its centre.

**Inputs:** A plate; the edge (simply supported or clamped); radius `a` (length); force `p`; load
radius `c` from `0` up to but not including `a` (length); the point `[r, theta]` with `r` in
`(0, a]` (length) and `theta` in radians from the load line; `terms`, the last harmonic of the
sum (at least 1; use more when `r` is close to `c`).

**Result:** `[w, mr, mt, mrt]`: deflection (length), radial and tangential bending moments and
twisting moment (force times length per length). With `c = 0` the values are those of `circular_point`.

**It fails when:** Values are not finite, `c` is not in `[0, a)`, `r` is not in `(0, a]`, the point
is the load point (the moments are infinite there), `terms` is 0, or the result is not finite.

**Method:** A Fourier series in the angle; each harmonic is solved in closed form with the edge
conditions (module doc).

**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, a function you supply, or a count of terms, so it has no uncertain form.

