# Excel XLL

## Install

This native add-in supports **64-bit Excel for Windows only**. It is not signed
and is distributed as a build output. The add-in is never code-signed.
Build it from this checkout (see the build steps under Technical notes). The
calculations are pure mechanics, using the same Rust core as the
[C library](c-api.md).

The output of the build is **`target/xll/ricemath_platesshells.xll`**.
Do these steps by hand on your computer, on Windows:

1. Copy `ricemath_platesshells.xll` to a trusted folder that you control and
   intend to keep. Use the file from the checked build.
2. For a downloaded file, right-click the XLL in File Explorer, choose
   **Properties**, tick **Unblock**, and choose **Apply**, then **OK**.
   Windows shows Unblock only when the file has a download mark.
   Unblock the file before adding it to Excel.
3. In 64-bit Excel for Windows, choose **File > Options > Add-ins**.
   At **Manage**, select **Excel Add-ins**, choose **Go**, then **Browse**.
   Select the XLL and enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in.
   The add-in is never signed. Confirm its origin before accepting a
   warning. If organizational policy blocks it, ask the administrator;
   this build does not provide a signed alternative.
5. Check that a formula such as `=PLATESSHELLS.SPHERE_PRESSURE(1000,2)` returns
   two values. Excel installations with a different list separator use their
   local separator in place of the comma.

## Which route

Use the Office.js add-in where it is available on Excel for the web, Mac and
Windows. Its sources are in `excel/`; its deployment needs a web server. The XLL
runs in Windows desktop Excel without a web server and is intended to be faster
on large sheets because it calls the native library directly. This is a route
choice, not a measured speed guarantee.

Both routes register the same names, `PLATESSHELLS.<ID>`. Load only one route
in an Excel session to avoid name conflicts. The XLL has no `MODEL` function.

## Functions

Use one consistent unit system. Below, F means force, L means length, P means
pressure (F/L²), and M means moment per unit length (F L/L). Angles are radians.
`e` is Young's modulus (P), `h` is thickness (L), and `nu` is dimensionless.
The XLL uses double precision and the unsuffixed C exports only.

Each C name below has the prefix `rm_platesshells_`. The XLL constructs the C
plate from `e, h, nu` and obtains all numeric results from that C function.
The edge enum is **0 = simply supported, 1 = clamped**. No other enum number is
accepted. `terms` is an integer count in [1, 4294967295]; the result is a partial
sum with that many terms, not an automatic convergence estimate. Enum or count integers above
2^53 cannot be represented exactly by Excel and are rejected with `#NUM!`.

