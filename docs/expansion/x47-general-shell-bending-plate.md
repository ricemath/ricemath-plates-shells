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
