# X46: Levy free/mixed edges, hydrostatic and point load; circular non-central loads; other annular edges and ring loads

Task PLATES-X46-LEVY-FREE-MIXED-EDGES-HYDROS-RS. Source: `PLAN.md` line 56 and line 58 (later items).

## Search result

`src/` has `levy_simply_supported`, `levy_clamped`, `annular_uniform`, `annular_inner_load`,
`circular_point`, `circular_patch` only. None of the items below exists.

## Left out (nothing built in this run)

| Item | Status | Reason |
|---|---|---|
| Levy, free edges | left out | reasons 1 to 3 |
| Levy, mixed edges | left out | reasons 1 to 3 |
| Levy, hydrostatic load | left out | reasons 1 to 3 |
| Levy form of a point load | left out | reasons 1 to 3 |
| Circular plate, non-central load | left out | reasons 1 to 3 |
| Annular plate, other inner edges (clamped, guided) | left out | reasons 1 to 3 |
| Annular plate, ring load of any radius | left out | reasons 1 to 3 |

Reasons:

1. `AGENTS.md` 2.2 and 3.1: a function row may not change `tests/fixtures/`, `tools/` or `tests/common/`,
   and may not type a fixture value. Each new function needs reference values from a new oracle
   formula in `tools/oracle` (mpmath). So a test with an independent reference cannot be made in this row.
2. `AGENTS.md` 1.3 and `PROVENANCE.md`: no text source was read for these methods, and no plate
   formula may be written from memory. The edge-condition equations (free edge, Poisson term) need a
   source that is read first and added to `PROVENANCE.md`.
3. `AGENTS.md` 3.1: a new module needs `src/lib.rs` and `spec/` changes, which a function row may not make.

The open point is filed as `NEEDS_OWNER.json`. Nothing else was changed.

## Re-run of 2026-12-16

The owner answer was: the owner adds the source to `PROVENANCE.md` and a prior task adds the oracle formulas
and fixtures; then X46 is run again for code and tests. On the head of this re-run neither is present:
`PROVENANCE.md` has no new source, and `tools/oracle` has no formula for the items above. So the table and
the reasons above still hold, and no public function was added.

The prior task needs, for each item of the table: a source that was read, an mpmath formula in
`tools/oracle/formulas.py`, generated rows in `tests/fixtures/`, and a decision on the module, `src/lib.rs`
and `spec/` files that X46 may change.
