# PLAN: ricemath-plates-shells

Status 2026-12-03: all rows of release 0.1 are done; the owner publishes (see
`docs/release-checklist-0.1.md`). Nothing is published yet.

Status 2026-12-01 (seed): repository seeded (shared API `Float`, `Error`, `Plate`, `Edge`; the solid circular
plate under a uniform load `circular_uniform`; the oracle and fixtures of every planned item; stubs and
specs; gate with lint standard v1). The rows below are drafted for the SkyBuild project of this
repository; a row key is written here by its tail (the service adds the project prefix `PLATES-`).
Nothing is published. Plan source: the owner's `ricemathplan` directory
(domains/struct-structural-architectural.md row STRUCT-5).

## Why this crate is still worth it (overlap check)

1. The plan row names no Rust overlap and rates the risk low; the shelf table lists no plate or shell
   library in Rust or Python (the Python packages there are sections, frames and design codes).
2. `no_std`, `f32` and no allocation: the closed forms and the partial sums run on a microcontroller
   (pressure sensors with a plate diaphragm, tank monitors), and in WebAssembly calculator pages later.
3. Every value is checked against two independent mpmath routes at 60 digits, with committed fixtures
   that any port (C, Python, WebAssembly) can replay; the bounds are measured, not guessed.
4. Provenance is clean: written from the mathematics (Kirchhoff plate theory, membrane theory), no code of
   another program read, no design code content (owner decision D13).
5. The series take the number of terms from the caller and the fixtures hold the same partial sums, so a
   result is exact up to rounding for every `terms`: no hidden truncation rule.

## Scope of release 0.1

Kirchhoff thin plates and thin shells of revolution, linear elastic, isotropic, small deflections, for
`f32` and `f64`:

- `Plate` (E, h, nu and the flexural rigidity D) and `Edge` (simply supported, clamped) (seed).
- Solid circular plate: `circular_uniform` (seed), `circular_point`, `circular_patch` (central disk).
- Annular plate, free inner edge: `annular_uniform`, `annular_inner_load` (line load on the inner edge).
- Rectangular plate, all edges simply supported, Navier double series: `navier_uniform`,
  `navier_patch`, `navier_point`.
- Rectangular plate, two edges simply supported, Levy single series, uniform load: `levy_simply_supported`,
  `levy_clamped` (the other two edges).
- Membrane forces under internal pressure: `sphere_pressure`, `cylinder_pressure`, `cone_pressure`,
  `ellipsoid_pressure`, `torus_pressure`.
- Membrane forces of domes: `spherical_dome_weight`, `spherical_dome_snow`, `conical_roof_weight`.
- Bending of a long cylinder under edge loads: `cylinder_edge`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until
the owner publishes; dependency `libm` only, no dev-dependency. The crate is unit-neutral (one consistent
unit system; radians).

Adjustments to the plan row STRUCT-5 (2026-12-01). The owner can change each one:

1. The book of Timoshenko and Woinowsky-Krieger was not read (`read: none`). Every formula is written from
   the mathematics and checked by two independent mpmath routes (the closed forms of the stubs were
   derived in the seed session and each one agrees with its route S to 1e-28 of its scale or better).
2. The series functions take `terms` from the caller and give the partial sum; there is no automatic
   convergence rule in 0.1 (the moments of the Navier series converge slowly; the Levy series is the fast
   one). A convergence helper is later.
3. Levy series: uniform load only, the two other edges both simply supported or both clamped. Free edges,
   mixed edges, hydrostatic loads and the Levy form of a point load are later.
4. Circular plates: central (axisymmetric) loads only. Annular uniform pressure and ring force
   with independently supported, clamped, guided or free edges are implemented in `annular_edges`;
   at least one edge must restrain deflection. Non-central circular loads remain later.
5. Shells: membrane theory for pressure, weight and snow, and the edge bending of a long cylinder (the
   classic decaying solution). General shell bending, buckling of plates and shells (that is STRUCT-4,
   `ricemath-stability`), vibration of plates, orthotropic plates and large deflections are later or
   other crates.
