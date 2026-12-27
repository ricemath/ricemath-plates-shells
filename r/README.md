# ricemathplatesshells

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library does the arithmetic of flat plates and thin shells. A plate is a thin flat slab, such as a floor panel or a steel lid. A shell is a thin curved skin, such as a dome, a tank wall or a pipe. You give the size of the part, the material and the load. The library tells you how much the part bends and what forces and bending moments act inside it. Engineers, students and makers use it to check a design before they build it. For example, you can ask how far a round steel lid, 1 metre wide, bends down when the pressure of the water on it is known.

## Install

The package calls the compiled library. Build the library first, then install the package from the `r` folder of the source tree:

```sh
cargo build --release -p ricemath-plates-shells-capi
RICEMATH_PLATES_SHELLS_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

- The package needs R 4.0 or later and a C compiler.
- The `RICEMATH_PLATES_SHELLS_LIBDIR` folder must hold the static library file `libricemath_plates_shells_capi.a`. The package links it statically, so the build folder is not needed after the install.
- The tests need the `testthat` package.

Load the package like this:

```r
library(ricemathplatesshells)
```

## Quick start

Deflection is how far a point moves out of the plate plane. A bending moment is a turning effort per unit length. A radial moment acts along a radius. A clamped edge cannot move or turn.

This program calculates the centre deflection and the radial moment of a clamped round plate under an even pressure:

```r
library(ricemathplatesshells)

p <- plate(210e9, 0.01, 0.3)
result <- circular_uniform(p, "clamped", 0.5, 1e4, 0)
cat(sprintf("deflection %.6e\n", result[["w"]]))
cat(sprintf("radial moment %.3f\n", result[["mr"]]))
```

The program prints this:

```text
deflection 5.078125e-04
radial moment 203.125
```

Use one system of units for all inputs, for example newtons and metres. The results are then in the same system.

## Functions

Each function takes plain numbers and returns a named numeric vector. `plate(e, h, nu)` makes the plate that the plate functions need: `e` is Young's modulus, `h` is the thickness and `nu` is Poisson's ratio. The `edge` input is `"simply_supported"` or `"clamped"`. A pair such as `size`, `at`, `load` or `loads` is a numeric vector of two numbers. `patch` is a numeric vector of four numbers. `terms` is a whole number that sets how many series terms the library sums.

### `circular_uniform`

**Call:** `circular_uniform(plate, edge, a, q, r)`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

**Call:** `circular_point(plate, edge, a, p, r)`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `p`: the total force at the centre, in a force unit. It must be finite.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

**Call:** `circular_patch(plate, edge, a, q, c, r)`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `edge`: how the rim is held: simply supported or clamped.
- `a`: the radius of the plate, in a length unit. It must be finite and more than 0.
- `q`: the pressure on the disk, in force on each area. It must be finite.
- `c`: the radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`.
- `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

**Call:** `annular_uniform(plate, edge, a, b, q, r)`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `q`: the pressure, in force on each area. It must be finite.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

**Call:** `annular_inner_load(plate, edge, a, b, p, r)`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `edge`: how the outer rim is held: simply supported or clamped.
- `a`: the outer radius, in a length unit. It must be finite and more than 0.
- `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`.
- `p`: the total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length.
- `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

**Call:** `navier_uniform(plate, size, q, at, terms)`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

**Call:** `navier_patch(plate, size, q, patch, at, terms)`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure on the patch, in force on each area. It must be finite.
- `patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate.
- `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

**Call:** `navier_point(plate, size, p, load, at, terms)`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `p`: the force, in a force unit. It must be finite. It is a force and not a pressure.
- `load`: the point `[x, y]` where the force acts. It must be inside the plate.
- `at`: the point `[x, y]` where you want the result. It must be inside the plate.
- `terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

**Call:** `levy_simply_supported(plate, size, q, at, terms)`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

**Call:** `levy_clamped(plate, size, q, at, terms)`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Inputs:**
- `plate`: the plate from `plate(e, h, nu)`.
- `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`.
- `q`: the pressure, in force on each area. It must be finite.
- `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate.
- `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `sphere_pressure`

**Call:** `sphere_pressure(p, radius)`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

**Call:** `cylinder_pressure(p, radius)`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

**Call:** `cone_pressure(p, alpha, r0)`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708).
- `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

