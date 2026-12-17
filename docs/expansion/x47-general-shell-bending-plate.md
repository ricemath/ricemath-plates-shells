# X47: general shell bending, plate vibration, orthotropic plates, large deflection

Task PLATES-X47-GENERAL-SHELL-BENDING-PLATE-RS-1. Owner request 2026-12-15. Part 1 of the large task.

## Search result (before the change)

Search of `src/` by name (`vibrat`, `orthotrop`, `large`, `karman`, `shell`, `frequen`): no function, type or
comment for plate vibration, orthotropic plates, large deflection or general shell bending.
`src/` holds: `navier`, `levy`, `circular`, `circular_load`, `annular`, `membrane`, `dome`, `cylinder_edge`,
`convergence`, `batch` (isotropic static bending, membrane and edge-effect shells).

## Decision

Nothing is built. No public item added; no code or test changed.

Reasons (same as X46):
- `PROVENANCE.md` has no readable text source for these methods (the book is `read: none`).
- Independent reference values need the oracle (mpmath, route O/S). AGENTS.md section 2 forbids a row to
  edit `tests/fixtures/`, `tools/` or `tests/common/`, and forbids typing a fixture value.
- A new public module needs a line in `src/lib.rs`, which a function row may not edit (AGENTS.md section 3).
- Scope of this task lists `src/` but no `tests/` or `spec/` path.

## Status of the four functions

| Function | Status |
|---|---|
| General shell bending | left out: no source, no oracle fixture; not requested to be built here |
| Plate vibration (natural frequencies) | left out: no source row, no oracle fixture, `lib.rs` closed to rows |
| Orthotropic plates | left out: same |
| Large deflection | left out: not requested to be built here (only vibration and orthotropic are) |

Already present: none of the four.

## Follow-up

The owner adds the source row to `PROVENANCE.md`, an oracle fixtures task (plate vibration, orthotropic
bending) and the `lib.rs` module line. Then open one row per function. Where two published methods differ,
give both, with the method abbreviation in the function name. No Petri net change.

## Part 2 (PLATES-X47-GENERAL-SHELL-BENDING-PLATE-RS-2): general shell bending and large deflection

Search record re-checked: part 1 added nothing, so src/ still has no general shell bending and no large deflection function. Nothing is built in part 2. No public item, test, fixture or lib.rs line is changed.

Blocking rules (evidence in AGENTS.md):
- Section 1.3 and PROVENANCE.md: no readable text source for these methods; code of other plate or shell programs may not be written from memory.
- Sections 2.1 and 2.2: reference values must come from tools/oracle; a row may not edit tools/ or tests/fixtures/ or type a value. The task needs independent mpmath values, so the owner must extend the oracle first.
- Section 3.1: a new public module needs a line in src/lib.rs, which is closed to rows.
- The task scope lists no src/, tests/ or spec/ path.

Follow-up for the owner: add a source row to PROVENANCE.md, an oracle fixtures task for general shell bending and large deflection (two methods with abbreviations where they differ), and the lib.rs module line. Then open one row per function. No Petri net change.