6. Pure mechanics only (owner decision D13): no factor, clause, table or limit of a design code.

## Design points

| Point | Rule |
|---|---|
| D1 | `Float` (`src/float.rs`): a sealed trait for `f32` and `f64` with the constants and the `libm` functions the crate needs (sqrt, ln, ln_1p, exp, exp_m1, sin, cos, hypot) and the provided method `ln_ratio` (`ln(x / y)` by `ln_1p` when `x / y` is in `[1/2, 2]`). |
| D2 | `Plate<T>` (`src/plate.rs`, `#[non_exhaustive]`, public fields `e`, `h`, `nu`, `d`): `Plate::new(e, h, nu)` checks `e`, `h` finite and > 0, `nu` in `(-1, 0.5]`, and computes `D = ((e h) h) h / (12 ((1 - nu)(1 + nu)))`. `Edge` is `SimplySupported` or `Clamped`. |
| D3 | `Error` (`src/error.rs`, `#[non_exhaustive]`): `InvalidInput { name, reason }`. Inputs are checked first, in the order of the arguments; helpers `crate::error::{invalid, check_finite, check_positive, check_range}`. |
| D4 | Signs: `w` positive in the direction of a positive load; `Mr = -D (w'' + nu w' / r)`, `Mt = -D (w' / r + nu w'')`, `Qr` from statics; rectangular plates `Mx = -D (w_xx + nu w_yy)`, `My = -D (w_yy + nu w_xx)`, `Mxy = -D (1 - nu) w_xy`; shells: tension positive, pressure positive outward. |
| D5 | Axisymmetric results are `[w, slope, mr, mt, qr]`; rectangular plates `[w, mx, my, mxy]`; membranes `[n_meridian, n_hoop]`; the cylinder `[w, slope, mx, qx]`. Points are `[x, y]` arrays, sizes `[a, b]`. |
| D6 | Stable forms: `a^2 - r^2` as `(a - r)(a + r)` (scaled by `a^2` where the form is in `rho`); `ln(r / a)` by `ln_ratio`; the Levy terms with exponential ratios (no `cosh` overflow); the dome weight with `1 + cos(phi) = 2 cos^2(phi / 2)`; the ellipsoid hoop force with `b^2 - (a - b)(a + b) sin^2(phi)`. |
| D7 | Each stub module doc states the exact operation order (the fixture bounds were measured with it). |
| D8 | Series: the caller gives `terms`; the result is the partial sum of the stated terms, in the stated order. |
| D9 | Accuracy. Each fixture row holds its bound `|y - o| <= k * eps * scale` (eps of the type). `scale` is the sum of the absolute values of the terms of the stated form (for a series, with every sine and cosine set to 1: a float sine of `pi m x / a` has an error of about `m eps` also where the exact value is 0). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16. |