**Call:** `ellipsoid_pressure(p, a, b, phi)`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius at the equator, in a length unit. It must be finite and more than 0.
- `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0.
- `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

**Call:** `torus_pressure(p, a, r0, phi)`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Inputs:**
- `p`: the inner pressure, in force on each area. It must be finite.
- `a`: the radius of the tube, in a length unit. It must be finite and more than 0.
- `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`.
- `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

**Call:** `spherical_dome_weight(g, radius, phi)`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Inputs:**
- `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

**Call:** `spherical_dome_snow(s, radius, phi)`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Inputs:**
- `s`: the load on each area of the ground, in a force unit on each area. It must be finite.
- `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0.
- `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

**Call:** `conical_roof_weight(g, alpha, s)`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Inputs:**
- `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite.
- `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground.
- `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

**Call:** `cylinder_edge(plate, radius, loads, x)`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Inputs:**
- `plate`: the wall material and thickness, from `plate`. Its thickness must be the thickness of the shell.
- `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0.
- `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite.
- `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

## Expanded plate loads

### `annular_uniform_edges`

Call `annular_uniform_edges(plate, edges, a, b, q, r)`. R numeric values use double precision. There is no `_f32` entry point. Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `Result5(w, slope, mr, mt, shear)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `annular_uniform_edges(plate(12, 1, 0.3), c(1,3), 1, .2, 1, .5)[["w"]]` prints `0.0132129412` with `sprintf("%.10f", ...)`.

### `annular_ring`

Call `annular_ring(plate, edges, a, b, p, c, r)`. R numeric values use double precision. There is no `_f32` entry point. Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `Result5(w, slope, mr, mt, shear)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `annular_ring(plate(12, 1, 0.3), c(1,3), 1, .2, 1, .6, .5)[["w"]]` prints `0.0037226879` with `sprintf("%.10f", ...)`.

### `levy_edges_uniform`

Call `levy_edges_uniform(plate, edges, size, q, at, terms)`. R numeric values use double precision. There is no `_f32` entry point. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_uniform(plate(12, 1, 0.3), c(1,2), c(2,3), 1, c(1,0), 21)[["w"]]` prints `0.1271466928` with `sprintf("%.10f", ...)`.

### `levy_edges_hydrostatic`

Call `levy_edges_hydrostatic(plate, edges, size, q, at, terms)`. R numeric values use double precision. There is no `_f32` entry point. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_hydrostatic(plate(12, 1, 0.3), c(1,2), c(2,3), c(1,2), c(1,0), 21)[["w"]]` prints `0.2025362161` with `sprintf("%.10f", ...)`.

### `levy_edges_point`

