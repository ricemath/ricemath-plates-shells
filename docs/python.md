# Python package

## Status

The package `pyrmathplatesshells` in `python/` is built with maturin as platform wheels
(`pyrmathplatesshells-0.1.2-cp311-abi3-<platform>.whl`, CPython 3.11 and later). The wheel uses the
compiled pyo3 module `pyrmathplatesshells._native_pyo3`: when it imports, the package raises its error
classes. The wheel also holds the ctypes layer and the C library of `capi/` in
`pyrmathplatesshells/_lib/`. The workflow `.github/workflows/wheels.yml` builds the wheels with
maturin-action for Linux (x86_64, aarch64; manylinux), macOS (x86_64, arm64) and Windows (AMD64)
and keeps them as an artifact. On a `py-v*` tag the same workflow publishes them to PyPI. The package
also runs from the repository with the ctypes layer only.

## Install

```sh
pip install pyrmathplatesshells
```

```python
import pyrmathplatesshells
```

The package needs Python 3.11 or later. The wheels are for Linux (x86_64, aarch64), macOS (x86_64,
arm64) and Windows (AMD64). A wheel has no runtime dependency.

To build a wheel from the repository (needs cargo and maturin), first copy the C library into the
package, then run maturin in `python/` (`python/pyproject.toml` sets `bindings = "pyo3"`,
`module-name = "pyrmathplatesshells._native_pyo3"` and the abi3 feature):

```sh
cargo build --release --locked -p ricemath-plates-shells-capi
mkdir -p python/pyrmathplatesshells/_lib
cp target/release/libricemath_plates_shells_capi.so python/pyrmathplatesshells/_lib/
(cd python && maturin build --release --locked --out ../target/wheels)
```

`tools/gate.sh` does these steps, installs the wheel in a fresh virtual environment, checks that
`pyrmathplatesshells._native_pyo3` is the module in use and replays the fixtures through it.

## Call overhead: ctypes vs pyo3

Both layers call the same Rust code and give equal bits. They differ only in the cost of one call
from Python. The ctypes layer converts each argument and the result with `ctypes` at run time; the
pyo3 module does the same work in compiled code, so its overhead per call is expected to be lower.
To measure it on a host, install the wheel and compare one call of each layer with `timeit`:

```sh
python -m timeit -s "import pyrmathplatesshells as p; from pyrmathplatesshells import _functions as f" \
  -s "a = dict(plate=p.Plate(200e9, 0.01, 0.3), edge=p.Edge.Clamped, a=1.0, q=1e4, r=0.5)" \
  "f.FUNCTIONS['circular_uniform'](**a)"
python -m timeit -s "import pyrmathplatesshells as p; from pyrmathplatesshells import _native_pyo3 as n" \
  -s "a = dict(plate=p.Plate(200e9, 0.01, 0.3), edge=p.Edge.Clamped, a=1.0, q=1e4, r=0.5)" \
  "n.circular_uniform(**a)"
```

The numbers depend on the host. For small inputs the call overhead is most of the time.

## Why ctypes

The package uses `ctypes` of the standard library. It has no dependency, needs no compiler at install
time and calls the 41 exports of the C library (see [c-api.md](c-api.md)) through their prototypes.

## Setup

Build the C library, then put `python/` on the import path:

```sh
cargo build --release -p ricemath-plates-shells-capi
PYTHONPATH=python python3 python/examples/example.py
```

The package loads the first library it finds, in this order: the full path in
`RICEMATH_PLATES_SHELLS_LIB`, then `_lib/libricemath_plates_shells_capi.so` next to `_native.py` (an
installed wheel), then `target/release/libricemath_plates_shells_capi.so` of the repository (the
`.dylib` or `.dll` name on other systems). If `RICEMATH_PLATES_SHELLS_LIB` is set, only that file is
used. If no file exists, the import raises `LibraryNotFoundError`, whose message names all three.

## API

Each function has the parameter names of the Rust function and returns a frozen dataclass. The `_f32`
function passes `float` to the C library; the result is still a Python `float`. `Plate(e, h, nu)` is the
plate argument. `Edge` is `Edge.SimplySupported` (0) or `Edge.Clamped` (1). Pairs (`size`, `at`, `load`,
`loads`) are tuples of two floats; `patch` is a tuple of four. `terms` is an `int`.

