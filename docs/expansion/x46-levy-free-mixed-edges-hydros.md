# X46: Levy free/mixed edges, hydrostatic and point load; non-central circular loads; other annular edges and ring loads

Task PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-RS. Owner request 2026-12-15. Source of the request:
`PLAN.md` line 56: "3. Levy series: uniform load only, the two other edges both simply supported or both clamped. Free edges, ..."

## Search result (before the change)

`src/` has these related items: `levy_simply_supported`, `levy_clamped` (uniform load only; `src/levy.rs`),
`circular_point`, `circular_patch` (load at the centre; `src/circular_load.rs`), `annular_uniform`,
`annular_inner_load` (free inner edge only; `src/annular.rs`). None of the requested functions exists.

## Decision

Nothing is built. The owner answered (recorded in the work packet): the owner adds the source to
`PROVENANCE.md` and a prior oracle/fixtures task first, and X46 is then re-run; close X46 with a report
that lists every function as left out, and open new rows when a source is available.

Reasons: `PROVENANCE.md` has no readable text source for these methods (the book is `read: none`), the
fixture rule forbids a row to add fixtures (`tests/fixtures/`, `tools/`), and independent reference values
cannot be made without the oracle formulas. No public item was added, no code or test changed.

## Left out (each with the reason above)

| Function (needs) | Status |
|---|---|
| Levy with a free edge or a mixed edge pair (simply supported/free, clamped/free) | left out: no source, no oracle fixture |
| Levy with a hydrostatic (linearly varying) load | left out: same |
| Levy with a point load | left out: same |
| Circular plate, non-central point or patch load | left out: same |
| Annular plate, other edge cases (inner edge not free) | left out: same |
| Annular plate, ring load | left out: same |

Already present: `levy_simply_supported`, `levy_clamped` (uniform load), `circular_point`, `circular_patch`
(central), `annular_uniform`, `annular_inner_load` (free inner edge).

Follow-up: open one row per item above after the owner adds the source row to `PROVENANCE.md` and an oracle
fixtures task. Where two published methods differ, give both, with the method abbreviation in the name.

C ABI and wasm/JavaScript/TypeScript part (PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-C): nothing is listed as built, so no export was added.
Ada and Perl part (PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-ADAPL): nothing is listed as built, so no Ada port and no Perl binding was added.

Python part (PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-PY): nothing is listed as built, so no ctypes or pyo3 binding was added.

MATLAB/Octave and Excel (Office.js and XLL) part (PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-MLXL): nothing is listed as built, so no function was added.

Go part (PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-GO): nothing is listed as built, so no Go function was added to `go/`.

## Annular Rust continuation (2026-12-22)

PLATES-CIRCULAR-ANNULAR-LOADS-RS now implements the annular items above by direct
integration, without reading a text source. Import from `ricemath_plates_shells::annular_edges`:

```rust
pub enum AnnularEdge { SimplySupported, Clamped, Guided, Free }
pub fn annular_uniform_edges<T: Float>(plate: &Plate<T>, edges: [AnnularEdge; 2], a: T, b: T, q: T, r: T) -> Result<[T; 5], Error>
pub fn annular_ring<T: Float>(plate: &Plate<T>, edges: [AnnularEdge; 2], a: T, b: T, p: T, c: T, r: T) -> Result<[T; 5], Error>
```

`edges` is `[inner, outer]`. `a > b > 0`; `r` and the ring radius `c` are in `[b,a]`.
`q` is pressure, and `p` is total ring force, not force per circumference length.
Results are `[w, slope, mr, mt, qr]` with the existing crate sign and unit conventions.
At the ring, `qr` is the outer-side limit, including at the outer boundary; other fields are continuous.
Guided means slope and shear zero; free means radial moment and shear zero.
The four pairs in which neither edge restrains deflection are rejected: they have no
transverse reaction and retain an arbitrary rigid translation, including under zero load.
The other twelve pairs are implemented for both loads. Endpoint ring forces are included.
No previous API or reference file was changed; free-inner legacy cases retain their original arithmetic.
The generator solves separate inner/outer expansions and checks radial quadrature and equilibrium.