| Excel name | Arguments in call order, with units | C function |
|---|---|---|
| `PLATESSHELLS.VERSION` | none; returns version text | `rm_platesshells_version` |
| `PLATESSHELLS.CIRCULAR` | e(P), h(L), nu(1), edge(enum), a(L), q(P), r(L) | `rm_platesshells_circular_uniform` |
| `PLATESSHELLS.ANNULAR` | e(P), h(L), nu(1), edge(enum), a(L), b(L), q(P), r(L) | `rm_platesshells_annular_uniform` |
| `PLATESSHELLS.ANNULAR_INNER_LOAD` | e(P), h(L), nu(1), edge(enum), a(L), b(L), p(F), r(L) | `rm_platesshells_annular_inner_load` |
| `PLATESSHELLS.CIRCULAR_LOAD` | e(P), h(L), nu(1), edge(enum), a(L), p(F), r(L) | `rm_platesshells_circular_point` |
| `PLATESSHELLS.CIRCULAR_PATCH` | e(P), h(L), nu(1), edge(enum), a(L), q(P), c(L), r(L) | `rm_platesshells_circular_patch` |
| `PLATESSHELLS.CYLINDER_EDGE` | e(P), h(L), nu(1), radius(L), loads([M, F/L]), x(L) | `rm_platesshells_cylinder_edge` |
| `PLATESSHELLS.SPHERICAL_DOME_WEIGHT` | g(P), radius(L), phi(rad) | `rm_platesshells_spherical_dome_weight` |
| `PLATESSHELLS.SPHERICAL_DOME_SNOW` | s(P), radius(L), phi(rad) | `rm_platesshells_spherical_dome_snow` |
| `PLATESSHELLS.CONICAL_ROOF_WEIGHT` | g(P), alpha(rad), s(L) | `rm_platesshells_conical_roof_weight` |
| `PLATESSHELLS.LEVY_SIMPLY_SUPPORTED` | e(P), h(L), nu(1), size([L, L]), q(P), at([L, L]), terms(count) | `rm_platesshells_levy_simply_supported` |
| `PLATESSHELLS.LEVY_CLAMPED` | e(P), h(L), nu(1), size([L, L]), q(P), at([L, L]), terms(count) | `rm_platesshells_levy_clamped` |
| `PLATESSHELLS.SPHERE_PRESSURE` | p(P), radius(L) | `rm_platesshells_sphere_pressure` |
| `PLATESSHELLS.CYLINDER_PRESSURE` | p(P), radius(L) | `rm_platesshells_cylinder_pressure` |
| `PLATESSHELLS.CONE_PRESSURE` | p(P), alpha(rad), r0(L) | `rm_platesshells_cone_pressure` |
| `PLATESSHELLS.ELLIPSOID_PRESSURE` | p(P), a(L), b(L), phi(rad) | `rm_platesshells_ellipsoid_pressure` |
| `PLATESSHELLS.TORUS_PRESSURE` | p(P), a(L), r0(L), phi(rad) | `rm_platesshells_torus_pressure` |
| `PLATESSHELLS.NAVIER_UNIFORM` | e(P), h(L), nu(1), size([L, L]), q(P), at([L, L]), terms(count) | `rm_platesshells_navier_uniform` |
| `PLATESSHELLS.NAVIER_PATCH` | e(P), h(L), nu(1), size([L, L]), q(P), patch([L, L, L, L]), at([L, L]), terms(count) | `rm_platesshells_navier_patch` |
| `PLATESSHELLS.NAVIER_POINT` | e(P), h(L), nu(1), size([L, L]), p(F), load([L, L]), at([L, L]), terms(count) | `rm_platesshells_navier_point` |

`=PLATESSHELLS.VERSION()` returns the linked C library version as text in one
cell. It takes no arguments and has no units.

The series helpers `series_sum_aitken` and `series_sum_st` require a C term
callback and a context pointer. Worksheet cells cannot supply native function
pointers, so the XLL does not expose these helpers.

`a` is the outer radius of a circular or annular plate, `b` the inner radius,
`c` the radius of a central loaded disk, and `r` the evaluation radius. The
annular inner-load argument `p` is the total force on the inner circumference.
For rectangular plates, `size = [a, b]`, `at = [x, y]`, `load = [xi, eta]`, and
`patch = [xi, eta, u, v]` (centre and full side lengths). Navier uses coordinates
from the lower corner; Levy uses x in [0, a] and y in [-b/2, b/2].
For cylinder edge bending, `loads = [m0, q0]` (edge moment and shear per unit
length). For pressure shells, `a, b, r0, radius` are lengths; `phi` is the
meridional angle and `alpha` the cone angle. The C API guide gives each domain.

Array arguments accept a numeric range or array with exactly the stated number
of cells, in row-major order. A row or column range works for a two-value input.
Results are a single row, in the following order. Leave space to spill the row;
in older Excel versions select the output row and enter an array formula.

| Family | Result columns and units |
|---|---|
| Circular and annular plates | w(L), slope(rad), mr(M), mt(M), shear(F/L) |
| Navier and Levy plates | w(L), mx(M), my(M), mxy(M) |
| Pressure shells, domes and conical roof | n_meridian(F/L), n_hoop(F/L) |
| Cylinder edge | w(L), slope(rad), mx(M), qx(F/L) |

## Errors

`#NUM!` means invalid numeric input: for example a zero thickness, an invalid
edge enum, a fractional term count, or a value outside the function's domain.
It also covers numeric results outside the finite range. `#VALUE!` means an
array cannot be read as the required numeric cells, or a C error other than
invalid input occurred. Excel itself may reject an argument during coercion.
The XLL does not return the C error detail strings to worksheet cells.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interoperability
declarations for the public Excel C API: operand layout, type and error
numbers, and callback signatures. They are project text under
`MIT OR Apache-2.0`, the repository's licences. No Microsoft SDK file is in the
tree, fetched by the build, or copied into these declarations.
The public reference is recorded in `PROVENANCE.md` as interoperability facts
only: no reference text was read (`read: none`, locator missing). This guide
adds no external citation or claim of SDK code provenance.

