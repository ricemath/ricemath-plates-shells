KEY_TAIL: SVERIF-FIX-R3-1-FRESH-POINT-BINDINGS
TITLE: Platesshells SVERIF fix R3-1: compare fresh points in the C, Python, Wasm and Go bindings
SIZE: m
DEPENDS_ON: none
TEXT: Findings F9 (D5.5, D5.9, D5.13, D5.17). No ignored test is turned on. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh points of tests/sverif/generated/fresh_points.tsv, when each binding computes them, then its bits equal the Rust bits for all 19 functions in f64 and f32.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-2-WASM-KINDS-NEGATIVE-RADIUS
TITLE: Platesshells SVERIF fix R3-2: check Wasm error kinds and the negative-radius matrix
SIZE: m
DEPENDS_ON: none
TEXT: Findings F9 (D5.8, D5.19). No ignored test is turned on. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given live Wasm calls, when they fail, then kinds 2, 3 and 4 are returned as documented.
2. Given radius=-1, when each of the four bindings is called, then each rejects it with the invalid_input kind and field radius.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R3-3-DOC-CITATIONS-PLAN
TITLE: Platesshells SVERIF fix R3-3: record the open documentation findings with their evidence
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4, F5, F6, F7, F8 (D1.8, D6.1, D6.3, D6.9, D7.4, D7.9); source changes need an owner row. No ignored test is turned on. Files it may change: docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of D1.8, D6.1, D6.3, D6.9, D7.4 and D7.9, when its check is repeated, then report.md marks it yes with evidence or keeps the finding.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

<<<<<<< HEAD
NOTE SVERIF-FIX-R3-1: the Go binding does not give Rust bits on the fresh points (go/float.go uses the Go math library). The Go test bounds the difference; bit equality needs a source change, which needs an owner row.
=======
NOTE ON R3-2: tests for D5.8 and D5.19 are in `tests/sverif.rs`, module `bindings`. A failing live call that returns kind 2, 3 or 4 cannot be made, because the Rust core never returns those kinds; only the module's `status_name` for them is checked live. An owner row is needed if such a call must exist.
<<<<<<< HEAD
>>>>>>> origin/dev-001
=======

NOTE ON R3-3: D1.8, D6.1, D6.3, D6.9, D7.4 and D7.9 were rechecked at 2e053e3 and all stay no (F4 to F8); the evidence is in the R3-3 section of `docs/sverif/report.md`. Each fix needs an owner row, because this row may change only the report and this file:
- F4 (D1.8): an upstream function inventory read from the book, with real locators.
- F5 (D7.9): a mutation run that covers a sign and a constant change in each of the 19 functions, with zero missed or each miss shown equivalent.
- F6 (D6.1, D6.3): per-function rustdoc citations (source, locator, read) and a sentence on the type the computation uses, in src/.
- F7 (D6.9): remove the Python package, C ABI and WebAssembly from PLAN.md Later (not 0.1).
- F8 (D7.4): state the convergence and property tolerances (tests/validation_report.rs, tests/levy.rs) as separate from the fixture bound, or change those tests.
>>>>>>> 4ec7b3a440f304a507a4435d6ad7809508204ca9
