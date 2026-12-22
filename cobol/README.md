# Plates and shells for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-plates-shells/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-plates-shells/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-plates-shells/bl <<cut 1675 chars by kit>>

This library gives you the deflection, the bending moments and the forces of plates and shells. You call it from GnuCOBOL with CALL. It works with round plates, rings, rectangular plates, domes, cones, spheres, cylinders and tanks. All numb <<cut 99 chars by kit>>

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

Each function returns a status. It is 0 when the call worked. Otherwise the kind is the status modulo 256 (call `rm_platesshells_error_kind`), and the number of the faulty argument, counted from 0, is the status divided by 256, minus 1. The <<cut 275 chars by kit>>

## Functions

Each function also has a `_f32` version with `COMP-1` values. The title of each section is the short name. Its C name is on the first line.

### `circular_uniform`

**C name:** `rm_platesshells_circular_uniform`

**In plain words:** Tells you how a solid round plate bends when the same pressure pushes on all of it. Use it for a round lid or a round hatch under an even load.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the rim is held: simply supported or clamped. - `a`: the radius of the plate, in a length unit. It must be finite and more than 0. - `q`: the pressure, in force on each area. <<cut 198 chars by kit>>

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, or `r` is not finite or is outside 0 to `a`. It fails when a result is too large for the number type.

**Method:** It uses the exact closed formulas of the plate with a round shape, written so that the answer stays exact near the rim.

### `circular_point`

**C name:** `rm_platesshells_circular_point`

**In plain words:** Tells you how a solid round plate bends when one force pushes on its centre. Use it for a plate with a single load on the middle, such as a heavy post on a round cover.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the rim is held: simply supported or clamped. - `a`: the radius of the plate, in a length unit. It must be finite and more than 0. - `p`: the total force at the centre, in a  <<cut 164 chars by kit>>

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `p` is not finite, or `r` is not finite or is outside the range above 0 up to `a`.

**Method:** It uses the closed formulas for a force at the centre of a round plate.

### `circular_patch`

**C name:** `rm_platesshells_circular_patch`

**In plain words:** Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only. Use it when the load covers the middle of the plate and not all of it.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the rim is held: simply supported or clamped. - `a`: the radius of the plate, in a length unit. It must be finite and more than 0. - `q`: the pressure on the disk, in force o <<cut 254 chars by kit>>

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `q` is not finite, `c` is outside the range above 0 up to `a`, or `r` is outside 0 to `a`.

**Method:** It uses the closed formulas for a pressure on a central disk, one set inside the disk and one set outside it.

### `annular_uniform`

**C name:** `rm_platesshells_annular_uniform`

**In plain words:** Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes on all of it. Use it for a washer-shaped plate or a flange whose inner edge is free.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the outer rim is held: simply supported or clamped. - `a`: the outer radius, in a length unit. It must be finite and more than 0. - `b`: the inner radius, in the same length  <<cut 201 chars by kit>>

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is not finite or is outside the range above 0 and below `a`. It fails when `q` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a free inner edge.

### `annular_inner_load`

**C name:** `rm_platesshells_annular_inner_load`

**In plain words:** Tells you how a flat ring bends when a line load pulls or pushes along its inner edge. Use it when a post or a pipe carries a load into the inner edge of a washer-shaped plate.

**Inputs:** - `plate`: the plate from `Plate::new`. - `edge`: how the outer rim is held: simply supported or clamped. - `a`: the outer radius, in a length unit. It must be finite and more than 0. - `b`: the inner radius, in the same length  <<cut 259 chars by kit>>

**Result:** five numbers: `[deflection, slope, radial moment, tangential moment, shear force]` at the distance `r`.

**It fails when:** `a` is not finite or not more than 0. It also fails when `b` is outside the range above 0 and below `a`. It fails when `p` is not finite, or `r` is outside `b` to `a`. The checks run in this order.

**Method:** It uses the closed formulas of a ring plate with a load along the inner edge.

### `navier_uniform`

**C name:** `rm_platesshells_navier_uniform`

**In plain words:** Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four edges rest on supports. Use it for a floor panel or a window pane under an even load.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure, in force on each area. It must be finite. - `at`: the point `[x, y]` wh <<cut 192 chars by kit>>

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series that fits a plate with four simply supported edges.

### `navier_patch`

**C name:** `rm_platesshells_navier_patch`

**In plain words:** Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and all four edges rest on supports. Use it for a load that covers only part of the plate.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure on the patch, in force on each area. It must be finite. - `patch`: four  <<cut 351 chars by kit>>

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, the patch is not finite or leaves the plate, `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of the patch.

### `navier_point`

**C name:** `rm_platesshells_navier_point`

**In plain words:** Tells you how a rectangular plate bends when one force pushes on a single spot and all four edges rest on supports. Use it for a heavy leg or a machine foot on a plate.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `p`: the force, in a force unit. It must be finite. It is a force and not a pressure. - `l <<cut 258 chars by kit>>

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `p` is not finite, `load` or `at` is outside the plate, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a double sine series with the load of one force.

### `levy_simply_supported`

**C name:** `rm_platesshells_levy_simply_supported`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when all four edges rest on supports. It gives the same answer as `navier_uniform` and uses a shorter series. Use it when you want a fast and exact answer.

**Inputs:** - `plate`: the plate from `Plate::new`. - `size`: the two side lengths `[a, b]`, in a length unit. Each must be finite and more than 0. - `q`: the pressure, in force on each area. It must be finite. - `at`: the point `[x, y]` wh <<cut 208 chars by kit>>

**Result:** four numbers: `[deflection, moment in x, moment in y, twisting moment]` at the point.

**It fails when:** `size` is not finite and positive. It also fails when `q` is not finite, `x` or `y` is outside its range, or `terms` is 0. The checks run in this order.

**Method:** It adds the terms of a single sine series, and it solves the exact shape across the plate for each term.

### `levy_clamped`

**C name:** `rm_platesshells_levy_clamped`

**In plain words:** Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on supports and the other two are held fixed. Use i
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 14525 bytes)