Compile-time size checks pin a 64-bit pointer, a two-byte XCHAR, a 24-byte
union/type offset, and a 32-byte XLOPER12. The harness also checks the engine
function numbers. These checks constrain the supported Windows x64 layout;
they do not imply support for other Excel ABIs.

## Example

With lengths in metres and forces in newtons, the harness calls:

```text
PLATESSHELLS.CIRCULAR(2e11,0.02,0.3,1,1,1e4,0)
PLATESSHELLS.NAVIER_UNIFORM(2e11,0.02,0.3,{2,3},1000,{1,1.5},5)
PLATESSHELLS.SPHERICAL_DOME_WEIGHT(1000,10,0.5)
PLATESSHELLS.CIRCULAR(2e11,0,0.3,1,1,1e4,0)
```

The arrays here show their values; worksheet array-literal separators depend
on the Excel locale. The last call has invalid thickness. The harness prints
all columns in the result order above, with 12 significant digits (`%.12g`);
negative zero is preserved in this text representation.

<!-- expected output of the XLL harness example -->

```text
circular: 0.00106640625 -0 812.5 812.5 -0
navier: 0.000843870482783 326.454045116 202.048855282 -4.42565009287e-31
dome: -5325.99748366 -3449.82813524
invalid thickness: #NUM!
```

## Expanded plate loads

| Function | Inputs | Result fields |
|---|---|---|
| `PLATESSHELLS.ANNULAR_UNIFORM_EDGES` | `E,h,nu,edges,a,b,q,r` | w, slope, mr, mt, shear |
| `PLATESSHELLS.ANNULAR_RING` | `E,h,nu,edges,a,b,p,c,r` | w, slope, mr, mt, shear |
| `PLATESSHELLS.LEVY_EDGES_UNIFORM` | `E,h,nu,edges,size,q,at,terms` | w, mx, my, mxy |
| `PLATESSHELLS.LEVY_EDGES_HYDROSTATIC` | `E,h,nu,edges,size,q,at,terms` | w, mx, my, mxy |
| `PLATESSHELLS.LEVY_EDGES_POINT` | `E,h,nu,edges,size,p,load_at,at,terms` | w, mx, my, mxy |
| `PLATESSHELLS.CIRCULAR_OFFCENTRE` | `E,h,nu,edge,a,p,c,at,terms` | w, mr, mt, mrt |

### `annular_uniform_edges`

Call `=PLATESSHELLS.ANNULAR_UNIFORM_EDGES(E,h,nu,edges,a,b,q,r)`.

Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns Result5(w, slope, mr, mt, shear). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
The result spills across one row. Invalid numeric inputs give `#NUM!`;
wrong size, position or load range sizes give `#VALUE!`.
An invalid edge pair gives `#NUM!`; it must contain two valid integers.
Worksheet numbers use double precision; `_f32` exports have no separate worksheet name.

Example: `=PLATESSHELLS.ANNULAR_UNIFORM_EDGES(12,1,0.3,{1,3},1,0.2,1,0.5)` gives first cell
`0.0132129412` when formatted to ten digits after the decimal point.
The checked deflection is `annular_uniform_edges w=0.0132129412`.

### `annular_ring`

Call `=PLATESSHELLS.ANNULAR_RING(E,h,nu,edges,a,b,p,c,r)`.

Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns Result5(w, slope, mr, mt, shear). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
The result spills across one row. Invalid numeric inputs give `#NUM!`;
wrong size, position or load range sizes give `#VALUE!`.
An invalid edge pair gives `#NUM!`; it must contain two valid integers.
Worksheet numbers use double precision; `_f32` exports have no separate worksheet name.

Example: `=PLATESSHELLS.ANNULAR_RING(12,1,0.3,{1,3},1,0.2,1,0.6,0.5)` gives first cell
`0.0037226879` when formatted to ten digits after the decimal point.
The checked deflection is `annular_ring w=0.0037226879`.

### `levy_edges_uniform`

