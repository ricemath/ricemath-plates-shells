KEY_TAIL: SVERIF-FIX-R4-1-WASM-STATUS-ERRORS
TITLE: Platesshells SVERIF fix R4-1: show the Wasm wrapper error for each status
SIZE: m
DEPENDS_ON: none
TEXT: Finding F9 (D5.8). The core never returns kind 2, 3 or 4, so the test gives the wrapper a stand-in module whose call returns them. No ignored test is turned on.
Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the Wasm wrapper over a module whose call returns status 2, 3 or 4, when an operation is called in f64 and f32, then it throws PlatesShellsError with that status and its name.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-2-DOC-CITATIONS-F32-RULE
TITLE: Platesshells SVERIF fix R4-2: add citations and the f32 rule to the function docs
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 (D6.1, D6.3). Doc comments only; a source that was not read is marked `read: none` and gets no page or equation number. No ignored test is turned on.
Files it may change: src/*.rs (doc comments only), docs/sverif/report.md, docs/sverif/followups.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 20 public functions in src/, when each doc comment is read, then it has source, locator and read fields.
2. Given the same doc comments, when they are read, then each states the type in which the computation is done.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-3-PLAN-LATER-BINDINGS
TITLE: Platesshells SVERIF fix R4-3: remove finished bindings from the later list of the plan
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 (D6.9). The owner approves a PLAN.md edit by starting this row. No ignored test is turned on.
Files it may change: PLAN.md, docs/sverif/report.md, docs/sverif/followups.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md "Later (not 0.1)", when it is read, then it does not list the Python package, C ABI or WebAssembly.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-4-TEST-TOLERANCE-RULE
TITLE: Platesshells SVERIF fix R4-4: settle the bounds of the convergence and Go tests
SIZE: m
DEPENDS_ON: none
TEXT: Finding F8 (D7.4). Series convergence and limit checks cannot meet a rounding bound, so the specs must state their bounds. The Go test with 4096 * eps is superseded by the row-bound test. No ignored test is turned on.
Files it may change: spec/levy.yaml, spec/navier.yaml, tests/sverif.rs, docs/sverif/report.md, docs/sverif/followups.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the checks in tests/validation_report.rs and tests/levy.rs, when the specs are read, then each of their tolerances is stated with its reason.
2. Given tests/sverif.rs, when it is read, then the Go binding is compared only within the row bound k * eps * scale.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-5-MUTATION-ALL-FUNCTIONS
TITLE: Platesshells SVERIF fix R4-5: run mutation tests for all 19 functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F5 (D7.9). Split by module with a continuation row if one session cannot finish. No ignored test is turned on.
Files it may change: docs/mutants/*.md, tests/mutants_*.rs, docs/sverif/report.md, docs/sverif/followups.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 19 functions, when a sign and a constant mutation run, then a test fails or the report shows the mutant is equivalent.
2. Given the reports in docs/mutants, when they are read, then no mutant is left as a timeout without a reason.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R4-6-BOOK-TOPIC-INVENTORY
TITLE: Platesshells SVERIF fix R4-6: record the book topic inventory
SIZE: m
DEPENDS_ON: none
TEXT: Finding F4 (D1.8). The owner must supply the book; without it the finding stays and no locator is written. No ignored test is turned on.
Files it may change: PROVENANCE.md, docs/sverif/report.md, docs/sverif/followups.md
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the book is available and read, when the report is read, then each plate and shell topic is listed as in scope or later, with a locator that was read.
2. Given the book is not available, when the report is read, then D1.8 stays no with that reason.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.
