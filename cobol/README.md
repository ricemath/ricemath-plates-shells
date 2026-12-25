# Plates and shells for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-plates-shells/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-plates-shells/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-plates-shells/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-plates-shells/blob/main/fortran/README.md) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-plates-shells/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-plates-shells/blob/main/cobol/README.md)

This library gives you the deflection, the bending moments and the forces of plates and shells. You call it from GnuCOBOL with CALL. It works with round plates, rings, rectangular plates, domes, cones, spheres, cylinders and tanks. All numbers are in one consistent set of units: if you give metres and newtons, you get metres and newtons.

## Install

You need GnuCOBOL 3 or later (`cobc`) and the C library of this project (`libricemath_plates_shells_capi.a`, with the header `ricemath_platesshells.h`).

1. Copy the folder `cobol/copybooks` into your project. It holds the structs, the status codes and the constants of the header.
2. Build your program and link the library:

   `cobc -x -fstatic-call -I copybooks -o myprog myprog.cob libricemath_plates_shells_capi.a -lm -ldl -lpthread`

3. To use the shared library instead, link it with `-L<folder> -lricemath_plates_shells_capi` and leave out `-fstatic-call`.

## Example

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMPSCODE.
       COPY RMPSDET.
       COPY RMPSRES.
       01  STATUS-CODE   PIC S9(9) COMP-5.
       01  KIND          PIC S9(9) COMP-5.
       01  PRESSURE      COMP-2 VALUE 1000000.
       01  RADIUS        COMP-2 VALUE 2.
       01  BAD-RADIUS    COMP-2 VALUE -2.
       01  HOOP-OUT      PIC -9(9).99.
       PROCEDURE DIVISION.
           CALL "rm_platesshells_sphere_pressure" USING
               BY VALUE PRESSURE BY VALUE RADIUS
               BY REFERENCE RM-RESULT2 RM-DETAIL
               RETURNING STATUS-CODE
           MOVE RM-R2-N-HOOP TO HOOP-OUT
           DISPLAY "status " STATUS-CODE " hoop " HOOP-OUT
           CALL "rm_platesshells_sphere_pressure" USING
               BY VALUE PRESSURE BY VALUE BAD-RADIUS
               BY REFERENCE RM-RESULT2 RM-DETAIL
               RETURNING STATUS-CODE
           CALL "rm_platesshells_error_kind" USING
               BY VALUE STATUS-CODE RETURNING KIND
           DISPLAY "status " STATUS-CODE " kind " KIND
               " field " FUNCTION TRIM(RM-DETAIL-FIELD)
           STOP RUN.
```

The first call gives status 0 and the membrane force. The second call has a radius that is not allowed. It gives a status that is not 0, and the program goes on.

## How to pass the values

- A `double` is `COMP-2`. A `float` is `COMP-1` (the `_f32` functions).
- An integer has the width of the C type: `int32_t` is `PIC S9(9) COMP-5`, `uint32_t` is `PIC 9(9) COMP-5`.
- A scalar that the C function takes by value goes `BY VALUE`.
- A struct or an array goes `BY REFERENCE`. The copybooks give the structs: `RMPSPLAT` (plates), `RMPSRES` (results), `RMPSDET` (the error detail), `RMPSCODE` (status codes and constants).
- The edge of a plate is `RM-EDGE-SIMPLY-SUPPORTED` (0) or `RM-EDGE-CLAMPED` (1).

## How to read an error

Each function returns a status. It is 0 when the call worked. Otherwise the kind is the status modulo 256 (call `rm_platesshells_error_kind`), and the number of the faulty argument, counted from 0, is the status divided by 256, minus 1. The kinds are `RM-INVALID-INPUT` (1), `RM-NULL-POINTER` (2), `RM-PANIC` (3) and `RM-UNKNOWN-ERROR` (4). The last argument of each function is the error detail (`RM-DETAIL`): it gives the name of the argument and a short reason. The results are written only when the call worked.

## Functions

Each function also has a `_f32` version with `COMP-1` values. The title of each section is the short name. Its C name is on the first line.

### `circular_uniform`

**C name:** `rm_platesshells_circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the rim is held: simply supported or clamped. - `a`: the radius of the plate, in a length unit. It must be finite and more than 0. - `q`: the pressure, in force on each area. It must be finite. A positive value pushes in the direction of positive deflection. - `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

**C name:** `rm_platesshells_circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the rim is held: simply supported or clamped. - `a`: the radius of the plate, in a length unit. It must be finite and more than 0. - `p`: the total force at the centre, in a force unit. It must be finite. - `r`: the distance from the centre where you want the result, in the same length unit. It must be more than 0 and not more than `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

**C name:** `rm_platesshells_circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the rim is held: simply supported or clamped. - `a`: the radius of the plate, in a length unit. It must be finite and more than 0. - `q`: the pressure on the disk, in force on each area. It must be finite. - `c`: the radius of the loaded disk, in the same length unit. It must be more than 0 and not more than `a`. - `r`: the distance from the centre where you want the result, in the same length unit. It must be from 0 to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

