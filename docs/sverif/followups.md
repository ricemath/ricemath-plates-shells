KEY_TAIL: SVERIF-FIX-1-EDGE-AND-ERROR-TESTS
TITLE: Platesshells SVERIF fix 1: test the edge and error statements of docs/sverif/dod.md that report.md marks SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D3.1 to D3.4, D3.6 to D3.9, D3.11 to D3.25, D3.27 to D3.30). No ignored test is turned on. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 19 functions, when one float input at a time is NaN, +inf or -inf, then `Err(InvalidInput)` names that argument, and with two bad inputs the first is named.
2. Given each range end of the range_note of every spec, when the function is called on and beside the end, then the value is accepted or the error is returned as the spec says.
3. Given b/a = 4 with terms 401 and f32 with t above 90, when the Levy functions run, then every value is finite.

KEY_TAIL: SVERIF-FIX-2-PROPERTY-TESTS
TITLE: Platesshells SVERIF fix 2: test the properties D4 and the oracle route S of docs/sverif/dod.md
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D2.5, D2.21, D4.1 to D4.30 except D4.19). No ignored test is turned on. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a load scaled by 2, when each function runs, then every result scales by 2 within the bound.
2. Given the simply supported and the clamped circular plate, when the centre deflections are compared, then their ratio is (5 + nu) / (1 + nu).
3. Given a Navier sum with 2001 terms and the Levy simply supported sum, when w is compared, then they differ by less than 1e-6 of w.

KEY_TAIL: SVERIF-FIX-3-BINDING-STATUS-TESTS
TITLE: Platesshells SVERIF fix 3: test the status classes and the replay coverage of the bindings
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D5, D6, D7 statements marked SKIPPED) and F2 (Python status classes, Go replay per function). Files it may change: python/tests/, go/replay_test.go, capi/tests/replay.rs. No ignored test is turned on. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a C status 2, 3 or 4, when the Python binding maps it, then NullPointerError, PanicError or UnknownError is raised with kind_name, name, reason and position set.
2. Given each of the 19 functions, when the Go replay runs both fixtures, then every function is replayed in f64 and f32.
