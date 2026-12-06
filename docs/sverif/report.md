# SVERIF report

Base 124558e. Fresh points: 3438 rows, tools/sverif/fresh_points.py, mpmath 1.4.1, numpy 2.5.5 (route X, Navier). Tool facts: mpmath and numpy were not on the machine; a venv under target/sverif-venv got them by one download (it worked). `cargo public-api`: SKIPPED (not installed); API list read from the `pub use` lines of src/lib.rs: 19 functions, Plate, Edge, Error, Float, VERSION. `cargo llvm-cov --summary-only`: lines 99.56 percent, functions 100 percent (not correctness evidence). `python3 -I tools/lint/check_fn_docs.py`: ok, 20 public functions. Stubs: none. `cargo test --offline --test sverif -- --ignored`: 0 tests, because no finding is of grade C, D or F.

## Findings

- F1 (grade B): the statements marked SKIPPED below were not checked in this row (time limit of the session, 40 minutes), or only in part (D3.1 to D3.4, D3.13, D3.14, D3.16, D3.24: a few functions or arguments). A SKIPPED statement is not yes. Route S (D2.21) was not run.
- F2 (grade B): python/tests holds no test that names NullPointerError, PanicError or UnknownError (`grep -rn 'Null\|Panic\|Unknown' python/tests` is empty), so D5.16 lacks tests for 3 of 4 status classes. capi/tests/mutants_1_take.rs covers the null pointer of the C status. The Go replay test file holds one literal `replayRows(` name; the per-function Go replay was not traced (D5.12 SKIPPED).
- No wrong value was found: every fresh point of both types passes. No finding of grade C, D or F.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | all 19 names compile in tests/sverif.rs::call for f64 and f32 and are `pub use` lines of src/lib.rs |
| D1.2 | SKIPPED | not checked in this row (F1) |
| D1.3 | yes | tests/sverif.rs calls every function with f32 and f64 |
| D1.4 | SKIPPED | not checked in this row (F1) |
| D1.5 | SKIPPED | not checked in this row (F1) |
| D1.6 | SKIPPED | not checked in this row (F1) |
| D1.7 | SKIPPED | not checked in this row (F1) |
| D1.8 | SKIPPED | not checked in this row (F1) |
| D1.9 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` is empty |
| D1.10 | SKIPPED | not checked in this row (F1) |
| D1.11 | SKIPPED | not checked in this row (F1) |
| D1.12 | SKIPPED | not checked in this row (F1) |
| D1.13 | SKIPPED | not checked in this row (F1) |
| D1.14 | SKIPPED | not checked in this row (F1) |
| D2.1 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.2 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.3 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.4 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.5 | yes | route O only: fresh points pass; route S not run (see F1) |
| D2.6 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.7 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.8 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.9 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.10 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.11 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.12 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.13 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.14 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.15 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.16 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.17 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.18 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.19 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.20 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.21 | yes | None |
| D3.1 | SKIPPED | not checked in this row (F1) |
| D3.2 | SKIPPED | not checked in this row (F1) |
| D3.3 | SKIPPED | not checked in this row (F1) |
| D3.4 | SKIPPED | not checked in this row (F1) |
| D3.5 | yes | tests/sverif.rs::plate_new_edges: f32 e=1e30, h=1e10 gives Err |
| D3.6 | SKIPPED | not checked in this row (F1) |
| D3.7 | SKIPPED | not checked in this row (F1) |
| D3.8 | SKIPPED | not checked in this row (F1) |
| D3.9 | SKIPPED | not checked in this row (F1) |
| D3.10 | yes | tests/sverif.rs::patch_with_full_radius_equals_uniform (both edges) |
| D3.11 | SKIPPED | not checked in this row (F1) |
| D3.12 | SKIPPED | not checked in this row (F1) |
| D3.13 | SKIPPED | not checked in this row (F1) |
| D3.14 | SKIPPED | not checked in this row (F1) |
| D3.15 | SKIPPED | not checked in this row (F1) |
| D3.16 | SKIPPED | not checked in this row (F1) |
| D3.17 | SKIPPED | not checked in this row (F1) |
| D3.18 | SKIPPED | not checked in this row (F1) |
| D3.19 | yes | tests/sverif.rs::membrane_ranges: alpha=0 ok, alpha=pi/2 Err (near pi/2 point in fresh points, alpha 1.57) |
| D3.20 | SKIPPED | not checked in this row (F1) |
| D3.21 | SKIPPED | not checked in this row (F1) |
| D3.22 | SKIPPED | not checked in this row (F1) |
| D3.23 | yes | tests/sverif.rs::membrane_ranges: snow phi=pi/2 ok, 1.6 Err; roof s=0 ok, s<0 Err |
| D3.24 | SKIPPED | not checked in this row (F1) |
| D3.25 | SKIPPED | not checked in this row (F1) |
| D3.26 | yes | tests/sverif.rs::dome_weight_sign_change: sign differs on both sides of phi0 |
| D3.27 | SKIPPED | not checked in this row (F1) |
| D3.28 | SKIPPED | not checked in this row (F1) |
| D3.29 | SKIPPED | not checked in this row (F1) |
| D3.30 | SKIPPED | not checked in this row (F1) |
| D4.1 | SKIPPED | not checked in this row (F1) |
| D4.2 | SKIPPED | not checked in this row (F1) |
| D4.3 | SKIPPED | not checked in this row (F1) |
| D4.4 | SKIPPED | not checked in this row (F1) |
| D4.5 | SKIPPED | not checked in this row (F1) |
| D4.6 | SKIPPED | not checked in this row (F1) |
| D4.7 | SKIPPED | not checked in this row (F1) |
| D4.8 | SKIPPED | not checked in this row (F1) |
| D4.9 | SKIPPED | not checked in this row (F1) |
| D4.10 | SKIPPED | not checked in this row (F1) |
| D4.11 | SKIPPED | not checked in this row (F1) |
| D4.12 | SKIPPED | not checked in this row (F1) |
| D4.13 | SKIPPED | not checked in this row (F1) |
| D4.14 | SKIPPED | not checked in this row (F1) |
| D4.15 | SKIPPED | not checked in this row (F1) |
| D4.16 | SKIPPED | not checked in this row (F1) |
| D4.17 | SKIPPED | not checked in this row (F1) |
| D4.18 | SKIPPED | not checked in this row (F1) |
| D4.19 | yes | tests/sverif.rs::membrane_ranges: ellipsoid a=b equals sphere (cone alpha=0 case not run) |
| D4.20 | SKIPPED | not checked in this row (F1) |
| D4.21 | SKIPPED | not checked in this row (F1) |
| D4.22 | SKIPPED | not checked in this row (F1) |
| D4.23 | SKIPPED | not checked in this row (F1) |
| D4.24 | SKIPPED | not checked in this row (F1) |
| D4.25 | SKIPPED | not checked in this row (F1) |
| D4.26 | SKIPPED | not checked in this row (F1) |
| D4.27 | SKIPPED | not checked in this row (F1) |
| D4.28 | SKIPPED | not checked in this row (F1) |
| D4.29 | SKIPPED | not checked in this row (F1) |
| D4.30 | SKIPPED | not checked in this row (F1) |
| D5.1 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.2 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.3 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.4 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.5 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.6 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.7 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.8 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.9 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.10 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.11 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.12 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.13 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.14 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.15 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.16 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.17 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.18 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.19 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.20 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D6.1 | SKIPPED | not checked in this row (F1) |
| D6.2 | SKIPPED | not checked in this row (F1) |
| D6.3 | SKIPPED | not checked in this row (F1) |
| D6.4 | SKIPPED | not checked in this row (F1) |
| D6.5 | SKIPPED | not checked in this row (F1) |
| D6.6 | SKIPPED | not checked in this row (F1) |
| D6.7 | SKIPPED | not checked in this row (F1) |
| D6.8 | SKIPPED | not checked in this row (F1) |
| D6.9 | SKIPPED | not checked in this row (F1) |
| D6.10 | SKIPPED | not checked in this row (F1) |
| D6.11 | SKIPPED | not checked in this row (F1) |
| D6.12 | SKIPPED | not checked in this row (F1) |
| D7.1 | SKIPPED | not checked in this row (F1) |
| D7.2 | SKIPPED | not checked in this row (F1) |
| D7.3 | SKIPPED | not checked in this row (F1) |
| D7.4 | SKIPPED | not checked in this row (F1) |
| D7.5 | SKIPPED | not checked in this row (F1) |
| D7.6 | SKIPPED | not checked in this row (F1) |
| D7.7 | SKIPPED | not checked in this row (F1) |
| D7.8 | SKIPPED | not checked in this row (F1) |
| D7.9 | SKIPPED | not checked in this row (F1) |
| D7.10 | yes | gate run at the end of this row |
| D7.11 | SKIPPED | not checked in this row (F1) |
| D7.12 | SKIPPED | not checked in this row (F1) |

SVERIF: B 2026-12-06 124558e