Call `=PLATESSHELLS.LEVY_EDGES_UNIFORM(E,h,nu,edges,size,q,at,terms)`.

The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns RectangularResult(w, mx, my, mxy). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
The result spills across one row. Invalid numeric inputs give `#NUM!`;
wrong size, position or load range sizes give `#VALUE!`.
An invalid edge pair gives `#NUM!`; it must contain two valid integers.
Worksheet numbers use double precision; `_f32` exports have no separate worksheet name.

Example: `=PLATESSHELLS.LEVY_EDGES_UNIFORM(12,1,0.3,{1,2},{2,3},1,{1,0},21)` gives first cell
`0.1271466928` when formatted to ten digits after the decimal point.
The checked deflection is `levy_edges_uniform w=0.1271466928`.

### `levy_edges_hydrostatic`

Call `=PLATESSHELLS.LEVY_EDGES_HYDROSTATIC(E,h,nu,edges,size,q,at,terms)`.

The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns RectangularResult(w, mx, my, mxy). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
The result spills across one row. Invalid numeric inputs give `#NUM!`;
wrong size, position or load range sizes give `#VALUE!`.
An invalid edge pair gives `#NUM!`; it must contain two valid integers.
Worksheet numbers use double precision; `_f32` exports have no separate worksheet name.

Example: `=PLATESSHELLS.LEVY_EDGES_HYDROSTATIC(12,1,0.3,{1,2},{2,3},{1,2},{1,0},21)` gives first cell
`0.2025362161` when formatted to ten digits after the decimal point.
The checked deflection is `levy_edges_hydrostatic w=0.2025362161`.

### `levy_edges_point`

Call `=PLATESSHELLS.LEVY_EDGES_POINT(E,h,nu,edges,size,p,load_at,at,terms)`.

The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns RectangularResult(w, mx, my, mxy). Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are InvalidInputError; malformed arrays raise ValueError or TypeError. Both ctypes and pyo3 provide the same names.
The result spills across one row. Invalid numeric inputs give `#NUM!`;
wrong size, position or load range sizes give `#VALUE!`.
An invalid edge pair gives `#NUM!`; it must contain two valid integers.
Worksheet numbers use double precision; `_f32` exports have no separate worksheet name.

Example: `=PLATESSHELLS.LEVY_EDGES_POINT(12,1,0.3,{1,2},{2,3},1,{1,0.3},{1,0},21)` gives first cell
`0.0529118730` when formatted to ten digits after the decimal point.
The checked deflection is `levy_edges_point w=0.0529118730`.

### `circular_offcentre`

Call `=PLATESSHELLS.CIRCULAR_OFFCENTRE(E,h,nu,edge,a,p,c,at,terms)`.

`edge` is 0 (simply supported) or 1 (clamped). The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order. `at` is a range of two cells.

The result is four numbers: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite. The result spills across one row. Invalid numeric inputs give `#NUM!`; a wrong size of `at` gives `#VALUE!`. Worksheet numbers use double precision.

Example: `=PLATESSHELLS.CIRCULAR_OFFCENTRE(12,1,0.3,1,1,1,0.5,{0.5,1},60)` gives first cell
`0.0050336094` when formatted to ten digits after the decimal point.

## Uncertainty

This section is for a measured input that has a standard deviation. Existing formulas do not change:
the name, the arguments and the result of each function above stay the same.

A function with the suffix `_U` takes the same inputs in the same order. After them come one standard
deviation for each input, in the same order. The input `edge` is a choice, not a measurement, so it has
no standard deviation. An empty standard deviation cell counts as 0, which means an exact input. A
standard deviation has the unit of its input.

The same name cannot work, because a cell holds one number. This is why the uncertain call has its own
name. The result is a table with one row for each output and three columns: the value, the standard
deviation, and a note. The value is the same number as the plain call gives. The note is empty, or it is
the text `near_limit: ` and the name of the input, when a value plus or minus 2 standard deviations
leaves the range of that input (the result is still valid). When one output cannot be given with a
correct standard deviation, its first two cells show `#N/A` and its note cell tells why. A refused call
(for example a negative standard deviation) shows `#NUM!`; the XLL cannot show the reason text in the
cell, so check the inputs.