**C name:** `rm_platesshells_annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the outer rim is held: simply supported or clamped. - `a`: the outer radius, in a length unit. It must be finite and more than 0. - `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`. - `q`: the pressure, in force on each area. It must be finite. - `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

**C name:** `rm_platesshells_annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the outer rim is held: simply supported or clamped. - `a`: the outer radius, in a length unit. It must be finite and more than 0. - `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`. - `p`: the total force on the whole inner edge, in a force unit. It must be finite. Do not give a force for each length. - `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `annular_uniform_edges`

**C name:** `rm_platesshells_annular_uniform_edges`

**In plain words:** Tells you how a flat ring bends under an even pressure when each of its two edges can be simply supported, clamped, guided or free. Use it when `annular_uniform` does not fit your edges.

**Inputs:** - `plate`: the plate (`RM-PLATE`). - `edges`: two codes in a table of two `PIC S9(9) COMP-5` items, `[inner, outer]`: 0 simply supported, 1 clamped, 2 guided, 3 free. At least one edge must hold the deflection (simply supported or clamped). - `a`: the outer radius, in a length unit. It must be finite and more than 0. - `b`: the inner radius, in the same length unit. It must be more than 0 and less than `a`. - `q`: the pressure, in force on each area. It must be finite. - `r`: the distance from the centre where you want the result. It must be from `b` to `a`.

**Result:** five numbers in `RM-RESULT5`: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**Example:** For `E = 12`, `h = 1`, `nu = 0`, edges simply supported both, `a = 1`, `b = 0.01`, `q = -2` and `r = 0.01`, the slope in `RM-R5-SLOPE` is -0.013738784266299087 (the reference value of `tests/data/annular_edges.tsv`; the COBOL replay checks it).

**It fails when:** `a`, `b`, `q` or `r` is not finite, the radii do not satisfy `a > b > 0` and `b <= r <= a`, an edge code is not 0 to 3, or no edge holds the deflection. It also fails when a result is not finite. The status gives the number of the faulty argument.

**Method:** It integrates the radial plate equation and solves the four edge conditions.

### `annular_ring`

**C name:** `rm_platesshells_annular_ring`

**In plain words:** Tells you how a flat ring bends when a force is spread along a circle on it, for any pair of edges as in `annular_uniform_edges`.

**Inputs:** as `annular_uniform_edges`, with `p` in place of `q` and `c` before `r`. - `p`: the total force on the whole circle, in a force unit. It must be finite. - `c`: the radius of the loaded circle, from `b` to `a`.

**Result:** five numbers in `RM-RESULT5`, as for `annular_uniform_edges`. At `r = c` the shear is the outer-side limit.

**Example:** The replay of `tests/data/annular_edges.tsv` calls this function in 6480 cases (all supported edge pairs) and compares each value with the reference at 8192 times the machine epsilon times the scale.

**It fails when:** a value is not finite, `a > b > 0`, `b <= c <= a` or `b <= r <= a` does not hold, an edge code is not 0 to 3, or no edge holds the deflection.

**Method:** It integrates the radial plate equation with the jump of the shear force at the ring and solves the four edge conditions.

### `levy_edges_uniform`

**C name:** `rm_platesshells_levy_edges_uniform`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and each of the other two is simply supported, clamped or free. Use it for a panel with one free edge.

