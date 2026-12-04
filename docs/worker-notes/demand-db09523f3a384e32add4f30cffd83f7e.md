Port the three dome and two Levy functions to Go from the repository Rust mathematics.
Write fixture replay and property/error tests first, then implement within the four Go files.
Preserve Rust validation order and arithmetic, and use existing Go helpers only.
Run focused race tests and tools/gate.sh; leave git writes to the launcher.
Read Rust implementations, tests, fixture header and existing Go replay helpers; writing both-type replay, equilibrium and validation tests before implementation.
Both test files are written and the initial focused run started without implementation; now porting the exact arithmetic with explicit product rounding and stable Levy ratios.
Initial focused race tests passed all 636 rows per float type and property/error checks after the expected missing-function failure; tightened explicit rounding before running the complete gate.
Final focused race run passed: 636 fixture rows per type and all property/error checks; four Go files total 321 lines. Full gate is running, with Rust format, clippy and lint checks passed so far.
Diff against the assigned base contains only the four new Go files plus these required notes; whitespace check passes. Gate continues through the Rust workspace tests.
Gate passed Rust workspace tests, no_std tests, documentation checks and microcontroller build; now running the Go checks. No implementation changes needed after final focused run.
Gate found gofumpt spacing differences in the two new tests; applied the required formatter and restarting the gate.