| Python function | C function | Result type |
|---|---|---|
| `circular_uniform` | `rm_platesshells_circular_uniform` | `Result5` |
| `circular_uniform_f32` | `rm_platesshells_circular_uniform_f32` | `Result5` |
| `annular_uniform` | `rm_platesshells_annular_uniform` | `Result5` |
| `annular_uniform_f32` | `rm_platesshells_annular_uniform_f32` | `Result5` |
| `annular_inner_load` | `rm_platesshells_annular_inner_load` | `Result5` |
| `annular_inner_load_f32` | `rm_platesshells_annular_inner_load_f32` | `Result5` |
| `circular_point` | `rm_platesshells_circular_point` | `Result5` |
| `circular_point_f32` | `rm_platesshells_circular_point_f32` | `Result5` |
| `circular_patch` | `rm_platesshells_circular_patch` | `Result5` |
| `circular_patch_f32` | `rm_platesshells_circular_patch_f32` | `Result5` |
| `cylinder_edge` | `rm_platesshells_cylinder_edge` | `Result4` |
| `cylinder_edge_f32` | `rm_platesshells_cylinder_edge_f32` | `Result4` |
| `spherical_dome_weight` | `rm_platesshells_spherical_dome_weight` | `Result2` |
| `spherical_dome_weight_f32` | `rm_platesshells_spherical_dome_weight_f32` | `Result2` |
| `spherical_dome_snow` | `rm_platesshells_spherical_dome_snow` | `Result2` |
| `spherical_dome_snow_f32` | `rm_platesshells_spherical_dome_snow_f32` | `Result2` |
| `conical_roof_weight` | `rm_platesshells_conical_roof_weight` | `Result2` |
| `conical_roof_weight_f32` | `rm_platesshells_conical_roof_weight_f32` | `Result2` |
| `levy_simply_supported` | `rm_platesshells_levy_simply_supported` | `RectangularResult` |
| `levy_simply_supported_f32` | `rm_platesshells_levy_simply_supported_f32` | `RectangularResult` |
| `levy_clamped` | `rm_platesshells_levy_clamped` | `RectangularResult` |
| `levy_clamped_f32` | `rm_platesshells_levy_clamped_f32` | `RectangularResult` |
| `sphere_pressure` | `rm_platesshells_sphere_pressure` | `Result2` |
| `sphere_pressure_f32` | `rm_platesshells_sphere_pressure_f32` | `Result2` |
| `cylinder_pressure` | `rm_platesshells_cylinder_pressure` | `Result2` |
| `cylinder_pressure_f32` | `rm_platesshells_cylinder_pressure_f32` | `Result2` |
| `cone_pressure` | `rm_platesshells_cone_pressure` | `Result2` |
| `cone_pressure_f32` | `rm_platesshells_cone_pressure_f32` | `Result2` |
| `ellipsoid_pressure` | `rm_platesshells_ellipsoid_pressure` | `Result2` |
| `ellipsoid_pressure_f32` | `rm_platesshells_ellipsoid_pressure_f32` | `Result2` |
| `torus_pressure` | `rm_platesshells_torus_pressure` | `Result2` |
| `torus_pressure_f32` | `rm_platesshells_torus_pressure_f32` | `Result2` |
| `navier_uniform` | `rm_platesshells_navier_uniform` | `RectangularResult` |
| `navier_uniform_f32` | `rm_platesshells_navier_uniform_f32` | `RectangularResult` |
| `navier_patch` | `rm_platesshells_navier_patch` | `RectangularResult` |
| `navier_patch_f32` | `rm_platesshells_navier_patch_f32` | `RectangularResult` |
| `navier_point` | `rm_platesshells_navier_point` | `RectangularResult` |
| `navier_point_f32` | `rm_platesshells_navier_point_f32` | `RectangularResult` |

Types and names that are not functions:

| Name | Meaning |
|---|---|
| `Plate` | `e`, `h`, `nu` |
| `Result5` | `w`, `slope`, `mr`, `mt`, `shear` |
| `Result4` | `w`, `slope`, `mx`, `qx` |
| `Result2` | `n_meridian`, `n_hoop` |
| `RectangularResult` | `w`, `mx`, `my`, `mxy` |
| `Edge` | edge code enumeration |
| `NearLimitWarning` | warning (a `UserWarning`) when an uncertain input is within 2 standard deviations of its limit; it names the input |
| `LibraryNotFoundError` | the C library file was not found (an `OSError`) |
| `PlatesShellsError` | base class of the errors below |
| `InvalidInputError` | the core refused an input (also a `ValueError`) |
| `NullPointerError` | a required pointer was null (also a `ValueError`) |
| `PanicError` | the library caught a panic (also an `ArithmeticError`) |
| `UnknownError` | unknown failure (also an `ArithmeticError`) |

Every error has `status` (the C code), `kind`, `kind_name`, `name` (the argument), `reason`, `position`
(argument index or `None`) and the optional `expected`, `found`, `index`, `expected_value` and
`found_value` (each `None` when not set). The fields are copied when the error is made.

## Threads

Calls may come from many threads. The C library has no state, each call makes its own detail struct and
result, and `ctypes` releases the interpreter lock during the C call. `python/tests/test_threads.py`
runs every fixture row 4 times in 8 threads and compares with the serial run.

## Equal bits

The package returns the bits of the C library, which returns those of the Rust core. The gate replays
every fixture row (`python/tests/test_replay.py`) and compares values bit for bit and errors by class,
`status` and `name`.