**Inputs:** - `plate`: the plate (`RM-PLATE`). - `edges`: two codes in a table of two `PIC S9(9) COMP-5` items, `[y = -b/2, y = b/2]`: 0 simply supported, 1 clamped, 2 free. - `size`: a table of two `COMP-2` items `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure, `BY VALUE`, finite. - `at`: a table of two `COMP-2` items `[x, y]`: `x` from 0 to `a`, `y` from `-b/2` to `b/2`. - `terms`: how many terms to add, `PIC 9(9) COMP-5`, 1 or more.

**Result:** four numbers in `RM-MOMENTS`: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**Example:** For `E = 12`, `h = 1`, `nu = 0.3`, both edges simply supported, `size = [2, 3]`, `q = 3`, `at = [1, 0]` and `terms = 1`, the deflection `RM-MO-W` is 0.3395608057007039 (the reference value of `tests/data/levy_edges.tsv`; the COBOL replay checks it to 1e-10 of the scale).

**It fails when:** `size` is not finite and positive, `q` is not finite, `x` or `y` is outside its range, an edge code is not 0 to 2, or `terms` is 0. The status gives the number of the faulty argument.

**Method:** It adds the terms of a single sine series and solves the shape across the plate for each term.

### `levy_edges_hydrostatic`

**C name:** `rm_platesshells_levy_edges_hydrostatic`

**In plain words:** Like `levy_edges_uniform`, for a pressure that changes in a straight line from one side of the plate to the other, such as a liquid on a wall panel.

**Inputs:** as `levy_edges_uniform`, with `q` as a table of two `COMP-2` items `[pressure at y = -b/2, pressure at y = b/2]` (`BY REFERENCE`). Both must be finite.

**Result:** four numbers in `RM-MOMENTS`, as for `levy_edges_uniform`.

**Example:** The replay of `tests/data/levy_edges.tsv` calls this function in 648 cases and compares each value with the reference at 1e-10 of the scale.

**It fails when:** as `levy_edges_uniform`, and when a pressure is not finite.

**Method:** As `levy_edges_uniform`; the linear load has its own particular solution for each term.

### `levy_edges_point`

**C name:** `rm_platesshells_levy_edges_point`

**In plain words:** Like `levy_edges_uniform`, for one force at one point of the plate.

**Inputs:** as `levy_edges_uniform`, with `p` in place of `q` (the force, finite, `BY VALUE`), and `load_at` (a table `[xi, eta]`) before `at`: `xi` from 0 to `a`, `eta` inside `(-b/2, b/2)`.

**Result:** four numbers in `RM-MOMENTS`, as for `levy_edges_uniform`. The moments are infinite at the load, so that point is rejected.

**Example:** The replay of `tests/data/levy_edges.tsv` calls this function in 1296 cases and compares each value with the reference at 1e-10 of the scale.

**It fails when:** as `levy_edges_uniform`, and when `p` is not finite or `load_at` is outside its range.

**Method:** It adds the terms of a sine series in the load of a line force and solves the edge conditions for each term.

### `navier_uniform`

**C name:** `rm_platesshells_navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure, in force on each area. It must be finite. - `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate. - `terms`: how many terms of the series to add. It must be 1 or more. More terms give a better answer.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

**C name:** `rm_platesshells_navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure on the patch, in force on each area. It must be finite. - `patch`: four numbers `[x, y, u, v]`: the centre of the loaded rectangle and its two full side lengths. The sides must be more than 0. The whole patch must be inside the plate. - `at`: the point `[x, y]` where you want the result. The origin is at one corner. The point must be inside the plate. - `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

**C name:** `rm_platesshells_navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `p`: the force, in a force unit. It must be finite. It is a force and not a pressure. - `load`: the point `[x, y]` where the force acts. It must be inside the plate. - `at`: the point `[x, y]` where you want the result. It must be inside the plate. - `terms`: how many terms of the series to add. It must be 1 or more. Use many terms near the load.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

**C name:** `rm_platesshells_levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure, in force on each area. It must be finite. - `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. - `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

**C name:** `rm_platesshells_levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use it for a panel that is built into a wall on two sides.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. The fixed edges are the two edges of length `a`, at `y = -b/2` and `y = b/2`. - `q`: the pressure, in force on each area. It must be finite. - `at`: the point `[x, y]` where you want the result. The `x` value runs from 0 to `a`. The `y` value runs from `-b/2` to `b/2`, measured from the middle of the plate. - `terms`: how many terms of the series to add. It must be 1 or more.

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it fits the two clamped edges for each term.

### `circular_offcentre`

**C name:** `rm_platesshells_circular_offcentre`

**In plain words:** Tells you how a round plate bends when one force pushes on it away from the centre.

**Inputs:** `RM-PLATE` from the copybook `RMPSPLAT`, the edge (`PIC S9(9) COMP-5`: 0 simply supported, 1 clamped, by value), `a`, `p` and `c` (`COMP-2`, by value), `at` (a table of two `COMP-2`, by reference), `terms` (`PIC 9(9) COMP-5`, by value). The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

**Result:** `RM-OFFCENTRE` (copybook `RMPSRES`) with `RM-OC-W`, `RM-OC-MR`, `RM-OC-MT`, `RM-OC-MRT`. The result is four numbers: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite. The test is `cobol/tests/replay_offcentre.cob`.

### `sphere_pressure`

**C name:** `rm_platesshells_sphere_pressure`