One public module per row, declared in the seed. A stub holds only its doc (row, signatures, method). Only
the seed items are re-exported at the crate root now; the report row adds the other re-exports, so no
function row edits `src/lib.rs`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites its book with
`read: none` and no locator. No code of another program was read or copied (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath at 60 digits of the stated closed form or partial sum, with the inputs rounded to the type | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: axisymmetric plates by the biharmonic general solution (basis 1, rho^2, ln rho, rho^2 ln rho and the particular solution) with the constants from `mpmath.lu_solve` of the edge and continuity conditions and every derivative by `mpmath.diff`; Levy terms with `A`, `B` from `mpmath.lu_solve` and `mpmath.diff`; the Navier sum in the other order at 80 digits with `sinpi`/`cospi`; membranes and domes by the cap equilibrium (`mpmath.quad` of the load resultant) and the Laplace equation with the radius `r1` from `mpmath.diff`; the cylinder by the decaying basis with `mpmath.lu_solve` and `mpmath.diff`. The generator stops when O and S differ (largest difference 5.6e-50 of the scale over 8452 values) | the generator only |
| X | numpy float64 of the Navier partial sum (vectorized), a coarse check. No package on this machine computes plate or shell values (fluids, ht, gsw, acoustics, miepython and scipy have none), so the other functions have no route X | the `x` column |
| P | Properties in the test files: limits (patch with `c = a` is the uniform load; a small hole approaches the solid plate; the ellipsoid with `a = b` is the sphere), statics (shear and cap equilibrium), edge conditions, symmetry, Navier against Levy with many terms | the test files |

Hard cases in the fixtures: `r` next to the edge (`1 - 2^-20`, where `1 - rho^2` cancels), `r = 1e-6 a`
(point load), very small and large plates (`a = 1e-3`, `a = 40`) and negative loads, `nu = 0`, `0.3`,
`0.49`; annular `b / a` = 0.01 and 0.99 (a thin ring, a 2 by 2 system near singular); Navier with
`terms` 1, 6, 25 at points on an edge and at the centre (values that are 0 by symmetry); Levy with
`terms` 401 and `b / a` = 4 (`cosh(2500)` overflows f64) and `b / a` = 1/6; the ellipsoid with
`a = sqrt(2) b` (the hoop force passes 0); the torus with `r0` just above `a`; the dome at
`phi = 3.1415`; the cylinder with `beta x` up to 40.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
items are set from a float mirror of the method stated in the stub doc, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (case, index), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `Plate`, `Edge`, `circular_uniform`, oracle, fixtures, stubs, specs, gate | - |
| CIRCULAR-POINT-AND-PATCH | `circular_load`: `circular_point`, `circular_patch` | - |
| ANNULAR-PLATES | `annular`: `annular_uniform`, `annular_inner_load` | - |
| NAVIER-SERIES | `navier`: 3 items | - |
| LEVY-SERIES | `levy`: `levy_simply_supported`, `levy_clamped` | - |
| MEMBRANE-PRESSURE | `membrane`: 5 items | - |
| DOME-LOADS | `dome`: 3 items | - |
| CYLINDER-EDGE-BENDING | `cylinder_edge`: `cylinder_edge` | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| C-LIBRARY-1 to -7 | C library (41 exports), header, error details, replay and thread tests, C API document and checked example | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module, private JavaScript wrapper, types check, fixture replay and checked Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | ctypes package over the C library, fixture replay, thread test, `docs/python.md` and checked example | C-LIBRARY-1 to -7 |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |

Each function row edits only its own module file and spec file and creates its own test file (disjoint
file sets), so the seven rows without a dependency run in parallel without conflicts. The shared files
(`src/lib.rs`, `tools/gate.sh`, `Cargo.toml`, `README.md`, `CHANGELOG.md`, `PLAN.md`) are edited only by the
report row and the release row.

## Later (not 0.1)

A convergence rule for the series; Levy series with a line load (free and mixed edges, hydrostatic and
point loads are built: `src/levy_edges.rs`);
rectangular plates with clamped edges on all sides (superposition series); circular plates under
non-central and ring loads; plates on an elastic foundation;
orthotropic plates; vibration and buckling of plates (buckling: `ricemath-stability`, STRUCT-4); large
deflections; shell bending other than the long cylinder (spherical shell edge loads, short cylinders,
junctions); units; the Python package; calculator pages; C ABI and WebAssembly; the platform matrix.

## Not measured or not done in the seed

- The fixtures of the stub items were checked against a float mirror of each stated method (numpy), not
  against Rust code of the rows: no throwaway Rust implementation of the stubs was written in the seed
  session.
- The float mirror uses the C library of the host for `exp`, `log`, `sin`, `cos` and `sqrt`, the crate
  uses `libm`; the factor 4 covers the difference.
- Route X exists for the Navier series only (numpy float64 of the same partial sum, not independent of
  the method); the other functions have routes O, S and P only (no independent package on this machine).
- Route S of the Levy series runs for `terms <= 41` and the f64 file only (time); route S of the Navier
  series runs for the f64 file only.
- No comparison with the tables of Timoshenko and Woinowsky-Krieger (book not read, not on this machine).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