The circular point load away from the centre was first left out here. It is now written: see
"Off-centre circular point load (2026-12-22)" below. Both edges are implemented.
The circular patch item from X46 remains as previously recorded. Other language bindings
are left for their assigned tasks; this section supplies the Rust signatures for those tasks.


## Levy Rust continuation (2026-12-22)

PLATES-LEVY-EDGES-LOADS-RS implements the three Levy items above by separation
of the plate equation, without a text source. Import from the public module
`ricemath_plates_shells::levy_edges`:

```rust
pub enum LevyEdge { SimplySupported, Clamped, Free }
pub fn levy_edges_uniform<T: Float>(plate: &Plate<T>, edges: [LevyEdge; 2], size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
pub fn levy_edges_hydrostatic<T: Float>(plate: &Plate<T>, edges: [LevyEdge; 2], size: [T; 2], q: [T; 2], at: [T; 2], terms: u32) -> Result<[T; 4], Error>
pub fn levy_edges_point<T: Float>(plate: &Plate<T>, edges: [LevyEdge; 2], size: [T; 2], p: T, load_at: [T; 2], at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

The edges at `x = 0, a` are simply supported; `edges` selects the conditions at
`y = -b/2, b/2` independently. All nine pairs are implemented for each load.
`size = [a,b]` and point coordinates have length units; `q` has force/area units,
`p` force units. Results are `[w, mx, my, mxy]`: length and moment per length.
For centre results, pass `at = [a/2, 0]`; no separate centre function is needed.
The hydrostatic pressures are `[q_lo, q_hi]` at the two selected edges.
`terms` specifies the partial sum, with odd modes for distributed loads and all
modes for a point load. Point-load moments are singular at the load point.
The module documents the derivation and loss of accuracy for `b/a` below about 0.1.
Independent mpmath boundary solves and load equilibrium checks supply the fixtures.

No requested Levy load or edge pair is left out. Line loads, circular non-central
loads and other language bindings remain separate work. The functions are module
members, consistent with the annular expansion; binding pages remain unchanged.

## Language binding continuation (2026-12-22)

C and Java now expose all five expansion functions in double and float precision.
Python ctypes and pyo3 expose the same five functions and their `_f32` variants.
MATLAB/Octave wrappers are generated from the C header with integer edge pairs.
C, Java and Python replay the independent annular and Levy reference files in place;
C and Java page examples are compiled and their printed outputs checked.
The off-centre circular function is now in Rust (`circular_offcentre`); the other languages do not have it yet.
WebAssembly/JavaScript also exposes all five in both precisions, with reference and page replay.
The Excel add-in exposes the same five double-precision calls, with generated metadata,
independent-reference/error tests and checked worksheet examples.
Perl now exposes all five in both precisions, with reference replay and input-error tests.
R exposes all five using its numeric double values, with independent reference replay.
Fortran exposes all five in both precisions, with reference/error replay and checked page examples.
The Excel XLL exposes all five worksheet calls with double precision and independent reference replay.
COBOL, Go and Ada
still need all five functions, reference/error tests and user-page examples.


## Off-centre circular point load (2026-12-22)

PLATES-CIRCULAR-OFF-CENTRE-LOAD-RS adds `ricemath_plates_shells::circular_offcentre::circular_offcentre`:

```rust
pub fn circular_offcentre<T: Float>(plate: &Plate<T>, edge: Edge, a: T, p: T, c: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
```

A solid plate of radius `a` (simply supported or clamped edge) has the force `p` at the radius `c`
on the line `theta = 0`. `at = [r, theta]` (length, radians). The result is `[w, mr, mt, mrt]`:
deflection (length), radial and tangential bending moments and twisting moment (force times
length per length). `terms` is the last harmonic of the Fourier sum; `c = 0` gives the present
centre-load function. The moments are infinite at the load, so that point is rejected.
Independent mpmath mode solves (`tools/oracle/gen_circular_offcentre.py`, `tests/data/circular_offcentre.tsv`)
supply the references. No other language has the function yet; no binding page lists it.

COBOL has `annular_uniform_edges`, `annular_ring`, `levy_edges_uniform`, `levy_edges_hydrostatic` and `levy_edges_point` since 2026-12-23: they call the C export, and `cobol/tests/replay_edges.cob` replays the reference files.