**In plain words:** Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out. Use it for a balloon, a gas ball or a round tank.

**Inputs:** - `p`: the inner pressure, in force on each area. It must be finite. - `radius`: the radius of the ball, in a length unit. It must be finite and more than 0.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. For a ball they are equal.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin ball: `p * radius / 2`.

### `cylinder_pressure`

**C name:** `rm_platesshells_cylinder_pressure`

**In plain words:** Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes out. Use it for a boiler, a gas bottle or a pipe with closed ends. The result starts with the force along the pipe.

**Inputs:** - `p`: the inner pressure, in force on each area. It must be finite. - `radius`: the radius of the cylinder, in a length unit. It must be finite and more than 0. Do not give the diameter.

**Result:** two numbers: `[axial force, hoop force]`, in force on each length. The hoop force is twice the axial force.

**It fails when:** `p` is not finite. It also fails when `radius` is not finite or not more than 0.

**Method:** It uses the balance of forces of a thin cylinder with closed ends.

### `cone_pressure`

**C name:** `rm_platesshells_cone_pressure`

**In plain words:** Tells you the pull in the wall of a thin cone when the pressure inside pushes out. Use it for a funnel or a conical tank, at one chosen ring of the cone.

**Inputs:** - `p`: the inner pressure, in force on each area. It must be finite. - `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). - `r0`: the radius of the ring where you want the result, in a length unit. It must be finite and more than 0. Do not give the slant length.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `alpha` is not finite or is outside its range, or `r0` is not finite or not more than 0. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone, with the radius divided by the cosine of the half angle.

### `ellipsoid_pressure`

**C name:** `rm_platesshells_ellipsoid_pressure`

**In plain words:** Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out. Use it for a tank with a dome-shaped end, at one chosen angle.

**Inputs:** - `p`: the inner pressure, in force on each area. It must be finite. - `a`: the radius at the equator, in a length unit. It must be finite and more than 0. - `b`: the half height from the equator to a pole, in the same length unit. It must be finite and more than 0. - `phi`: the angle between the wall normal and the axis, in radians. It must be from 0 to about 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` or `b` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell, with the two radii of curvature of the ellipsoid at the angle `phi`.

### `torus_pressure`

**C name:** `rm_platesshells_torus_pressure`

**In plain words:** Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the pressure inside pushes out. Use it for a ring-shaped tank or a pipe bend.

**Inputs:** - `p`: the inner pressure, in force on each area. It must be finite. - `a`: the radius of the tube, in a length unit. It must be finite and more than 0. - `r0`: the distance from the axis of the ring to the centre of the tube, in the same length unit. It must be finite and more than `a`. - `phi`: the angle round the tube, in radians. It must be finite.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length.

**It fails when:** `p` is not finite. It also fails when `a` is not finite or not more than 0, `r0` is not more than `a`, or `phi` is not finite. The checks run in this order.

**Method:** It uses the balance of forces of a thin shell with the two radii of curvature of the ring.

### `spherical_dome_weight`

**C name:** `rm_platesshells_spherical_dome_weight`

**In plain words:** Tells you the forces in the skin of a round dome that carries only its own weight. Use it for a dome roof of stone, concrete or metal, at one chosen angle from the top.