## Example

[example.py](../python/examples/example.py) prints the lines of the C example. `test_example.py` runs it
and compares its output with this block, and this block with the block of [c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->

```text
circular: w=0.0005078125 mr=203.125
navier: w=0.00211242394506621 mx=478.911379731952
dome: meridian=-5325.99748366425 hoop=-3449.82813523948
sphere_f32: meridian=100000 hoop=100000
error: code=513 kind=1 name=invalid_input position=1 field=radius reason=must be finite and greater than 0
```

## Expanded plate loads

Expanded API names (both Python backends): `AnnularEdge`, `LevyEdge`, `OffcentreResult`.

| Double | Float |
|---|---|
| `annular_uniform_edges` | `annular_uniform_edges_f32` |
| `annular_ring` | `annular_ring_f32` |
| `levy_edges_uniform` | `levy_edges_uniform_f32` |
| `levy_edges_hydrostatic` | `levy_edges_hydrostatic_f32` |
| `levy_edges_point` | `levy_edges_point_f32` |
| `circular_offcentre` | `circular_offcentre_f32` |


### `annular_uniform_edges`

Call `annular_uniform_edges(plate, edges, a, b, q, r)`. Add `_f32` for single precision. Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `Result5(w, slope, mr, mt, shear)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `annular_uniform_edges(p, [1,3], 1, .2, 1, .5).w` prints `0.0132129412` with `:.10f`.

### `annular_ring`

Call `annular_ring(plate, edges, a, b, p, c, r)`. Add `_f32` for single precision. Edges are inner then outer: 0 supported, 1 clamped, 2 guided, 3 free. At least one edge must restrain displacement. Radii require a > b > 0, b <= r <= a, and b <= c <= a. p is total ring force; ring shear is the outer-side limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `Result5(w, slope, mr, mt, shear)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `annular_ring(p, [1,3], 1, .2, 1, .6, .5).w` prints `0.0037226879` with `:.10f`.

### `levy_edges_uniform`

Call `levy_edges_uniform(plate, edges, size, q, at, terms)`. Add `_f32` for single precision. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_uniform(p, [1,2], [2,3], 1, [1,0], 21).w` prints `0.1271466928` with `:.10f`.

### `levy_edges_hydrostatic`

Call `levy_edges_hydrostatic(plate, edges, size, q, at, terms)`. Add `_f32` for single precision. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_hydrostatic(p, [1,2], [2,3], [1,2], [1,0], 21).w` prints `0.2025362161` with `:.10f`.

### `levy_edges_point`

Call `levy_edges_point(plate, edges, size, p, load_at, at, terms)`. Add `_f32` for single precision. The x edges are simply supported. Edges are lower then upper: 0 supported, 1 clamped, 2 free. size is [a,b], at is [x,y], with 0 <= x <= a and -b/2 <= y <= b/2. Hydrostatic q is [q_lo,q_hi]. The point force position load_at must be inside the plate. terms specifies the positive partial-sum limit.

Use one consistent unit system. E is force/area, h and coordinates are lengths, nu is dimensionless. q is force/area and p is force. Results are deflection (length), moments (moment per length), and for annular loads slope (dimensionless) and shear (force per length). Returns `RectangularResult(w, mx, my, mxy)`. Invalid material, geometry, edge codes, nonfinite loads or results raise an input error. Both array arguments and edge pairs require their stated lengths. Errors are `InvalidInputError`; malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `levy_edges_point(p, [1,2], [2,3], 1, [1,.3], [1,0], 21).w` prints `0.0529118730` with `:.10f`.

### `circular_offcentre`

Call `circular_offcentre(plate, edge, a, p, c, at, terms)`. Add `_f32` for single precision. `edge` is `Edge.SimplySupported` or `Edge.Clamped`. The edge is simply supported or clamped. `a` is the plate radius (length, finite, more than 0). `p` is the force (finite). `c` is the radius of the force circle: 0 or more and less than `a`. `at` is `[r, theta]`: `r` is more than 0 and at most `a`, `theta` is in radians from the load line, and the point must not be the load point. `terms` is the last harmonic of the sum: 1 or more (use more when `r` is near `c`). The checks run in this order.

Returns `OffcentreResult(w, mr, mt, mrt)`: deflection `w` (length), radial moment `mr`, tangential moment `mt` and twisting moment `mrt` (moment per length). With `c = 0` the values are those of `circular_point`. It fails when a value is not finite, `c` or `r` is out of range, the point is the load point, `terms` is 0, or the result is not finite. The Python error is `InvalidInputError` (a `ValueError`); malformed arrays raise `ValueError` or `TypeError`. Both ctypes and pyo3 provide the same names.

Example: `circular_offcentre(Plate(12, 1, .3), Edge.Clamped, 1, 1, .5, (.5, 1), 60).w` prints `0.0050336094` with `:.10f`.