Call `levy_edges_point(plate, edges, size, p, load_at, at, terms)`. R numeric values use double precision. There is no `_f32` entry point. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_point(plate(12, 1, 0.3), c(1,2), c(2,3), 1, c(1,.3), c(1,0), 21)[["w"]]` prints `0.0529118730` with `sprintf("%.10f", ...)`.

### `circular_offcentre`

Call `circular_offcentre(plate, edge, a, p, c, at, terms)`. R numeric values use double precision. There is no `_f32` entry point. `edge` is `"simply_supported"` or `"clamped"`. The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

The result is four numbers: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite. An invalid input stops the call with an error of class `ricemath_error`.

Example: `circular_offcentre(plate(12, 1, 0.3), "clamped", 1, 1, 0.5, c(0.5, 1), 60)[["w"]]` prints `0.0050336094` with `sprintf("%.10f", ...)`.

## Series convergence helpers

### `series_sum_st`

**In plain words:** Adds terms until the last term is small compared with the sum. Use it for terms that shrink quickly. This rule does not prove that a series converges.

**Call:** `series_sum_st(max_terms, rel_tol, term)`. `term(k)` is an R function that gives one finite dimensionless number, with `k` counted from 0. `max_terms` is a whole number from 1 to 2^32-1. `rel_tol` is a finite positive dimensionless number.

**Result:** a named vector `c(sum, terms)`: the dimensionless sum and the number of terms used. It uses double precision.

**It fails when:** an input is invalid, a term or the sum is not finite, or the stop rule does not hold within `max_terms`. The error has class `ricemath_error`. An error in `term` stops the call and is raised as an ordinary R error with its text; it does not cross the C call.

**Example:**

```r
series_sum_st(100, 1e-6, function(k) 0.5^k)
#>      sum    terms
#> 1.999998 20.000000
```

### `series_sum_aitken`

**In plain words:** Estimates a series sum from three successive partial sums. Use it to speed up an alternating series or a series whose terms shrink by a fixed ratio.

**Call:** `series_sum_aitken(max_terms, rel_tol, term)`, with the same `term` and `rel_tol` as `series_sum_st`. `max_terms` must be at least 3.

**Result and errors:** as `series_sum_st`.

**Example:**

```r
series_sum_aitken(50, 1e-12, function(k) 0.5^k)
#>   sum terms
#>     2     4
```

## Errors

A function stops with an error when an input is NaN, infinite or outside its limits. It checks the inputs in the order of its arguments and names the first input that fails. The error has the class `ricemath_error`. Your R session goes on. You can catch the error with `tryCatch`.

The error has these fields: `status`, `kind`, `field` (the name of the input), `reason` and `position` (the place of the input, from 0).

```r
library(ricemathplatesshells)

tryCatch(
  cone_pressure(1e5, 2.0, 1.0),
  ricemath_error = function(e) {
    cat(e$kind, e$field, e$position, "\n")
    cat(e$reason, "\n")
  }
)
```

The program prints this:

```text
invalid_input alpha 1 
must be in [0, pi / 2) 
```

A wrong `edge` text, a wrong number of values or a `terms` value that is not a whole number also stops with an error. Correct the call and run it again.

## Number types

- All numbers are R numbers (64-bit).
- `terms` is a whole number from 1 to 4294967295. The result is a partial sum. Increase `terms` and compare results to check convergence, especially for moments near a point load.

## Uncertainty

Plain calls do not change. A caller who wants an uncertainty can pass numbers of the S3 class `uncertain`. This package does not import the package of that class and has no new entry in Imports. Use one measured number for each input, in the order of the plain function.

```r
library(ricemathplatesshells)

p <- plate(2.1e11, 0.01, 0.3)
plain <- circular_uniform(p, "clamped", 1.0, 1000.0, 0.5)
# With a measured load q (value 1000, std_dev 10): q <- uncertain(1000, 10)
# measured <- circular_uniform(p, "clamped", 1.0, q, 0.5)
```

The value of an uncertain result has the same bits as the plain result. Each field of the result is an uncertain number. If an input is within 2 standard deviations of its limit, the call gives the result and a warning of the class `near_limit_warning` that names the input. A field that is not available is `NA`, and the result has `unavailable`, which maps the field name to the reason. Array inputs do not take uncertain numbers. See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. Only changes that an R user can see are here.

### 0.1.1

- First release of the R package.
- It has all functions of this page.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-plates-shells/blob/main/CHANGELOG.md).

## Help

Found a fault or have a question? Open an issue on the [issues page](https://github.com/ricemath/ricemath-plates-shells/issues).

The source folder of the package is [r](https://github.com/ricemath/ricemath-plates-shells/tree/main/r).

The batch functions are in the Rust library only.

Not in this language: `sphere_pressure_batch`, `cylinder_pressure_batch`, `batch_kernel`

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