The plain formula and the `_U` formula for a sphere, side by side:

```text
PLATESSHELLS.SPHERE_PRESSURE(1000,10)
PLATESSHELLS.SPHERE_PRESSURE_U(1000,10,20,0.1)
```

The first gives one row of two numbers, 5000 and 5000. The second gives two rows, each with the value
5000, the standard deviation 111.803398875 and an empty note.

Functions with a `_U` form: `PLATESSHELLS.CIRCULAR_U`, `PLATESSHELLS.ANNULAR_U`,
`PLATESSHELLS.ANNULAR_INNER_LOAD_U`, `PLATESSHELLS.CIRCULAR_LOAD_U`, `PLATESSHELLS.CIRCULAR_PATCH_U`,
`PLATESSHELLS.SPHERICAL_DOME_WEIGHT_U`, `PLATESSHELLS.SPHERICAL_DOME_SNOW_U`,
`PLATESSHELLS.CONICAL_ROOF_WEIGHT_U`, `PLATESSHELLS.SPHERE_PRESSURE_U`,
`PLATESSHELLS.CYLINDER_PRESSURE_U`, `PLATESSHELLS.CONE_PRESSURE_U`,
`PLATESSHELLS.ELLIPSOID_PRESSURE_U` and `PLATESSHELLS.TORUS_PRESSURE_U`. The other functions of this
guide have no `_U` form yet.

## Technical notes

### Build

Run from the repository root on a host with mingw-w64, the Rust
`x86_64-pc-windows-gnu` target, Wine, and all other gate prerequisites installed:

```sh
nice -n 10 tools/gate.sh
```

The gate requires tools and targets; a missing prerequisite is an error.
It uses Cargo offline with the lockfile and two build jobs. The XLL steps build
the release C static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-plates-shells-capi
```

The gate obtains the Rust native system link libraries with
`cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu
-p ricemath-plates-shells-capi --crate-type staticlib -- --print native-static-libs`.
It links `excel-xll/src/xll.c` with that static archive using
`x86_64-w64-mingw32-gcc -shared -static-libgcc` and the flags below.
The output is **`target/xll/ricemath_platesshells.xll`**.
There is no signing step or certificate placeholder in the build.
A successful complete gate ends with `GATE GREEN`.

### Lint and tests

The XLL compiler flags in the gate are:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion
-Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src
```

The links use `-static-libgcc`, so a separate `libgcc_s_seh-1.dll` is not needed.
The gate runs clang-tidy using `excel-xll/.clang-tidy` with the Windows GNU
target and mingw include directory. It runs cppcheck with `--platform=win64`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1`,
`--inline-suppr`, and `--std=c11`. Both check the XLL source, harness and
separate `excel-xll/tests/replay.c` and `excel-xll/tests/docs.c` units.

A lint exception has the form `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`, on the smallest affected item, and is
counted in `tools/lint/baseline.txt`. The XLL sources have no exception. The
replay and the document check are compiled separately from the harness.

The gate builds `target/xll/harness.exe`, exports an Excel callback stub from
it, and loads the XLL through the Windows loader under Wine. It verifies
registration, argument errors, and numeric bits against direct C calls. The
native fixture-results producer feeds replay; f32 rows and rows with enum or
count integers above 2^53 are skipped by the exact replay rule, tested in
`test_replay_parser`. The document check prints the example below through three
exported UDFs and a numeric error, verifies every registered name appears once
in the function table, and compares the marked example block line by line.
A mismatch reports the first differing document line, expected text and found
text. A missing document, missing marker, or incomplete block fails the check.

Wine uses the private prefix `target/xll/wine` with `WINEDEBUG=-all` and
`WINEDLLOVERRIDES="mscoree,mshtml="` to disable those optional DLLs.
The gate sets runtime and temporary directories under `target/xll`.
From the repository root, after building and producing the fixture stream,
the harness command is:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  XDG_RUNTIME_DIR="$PWD/target/xll/runtime" \
  TMPDIR="$PWD/target/xll/tmp" TMP="$PWD/target/xll/tmp" TEMP="$PWD/target/xll/tmp" \
  wine target/xll/harness.exe target/xll/ricemath_platesshells.xll \
  target/xll/fixture_results.tsv tests/fixtures
```
