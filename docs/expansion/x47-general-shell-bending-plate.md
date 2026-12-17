# X47: general shell bending, plate vibration, orthotropic plates, large deflection

Owner request 2026-12-15. Large task PLATES-X47-GENERAL-SHELL-BENDING-PLATE-RS, parts 1 to 3.

## Result

X47 builds nothing. All four functions are left out, and none of them was already present.
Parts 1 to 3 change no source, test, spec, fixture or `src/lib.rs` line.

A later task for another language (C, WebAssembly, Python, Go, Perl, Excel, Ada) has nothing to port
from X47 until the Rust functions exist.

C and wasm/TypeScript part (PLATES-X47-GENERAL-SHELL-BENDING-PLATE-C): this document lists no built function, so `capi/` and `wasm/` add no export for X47.
Python part (PLATES-X47-GENERAL-SHELL-BENDING-PLATE-PY): this document lists no built function, so `python/` adds no ctypes or pyo3 binding for X47.

MATLAB/Octave and Excel part (PLATES-X47-GENERAL-SHELL-BENDING-PLATE-MLXL): this document lists no built function, so `matlab/`, `excel/` and `excel-xll/` add no export for X47.

Ada and Perl part (PLATES-X47-GENERAL-SHELL-BENDING-PLATE-ADAPL): this document lists no built function, so `ada/` and `perl/` add no port or binding for X47.

## Status of the four functions

| Function | Status | Reason |
|---|---|---|
| General shell bending | left out | no text source read, no reference values, `src/lib.rs` closed to rows |
| Plate vibration (natural frequencies) | left out | same |
| Orthotropic plates | left out | same; also needs a new plate type (`src/plate.rs` is closed to rows) |
| Large deflection | left out | same as general shell bending |

## New public functions

None. X47 adds no public function, type or constant to the crate, so there is no signature to list.
There are also no new reference checks: no new function exists for `cargo test` to check.

## Left out: reasons and evidence

| Reason | Evidence |
|---|---|
| Not in the scope of the release | `PLAN.md`, "Scope" and "Later (not 0.1)": general shell bending, vibration of plates, orthotropic plates and large deflections are later work (the scope text also allows other crates) |
| No text source was read for these methods | `PROVENANCE.md`: the only methods source listed, the book of Timoshenko and Woinowsky-Krieger, is `read: none`. `AGENTS.md` section 1: read only listed sources, and do not write the code of other plate or shell programs from memory |
| No independent reference values | `tools/oracle/` has no formulas for these methods. `AGENTS.md` section 2: a row may not edit `tools/` or `tests/fixtures/`, and no one types a fixture value |
| A new public module cannot be exported | `AGENTS.md` section 3, rule 1: a function row adds nothing to `src/lib.rs` |
| A new plate type cannot be added (orthotropic) | `Plate` is in `src/plate.rs`, which a function row may not edit (`AGENTS.md` section 3, rule 1); `docs/sverif/expansion.md` item 17 names the same need |

Licence: no licence bars these methods as such. The limit is that no permitted text was read. The
denylist in `PROVENANCE.md` (Numerical Recipes, GSL and other GPL or LGPL code) stays in force.

## Existing function paths

These are the nearest functions in the crate. They are older than X47 and do not provide any of the
four functions.

- Shell bending: only the long cylinder under edge loads, `src/cylinder_edge.rs`:
  `pub fn cylinder_edge<T: Float>(plate: &Plate<T>, radius: T, loads: [T; 2], x: T) -> Result<[T; 4], Error>`
- Plate bending: isotropic, static, small deflection only (`src/circular.rs`, `src/circular_load.rs`,
  `src/annular.rs`, `src/navier.rs`, `src/levy.rs`).
- Shells: membrane forces only (`src/membrane.rs`, `src/dome.rs`).

## Search record

Part 3 re-ran the same name search on the merged head and found no hit in `src/`, `tests/` or `spec/`. Part 1 searched `src/` by name (`vibrat`, `orthotrop`, `large`, `karman`, `shell`, `frequen`) and found
no function or type for the four functions. Part 2 re-checked this record. Part 3 compared this document
with the modules and public exports in `src/lib.rs`.

## Follow-up for the owner

1. Decide which crate owns plate vibration (`docs/sverif/expansion.md` item 15 leaves this open).
2. Add a readable source row to `PROVENANCE.md` for each method.
3. Open an oracle task that generates the reference values with a named source.
4. Add the `src/lib.rs` module lines, and the orthotropic plate type.
5. Open one row per function. Where two published methods differ, give both, with the method
   abbreviation in the function name.

No Petri net change.

Go port (go/): X47 lists no function as built, so the Go part has nothing to port and adds no code.
