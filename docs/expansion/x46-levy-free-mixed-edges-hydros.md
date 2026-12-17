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
