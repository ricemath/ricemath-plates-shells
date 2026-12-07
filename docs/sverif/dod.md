SVERIF definitions of done, written from the inputs only, 2026-12-06, base 1687fde

## Input limits

Read: PLAN.md ("Scope of release 0.1", design points D1 to D9, "Later (not 0.1)"), AGENTS.md, PROVENANCE.md,
the 9 files of spec/, the `pub use` lines of src/lib.rs, `pub fn` lines of src/, the C header, the type file
of wasm/js, the `func` lines of go/, the file names of python/. Not read: function bodies, tests/, tools/oracle/,
binding tests. Not run: any test.
SKIPPED: the upstream source (Timoshenko and Woinowsky-Krieger, book, not on the machine; all specs have
`read: none`, locator "missing"). No upstream function list exists, so D1.7 uses PLAN.md and the spec items only.
SKIPPED: mpmath and numpy were not run here; SVERIF-2 draws the fresh points (route O: mpmath at stated precision).
Route X exists only for the Navier functions (numpy float64); other functions have no route X.
The wasm Rust crate (wasm/src/lib.rs) holds inline tests; only the JS type file was read for names.
Tolerance: the bound of a spec is `k * eps * scale` (PLAN.md D9: k a power of two, at least 16); "spec bound" below.
Check forms: CMD (a command and its output), PT (a fresh oracle point), PROP (a property on drawn points), READ (a read).

## D1 Scope complete