**Inputs:** - `g`: the weight of the dome skin on each area, in a force unit on each area. It must be finite. A weight that pulls down is positive. - `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0. - `phi`: the angle from the top of the dome, in radians. It must be from 0 up to, but not including, 3.14159.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, in a form that stays exact near the base.

### `spherical_dome_snow`

**C name:** `rm_platesshells_spherical_dome_snow`

**In plain words:** Tells you the forces in the skin of a round dome that carries a load such as snow. The load is given on each area of the ground below the dome. Use it for a dome under snow.

**Inputs:** - `s`: the load on each area of the ground, in a force unit on each area. It must be finite. - `radius`: the radius of the sphere, in a length unit. It must be finite and more than 0. - `phi`: the angle from the top of the dome, in radians. It must be from 0 to 1.5708 (a quarter turn).

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `s` is not finite. It also fails when `radius` is not finite or not more than 0, or `phi` is not finite or is outside its range. The checks run in this order.

**Method:** It uses the balance of forces of a thin dome with no bending, for a load on the plan area.

### `conical_roof_weight`

**C name:** `rm_platesshells_conical_roof_weight`

**In plain words:** Tells you the forces in the skin of a cone-shaped roof that carries only its own weight. Use it for a conical roof, at one chosen distance from the tip.

**Inputs:** - `g`: the weight of the roof skin on each area, in a force unit on each area. It must be finite. - `alpha`: the half angle at the tip of the cone, in radians. It must be from 0 up to, but not including, a quarter turn (about 1.5708). It is not the angle to the ground. - `s`: the distance from the tip along the roof surface, in a length unit. It must be finite and not negative.

**Result:** two numbers: `[meridian force, hoop force]`, in force on each length. A negative number is a push.

**It fails when:** `g` is not finite. It also fails when `alpha` is not finite or is outside its range, or `s` is not finite or is negative. The checks run in this order.

**Method:** It uses the balance of forces of a thin cone with no bending.

### `cylinder_edge`

**C name:** `rm_platesshells_cylinder_edge`

**In plain words:** Tells you how the wall of a long thin pipe bends near its end when a turning effort and a cutting force act on that end. Use it to see how far the bending reaches into the pipe.

**Inputs:** - `plate`: the wall material and thickness, from `Plate::new`. Its thickness must be the thickness of the shell. - `radius`: the radius of the pipe, in a length unit. It must be finite and more than 0. - `loads`: two numbers `[m0, q0]`: the bending moment and the shear force on the end, for each length of the circle. Both must be finite. - `x`: the distance from the loaded end along the pipe, in the same length unit. It must be finite and not negative.

**Result:** four numbers: `[deflection, slope, bending moment, shear force]` at the distance `x`. The bending dies out as `x` grows.

**It fails when:** `radius` is not finite or not more than 0. It also fails when `m0` or `q0` is not finite, or `x` is not finite or is negative.

**Method:** It uses the exact solution of the long thin cylinder, which falls off with the distance from the end.

## Functions that COBOL cannot call

`rm_platesshells_series_sum_st` and `rm_platesshells_series_sum_aitken` take a C callback that gets an integer by value and gives a `double` back. A COBOL program, even as a `PROCEDURE-POINTER` set with `SET ... TO ENTRY`, receives its arguments by reference and gives back no `double`, so it cannot be this callback. Use these two from C.

Not in this language: `batch_kernel`, `cylinder_pressure_batch`, `sphere_pressure_batch`

## Numbers with an uncertainty

Plain calls do not change: same names, same arguments, same results. This section is only for a program that wants an uncertainty.

Copy `RMPSUNC.cpy` as well. It has the tables whose names end in `-U`. For each input of the plain function, fill one value and one std_dev, in the order of the plain function (a plate gives e, h, nu first). Then call the C function with the ending `_propagate`: COBOL passes arrays by reference. The call gives the value and the std_dev of each output in `RM-OUT-VAL-U` and `RM-OUT-SD-U`. The value is the same as the value of the plain call.

```cobol
      * plain call
           CALL "rm_platesshells_sphere_pressure" USING
               BY VALUE PRESSURE BY VALUE RADIUS
               BY REFERENCE RM-RESULT2 RM-DETAIL
               RETURNING STATUS-CODE
      * the same call with one (value, std_dev) pair for each input
           MOVE PRESSURE TO RM-IN-VAL-U(1)
           MOVE 1000 TO RM-IN-SD-U(1)
           MOVE RADIUS TO RM-IN-VAL-U(2)
           MOVE 0.01 TO RM-IN-SD-U(2)
           CALL "rm_platesshells_sphere_pressure_propagate" USING
               BY REFERENCE RM-IN-VALUE-U RM-IN-STD-DEV-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-OUT-VALUE-U RM-OUT-STD-DEV-U
               RM-OUT-NOTE-U
               BY VALUE RM-NULL-U
               BY REFERENCE RM-DETAIL
               RETURNING STATUS-CODE
```

The two `RM-NULL-U` arguments are the correlation matrix (none: the inputs are independent) and the gradient (none: not wanted). The whole program is `examples/example_u.cob`.

How to read the note: each output has a note in `RM-OUT-NOTE-N-U`. 0 is nothing to report. Otherwise the note is kind + 256 * (position of the input + 1). Kind 1 (`RM-NOTE-NEAR-LIMIT-U`) is near_limit: nominal value plus or minus 2 std_dev of that input leaves its range. The result is valid and the status is 0. Kind 2 is unavailable: the value and the std_dev are not a number. Call `rm_platesshells_note_text` with the note to get its text. A std_dev that is negative, infinite or not a number gives the status kind 5 (`RM-BAD-STD-DEV-U`).

The test `tests/replay_uncertain.cob` replays `tests/data/uncertain_reference.tsv` through these calls and fails when a function that supports an uncertainty has no call.

## Release notes

- First release of the COBOL binding: all the plate and shell functions of the C library, the copybooks, and a test that replays the reference cases.

Source: https://github.com/ricemath/ricemath-plates-shells/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-plates-shells/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