| Id | Statement | Input | Check |
|---|---|---|---|
| D1.1 | The 19 scope functions exist and are re-exported at the crate root: circular_uniform, circular_point, circular_patch, annular_uniform, annular_inner_load, navier_uniform, navier_patch, navier_point, levy_simply_supported, levy_clamped, sphere_pressure, cylinder_pressure, cone_pressure, ellipsoid_pressure, torus_pressure, spherical_dome_weight, spherical_dome_snow, conical_roof_weight, cylinder_edge, plus Plate, Edge, Error, Float | PLAN.md lines 26-41; src/lib.rs `pub use` | CMD: `grep -n 'pub use' src/lib.rs` names each one |
| D1.2 | Each function has the spec signature (argument order, names, types, return array length) | spec/*.yaml `signatures` | CMD: compare `grep -n 'pub fn' src/*.rs` with the spec text |
| D1.3 | Each function is generic over `T: Float` and works for f32 and f64 | spec `types: [f32, f64]` | CMD: call each with f32 and f64 in a new scratch example; it compiles |
| D1.4 | `Plate<T>` has public fields e, h, nu, d, is `non_exhaustive`, and has `Plate::new(e, h, nu)`; `Edge` has SimplySupported and Clamped and is `non_exhaustive` | spec/plate.yaml; PLAN.md D2 | READ of `pub struct`, `pub enum` lines |
| D1.5 | `Error` is `non_exhaustive` with variant `InvalidInput { name, reason }` | PLAN.md D3 | READ of src/error.rs `pub enum` |
| D1.6 | `VERSION` constant exists and equals the Cargo.toml version | src/lib.rs `pub const` | CMD: print VERSION and compare to Cargo.toml |
| D1.7 | Items named in PLAN.md "Later (not 0.1)" are absent or documented as later: convergence rule, free and mixed Levy edges, hydrostatic and line loads, all-clamped rectangular plate, ring loads, elastic foundation, orthotropic, vibration, buckling, large deflection, other shell bending | PLAN.md "Later" and adjustment 2-5 | CMD: `grep -n 'pub fn' src/*.rs` lists no such function without a doc line saying so |
| D1.8 | No public function of the upstream book module is in neither list: the upstream list was not available, so a book topic found by SVERIF-2 outside both lists is reported as a gap | spec citations; SKIPPED upstream | READ: list book topics from the spec summaries and PLAN.md only |
| D1.9 | No `todo!`, `unimplemented!`, `unreachable!` stub or "not implemented" error in src/, capi/src, wasm/src | AGENTS.md 3.4 | CMD: `grep -rn 'todo!\|unimplemented!' src capi/src wasm/src` is empty |
| D1.10 | Every spec has `status: implemented`, none `planned` | AGENTS.md 3.3 | CMD: `grep -L 'status: implemented' spec/*.yaml` is empty; `python3 tools/check_specs.py` exits 0 |
| D1.11 | Each spec `items` list equals the public functions of its module | spec `items` | CMD: compare lists with `grep -n 'pub fn' src/<module>.rs` |
| D1.12 | The crate has only `libm` as dependency, no dev-dependency, no `unsafe` (`forbid(unsafe_code)`), no allocation in src/ | AGENTS.md 1.4, 3.4; PLAN.md owner rules | CMD: `cargo tree` and `grep -rn unsafe src` |
| D1.13 | The crate builds `no_std` (default feature `std` off) | PLAN.md owner rules | CMD: `cargo build --no-default-features` exits 0 |
| D1.14 | Results have the stated layout: axisymmetric [w, slope, mr, mt, qr]; rectangular [w, mx, my, mxy]; membranes [n_meridian, n_hoop]; cylinder [w, slope, mx, qx] | PLAN.md D5 | PT: the value order matches the oracle columns at one point per function |

## D2 Formula correct

SVERIF-2 draws at least 3 fresh points per function (not in tests/fixtures/), each for f64 and f32, with route O
(mpmath, 60 digits, inputs rounded to the type). Navier functions also use route X. Pass: every value within the spec bound.

| Id | Statement | Input | Check |
|---|---|---|---|
| D2.1 | `Plate::new` gives D = E h^3 / (12 (1 - nu^2)) | spec/plate.yaml formula | PT: 3 points, nu in {0, 0.3, 0.49} |
| D2.2 | `circular_uniform`, both edges, all 5 values, equals the closed form of its spec | spec/circular.yaml formula | PT |
| D2.3 | `circular_point` equals the spec form for clamped and simply supported edges | spec/circular_load.yaml | PT |
| D2.4 | `circular_patch` equals the spec form inside and outside the disk (r < c and r > c) | spec/circular_load.yaml | PT |
| D2.5 | `annular_uniform` equals route O and the independent route S (biharmonic basis) for b/a in (0, 1) | spec/annular.yaml; PLAN.md route S | PT |
| D2.6 | `annular_inner_load` equals route O for both edges | spec/annular.yaml | PT |
| D2.7 | `navier_uniform` equals the partial sum of the spec series (order m, n = 1..terms) for terms 1, 6, 25 | spec/navier.yaml; PLAN.md D8 | PT with routes O and X |
| D2.8 | `navier_patch` equals the partial sum with the patch coefficients, at least one patch away from the centre | spec/navier.yaml | PT with routes O and X |
| D2.9 | `navier_point` equals the partial sum with the point coefficients | spec/navier.yaml | PT with routes O and X |
| D2.10 | `levy_simply_supported` equals the spec series with A, B of the simply supported form | spec/levy.yaml | PT, terms 1, 5, 41 |
| D2.11 | `levy_clamped` equals the spec series with A, B of the clamped form | spec/levy.yaml | PT, terms 1, 5, 41 |
| D2.12 | `sphere_pressure` = (p R / 2, p R / 2); `cylinder_pressure` = (p R / 2, p R) | spec/membrane.yaml | PT |
| D2.13 | `cone_pressure` = (p r0 / (2 cos alpha), p r0 / cos alpha) | spec/membrane.yaml | PT |
| D2.14 | `ellipsoid_pressure` equals route O (r2 = a^2 / sqrt(a^2 sin^2 phi + b^2 cos^2 phi)) | spec/membrane.yaml | PT incl. a > b and a < b |
| D2.15 | `torus_pressure` equals route O for r0 > a over phi in the spec range | spec/membrane.yaml | PT |
| D2.16 | `spherical_dome_weight` and `spherical_dome_snow` equal the spec forms | spec/dome.yaml | PT |
| D2.17 | `conical_roof_weight` equals the spec form | spec/dome.yaml | PT |
| D2.18 | `cylinder_edge` equals the decaying solution for several m0, q0 and beta x up to 40 | spec/cylinder_edge.yaml | PT |
| D2.19 | For every function, the absolute error against route O is at most the spec bound `k * eps * scale` for f64 and f32 | PLAN.md D9 | PROP over all D2 points |
| D2.20 | f32 results come from the f32 inputs: the oracle rounds inputs to f32 before the exact value | PLAN.md route O | PT: one f32 point per function |
| D2.21 | Route O and route S agree at the fresh points where both exist (the oracle itself is sane) | PLAN.md route S | PT: both routes differ by less than 1e-25 of scale |

## D3 Edges

| Id | Statement | Input | Check |
|---|---|---|---|
| D3.1 | Each of the 19 functions returns `Err(InvalidInput)` for NaN in each float input, with `name` equal to that argument | PLAN.md D3; range_note | CMD: scratch test, one call per argument |
| D3.2 | Each function returns `Err(InvalidInput)` for +inf and -inf in each float input | range_note "finite" | CMD |
| D3.3 | Inputs are checked in argument order: with two bad inputs the first is named | PLAN.md D3 | CMD |
| D3.4 | `Plate::new` rejects e <= 0, h <= 0, nu <= -1, nu > 0.5, NaN, inf; accepts nu = 0.5 and nu = 0 | spec/plate.yaml; PLAN.md D2 | CMD |
| D3.5 | `Plate::new` rejects e, h such that D overflows or is 0 in the type (for example f32 e = 1e30, h = 1e10) | spec/plate.yaml range_note | CMD |
| D3.6 | Radius, a, b, r0, size entries: 0 and negative values give an error, and subnormal values either give an error or a finite correct value (never NaN or inf without an error) | range_note "> 0" | CMD |
| D3.7 | Largest finite input (f64::MAX, f32::MAX) in each load argument gives an error or a finite value; never a silent inf or NaN | range_note; PLAN.md D9 | CMD |
| D3.8 | `circular_uniform` accepts r = 0 and r = a, rejects r < 0 and r > a; a^2 or q a^4 / D not finite is an error | spec/circular.yaml range_note | CMD |
| D3.9 | `circular_point` rejects r = 0 and accepts r = a; `circular_patch` accepts r = 0; both reject c = 0 and c > a | spec/circular_load.yaml range_note | CMD |
| D3.10 | `circular_patch` with c = a equals `circular_uniform` (same inputs) | spec P route | PROP |
| D3.11 | `annular_*`: b = 0, b = a, b > a are errors; r = b and r = a accepted; r < b and r > a errors; b/a = 0.01 and 0.99 stay within the bound | spec/annular.yaml; PLAN.md hard cases | CMD, PT |
| D3.12 | `r` at 1 - 2^-20 of a: no loss from `1 - rho^2` cancellation; w -> 0 at r = a | PLAN.md D6 and hard cases | PT |
| D3.13 | `navier_*`: terms = 0 is an error; terms = 1 is one term; very large terms (10^5) finishes and is finite | spec range_note "terms >= 1" | CMD with time limit |
| D3.14 | `navier_*`: points on the boundary (x = 0, x = a, y = 0, y = b) accepted; outside gives an error; w = 0 and Mx = 0 at x = 0 | spec/navier.yaml | CMD, PT |
| D3.15 | `navier_patch` and `navier_point`: a patch or load point outside the plate gives an error; a patch touching an edge is accepted | spec/navier.yaml range_note | CMD |
| D3.16 | `levy_*`: y = +-b/2 and x = 0, a accepted; outside gives an error; terms = 0 error | spec/levy.yaml | CMD |
| D3.17 | `levy_*` with b/a = 4 and terms 401 stays finite (no cosh overflow) in f64 and f32 | PLAN.md D6 and hard cases | PT |
| D3.18 | `levy_*` in f32 with large t = lam b / 2 (above 90) stays finite (exponential ratios) | PLAN.md D6 | PT |
| D3.19 | `cone_pressure`, `conical_roof_weight`: alpha = 0 accepted; alpha = pi/2 and above rejected; alpha near pi/2 stays within the bound | spec ranges | CMD, PT |
| D3.20 | `ellipsoid_pressure`: phi = 0 and phi = pi accepted, outside rejected; a = sqrt(2) b: hoop force passes 0 without sign error | spec; PLAN.md hard cases | PT |
| D3.21 | `torus_pressure`: r0 <= a rejected; r0 just above a accepted | spec range_note | CMD, PT |
| D3.22 | `spherical_dome_weight`: phi = 0 accepted, phi = pi rejected, phi = 3.1415 within the bound (`1 + cos phi` cancellation) | spec; PLAN.md D6 | PT |
| D3.23 | `spherical_dome_snow`: phi = pi/2 accepted, above rejected; `conical_roof_weight`: s = 0 accepted, s < 0 rejected | spec/dome.yaml | CMD |
| D3.24 | `cylinder_edge`: x = 0 accepted, x < 0 rejected; very large x (beta x > 700) gives 0 or a tiny finite value, no NaN | spec range_note | PT |
| D3.25 | Branch switch: the edge argument selects SimplySupported or Clamped for every plate function with an edge (circular_uniform, circular_point, circular_patch, annular_*) and the two give different results | spec formulas | PROP |
| D3.26 | Regime change in the dome weight: N_theta changes sign at cos phi = (sqrt(5) - 1) / 2 | spec/dome.yaml P route | PROP: sign on both sides |
| D3.27 | `ln_ratio` switch at x/y = 1/2 and 2 is continuous (patch and annular near r/a = 0.5 and 2 ratios) | PLAN.md D1 | PROP: difference of neighbours below the bound |
| D3.28 | f32 overflow where f64 is fine: q a^4 / D that overflows f32 but not f64 gives an error in f32 and a value in f64 | spec/circular.yaml range_note "finite in the type" | CMD |
| D3.29 | The only error variant `InvalidInput` is reachable from a public call and its `name` is the argument name | PLAN.md D3 | CMD |
| D3.30 | The `Error` value has `Display` text "invalid input NAME: REASON" | src/error.rs Display | CMD |

## D4 Properties

| Id | Statement | Input | Check |
|---|---|---|---|
| D4.1 | Linearity in load: scaling q (or p, P, g, s) by 2 scales every result by 2 within the bound; q = 0 gives all zeros | linear elastic scope (PLAN.md) | PROP |
| D4.2 | Sign: a positive load gives w >= 0 for circular, annular, Navier and Levy | PLAN.md D4 | PROP |
| D4.3 | Circular uniform, centre deflection ratio simply supported over clamped = (5 + nu) / (1 + nu) | spec/circular.yaml P route | PROP |
| D4.4 | w = 0 at the edge for each circular and annular function (both edges); the clamped slope is 0 at the edge | spec P routes | PROP |
| D4.5 | Circular uniform: Qr from statics, 2 pi r Qr = -q pi r^2 | spec/circular.yaml P route | PROP |
| D4.6 | Annular: Mr = 0 and Qr from statics at the inner edge b | spec/annular.yaml P route | PROP |
| D4.7 | Annular with b/a -> 0 approaches the solid plate for the uniform load at r away from the hole | spec/annular.yaml P route | PROP: error falls with b |
| D4.8 | Circular patch with small c and q pi c^2 = P approaches the point load away from the centre | spec/circular_load.yaml P route | PROP |
| D4.9 | Navier square plate symmetry: w(x, y) = w(y, x) and w(x, y) = w(a - x, y) for the uniform load with odd/even terms | spec/navier.yaml P route | PROP |
| D4.10 | Navier patch covering the whole plate equals navier_uniform | spec/navier.yaml P route | PROP |
| D4.11 | Navier with many terms (at least 2001) equals levy_simply_supported (b/a in {1, 2}) within 1e-6 of w, and Mx within the slower convergence documented | spec/levy.yaml X note; PLAN.md route P | PROP |
| D4.12 | Navier uniform centre deflection of a square plate equals the route O value of the double sum at many terms (value drawn from the oracle, not typed) | spec/navier.yaml | PT |
| D4.13 | Navier partial sums converge: the change when terms doubles is smaller for w than for Mx, and w settles as terms grows | PLAN.md adjustment 2 | PROP |
| D4.14 | Navier point load: Mx = 0 at x = 0 and x = a, and My = 0 at y = 0 and y = b (simply supported edges) | spec simply supported edges | PROP |
| D4.15 | Levy symmetry in y: w(x, y) = w(x, -y) for both edge types | spec/levy.yaml P route | PROP |
| D4.16 | Levy w = 0 at y = +-b/2; the clamped plate has a smaller centre deflection than the simply supported one | spec/levy.yaml P route | PROP |
| D4.17 | Levy long plate (b = 20 a) centre gives the strip deflection 5 q a^4 / (384 D) within the series truncation | spec/levy.yaml P route | PROP |
| D4.18 | Levy: the series deflection is monotone non-decreasing in terms for a positive load at the centre (all terms positive) | spec formula (odd m, positive terms) | PROP |
| D4.19 | Sphere, cylinder, cone and ellipsoid: ellipsoid with a = b equals sphere; cone with alpha = 0 equals cylinder | spec/membrane.yaml P route | PROP |
| D4.20 | Laplace equation N_phi / r1 + N_theta / r2 = p holds for the ellipsoid and torus results, with r1 and r2 from the geometry | spec/membrane.yaml | PROP |
| D4.21 | Cap equilibrium: vertical resultant of the pressure equals 2 pi r N_phi sin phi for the ellipsoid and torus | PLAN.md route S | PROP |
| D4.22 | Membrane results are linear in p | scope | PROP |
| D4.23 | Dome weight: vertical equilibrium of the cap, 2 pi R sin^2(phi) N_phi + g (cap area) = 0 | spec/dome.yaml P route | PROP |
| D4.24 | Dome snow: N_phi = -s R / 2 independent of phi; N_theta = -(s R / 2) cos 2 phi | spec/dome.yaml | PROP |
| D4.25 | Cone roof weight is zero at s = 0 and linear in s | spec/dome.yaml | PROP |
| D4.26 | Cylinder edge: Mx(0) = m0 and Qx(0) = q0 | spec/cylinder_edge.yaml P route | PROP |
| D4.27 | Cylinder edge: the result decays as e^(-beta x): the envelope at x + 2 pi / beta is smaller by e^(-2 pi) | spec/cylinder_edge.yaml P route | PROP |
| D4.28 | Cylinder edge: linear in (m0, q0) pair (superposition of two solutions) | formula | PROP |
| D4.29 | Scaling: all plate functions are unit-neutral: scale lengths by s and loads so that results scale by the dimension rule (w by s, moments by s^2 for a load per area scaled by 1) | PLAN.md "unit-neutral" | PROP |
| D4.30 | Nu = 0 and Mx = My symmetry for a square plate at the centre | D4 signs; spec | PROP |

### Property verification methods

The executable checks below are in `tests/sverif.rs` and run with
`cargo test --offline --locked -j 2 --test sverif` (also included in the project gate).

- Given each fresh load case in f32 and f64, when `fresh_points_f32` and `fresh_points_f64`
  replay it, then `load_properties` checks every result for twice the load and for zero load.
  Both cylinder edge loads are scaled together. The comparison bound is
  `16 * eps * abs(original result)`; zero load must give exactly zero.
- Given both circular supports, negative and positive nonzero loads, and Poisson ratios including
  -0.99, 0 and 0.5, when `circular_centre_deflection_support_ratio` and
  `circular_centre_deflection_support_ratio_f32` compare centre deflections, then the ratio is
  `(5 + nu) / (1 + nu)` within `32 * eps * abs(expected ratio)`. The expected ratio uses
  the Poisson ratio rounded to the tested type.
- Given aspect ratios 1 and 2 and centre and off-centre points, when
  `navier_2001_terms_agrees_with_levy_and_converges` compares 2001-term sums, then the
  deflections differ by at most `1e-6 * abs(Levy deflection)`. The Levy y coordinate is
  measured from the midline; the Navier y coordinate is measured from an edge.

For D2.5 and D2.21, `independent_annular_routes_and_square_centre_at_sixty_digits` solves
the four annular boundary conditions in the biharmonic basis at 60 decimal digits, independently
of the integrated-slope form. It checks their agreement within `1e-25 * scale` before replaying
all five components against Rust for both types and supports. This test uses Python's standard
library `decimal`, not mpmath; it verifies the route S mathematics without claiming a fresh
mpmath run. It also computes the square Navier centre sum independently. No fixture is written.

D4.18's assertion that all centre terms are positive does not hold for the alternating odd-sine
series. `levy_centre_partial_sums_and_support_comparison` checks increasing lower and decreasing
upper partial sums that bracket the converged centre deflection for both supports.

## D5 Bindings agree

Surfaces present on the base: C (capi/), wasm (wasm/), Go pure (go/), Python ctypes (python/ricemath_plates_shells/).
pyo3 and SIMD are not present on the base and are not a finding (owner 2026-12-06).

| Id | Statement | Input | Check |
|---|---|---|---|
| D5.1 | C header exports one `rm_platesshells_<name>` and one `_f32` function for each of the 19 functions (38 in all), plus `error_kind`, `error_kind_name`, `version` (41 in all, as PLAN.md "C-LIBRARY" says) | header; PLAN.md rows | CMD: `grep -c 'rm_platesshells_[a-z_0-9]*(' capi/include/ricemath_platesshells.h` and compare names |
| D5.2 | C status codes: OK 0, INVALID_INPUT 1, NULL_POINTER 2, PANIC 3, UNKNOWN_ERROR 4; `Error::InvalidInput` maps to 1 with field name and reason in the detail; a null pointer returns 2 | header lines 18-22 | CMD: C call with a bad input and one with a null pointer |
| D5.3 | C: the argument position of a failing input is in the status (status >> 8) and agrees with the Rust `name` | python/_errors.py position rule; header | CMD |
| D5.4 | C library replays cases.tsv and cases_f32.tsv within the route tolerances | AGENTS.md 2.5 | CMD: the capi replay test |
| D5.5 | C and Rust return the same values for fresh points (bit-equal for the same type) | binding design | PT: 1 point per function |
| D5.6 | Wasm type file exposes `load`, `STATUS` (OK, INVALID_INPUT, NULL_POINTER, PANIC, UNKNOWN_ERROR), `PlatesShellsError`, and functions for all 19 operations with f64 and f32 | wasm/js/plates-shells.d.ts | READ: list names against the 19 |
| D5.7 | Wasm result types: round (w, slope, mr, mt, shear), cylinder (w, slope, mx, qx), membrane (n_meridian, n_hoop), moments (w, mx, my, mxy) | d.ts lines 10-13 | READ |
| D5.8 | Wasm raises `PlatesShellsError` for each status; the NaN input gives INVALID_INPUT | d.ts; header | CMD: Node script |
| D5.9 | Wasm replays both fixtures within the route tolerances and equals Rust at fresh points | AGENTS.md 2.5 | CMD: Node replay; PT |
| D5.10 | Go exports 19 generic functions: CircularUniform, CircularPoint, CircularPatch, AnnularUniform, AnnularInnerLoad, NavierUniform, NavierPatch, NavierPoint, LevySimplySupported, LevyClamped, SpherePressure, CylinderPressure, ConePressure, EllipsoidPressure, TorusPressure, SphericalDomeWeight, SphericalDomeSnow, ConicalRoofWeight, CylinderEdge, plus NewPlate and the Edge type | `grep -n '^func [A-Z]' go/*.go` | CMD |
| D5.11 | Go returns `*InvalidInputError` that matches `errors.Is` for the invalid-input case with the argument name | go/errors.go | CMD: Go call with a bad input |
| D5.12 | Go is pure Go (no cgo, no import "C") and replays both fixtures within the route tolerances | task D5 text | CMD: `grep -rn 'import "C"' go` is empty; `go test ./...` |
| D5.13 | Go equals Rust at fresh points for f32 and f64 within the spec bound | binding design | PT |
| D5.14 | Python ctypes exports Plate, Edge, result types, 19 functions with f64 and `_f32` forms, and the errors PlatesShellsError, InvalidInputError, NullPointerError, PanicError, UnknownError | python/__init__.pyi; _errors.py | READ of `__init__.pyi`; CMD: import and list `__all__` |
| D5.15 | Python parameter names equal the Rust names | python/_functions.py factory | CMD: `inspect.signature` for each |
| D5.16 | Python maps each C status (1 to 4) to its exception class, with `kind_name`, `name`, `reason`, `position` set | python/_errors.py | CMD: one call per reachable status |
| D5.17 | Python replays both fixtures within the route tolerances and equals Rust at fresh points | AGENTS.md 2.5 | CMD; PT |
| D5.18 | The four bindings have the same function count (19 x 2 types) and the same result array layout | PLAN.md D5 | CMD: tabulate counts |
| D5.19 | The four bindings reject the same invalid inputs as Rust (NaN, negative radius, terms = 0) | spec range notes | CMD: matrix of 4 bindings x 3 inputs |
| D5.20 | `rm_platesshells_version` string equals the crate VERSION | header; D1.6 | CMD |

## D6 Docs

| Id | Statement | Input | Check |
|---|---|---|---|
| D6.1 | Every public function has a doc comment with units (unit-neutral statement), valid range, citation and the f32 rule | task D6; AGENTS.md 5 | READ: `cargo doc` warnings are none; grep each doc |
| D6.2 | Every public function doc has an example that compiles and runs | task D6 | CMD: `cargo test --doc` passes with at least 19 examples |
| D6.3 | The doc of each function states the f32 rule: f64 compute then one rounding for published f64 coefficients, or the caller's type for general algorithms | owner decision D45 | READ: one sentence per function |
| D6.4 | Every doc citation has source, locator, `read` value; a locator never named a page that was not read (here `read: none`, locator "missing") | AGENTS.md 5 | READ of spec citations |
| D6.5 | Every spec formula matches the doc formula of its function | spec formula | READ |
| D6.6 | Docs of Plate, Edge, Error, Float state the same ranges as the specs | spec/plate.yaml | READ |
| D6.7 | docs/c-api.md, go.md, python.md, wasm.md list every public function of their binding | docs/*.md | CMD: grep each name |
| D6.8 | The examples in the binding docs run (C, Go, Node, Python) | docs; PLAN.md rows | CMD |
| D6.9 | PLAN.md and README tell the truth about the bindings: an outdated "later" sentence for C, wasm, Python is a doc finding only | task D5 text | READ |
| D6.10 | No design code content (AISC, ACI, Eurocode, ASCE 7, ISO factor or table) in any file | AGENTS.md 1.6 | CMD: grep for the names; READ hits |
| D6.11 | No build machine name, development branch name or absolute machine path in code, comments or docs | AGENTS.md 1.5 | CMD: grep for `/home/` and branch prefixes |
| D6.12 | docs/validation-report.json lists every function and its largest error is within its bound | PLAN.md report row | CMD: `cargo test --test validation_report` |

## D7 Tests mean what they say

| Id | Statement | Input | Check |
|---|---|---|---|
| D7.1 | tests/fixtures/MANIFEST sha256 values match, so fixtures are unedited | AGENTS.md 2.3 | CMD: `python3 tools/check_fixtures.py` exits 0 |
| D7.2 | Fixtures come from tools/oracle (mpmath, numpy) and the header names generator, versions, date and precision | AGENTS.md 2.5 | READ of the first lines of the fixture files |
| D7.3 | Route O and S code share no code with the crate (no import of crate or its mirror in the oracle) | AGENTS.md 2.4 | CMD: grep `ricemath` in tools/oracle |
| D7.4 | No test tolerance is wider than the spec bound: `k * eps * scale` with k at least 16 | PLAN.md D9 | READ of tests/common replay code; PROP: measured max error / bound is below 1 for every row |
| D7.5 | No test is `#[ignore]` without a reason string | task D7 | CMD: `grep -rn '#\[ignore' tests src capi wasm` shows reasons |
| D7.6 | Each spec `validation.test` file exists and holds a test of every named route | spec validation | CMD: file exists; READ route list |
| D7.7 | Each function has a test that replays its fixture cases for f32 and f64 | spec `fixture` | CMD: `cargo test` lists one replay per function |
| D7.8 | No test expects a value copied from the crate output (no value computed by the crate then stored) | AGENTS.md 2.1 | READ: compare fixture generator and test constants |
| D7.9 | Mutation: a changed sign or constant in each function makes at least one test fail (tests/mutants_*.rs and docs/mutants) | repo tests/ names | CMD: the mutants report shows 0 missed |
| D7.10 | `tools/gate.sh` exits 0 and its last line is `GATE GREEN` | AGENTS.md | CMD |
| D7.11 | Lint standard v1: the baseline holds no `allow`; the baseline file did not grow | AGENTS.md 4 | CMD: `python3 tools/lint/check_lints.py` |
| D7.12 | Test run time of each new test file is under 1 minute | owner rule | CMD: `cargo test` timing |
