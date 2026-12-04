Implement the ten remaining Python bindings using the existing prototype table and factory.
Read the repository plan and binding conventions before editing the four task paths.
Add Rust-core bit comparisons and C error-detail checks, then run Python lint, tests, and the gate.
Keep the existing branch and leave git writes to the launcher.
The merged checkout already contains part 2; lint and formatting pass. Build native artifacts and run replay tests, then cover independent signatures and positional calls.
Added independent export/signature expectations and positional versus reversed-keyword checks; lint and formatting still pass. Native replay data generated successfully; run the full gate next.
Focused Python suite passed: 40 tests in 1.65 seconds. The gate passed fixture/spec checks, formatting, clippy, and language lint checks; Rust tests are building.
Rust standard/no_std tests, rustdoc, and the microcontroller build passed. No binding defect found; the final delta strengthens independent API and call-order coverage. Remaining gate steps are running.
Gate stopped at Staticcheck because its default cache is outside writable paths. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target; no repository configuration change.
The rerun passed Staticcheck and golangci-lint with writable caches (0 issues). Go race tests and the remaining C/WebAssembly/Python gate checks are next.
- 2026-12-04T13:56:30Z launcher: no commit for 60 s; 306 s elapsed. Files changed so far: docs/worker-notes/demand-e50a098a1f0045cba505f82aca80b8fc.md, go/membrane.go, go/membrane_test.go, go/navier.go, go/navier_test.go, python/tests/test_part2.py.
Go race tests and benchmark smoke passed; the gate is compiling the configured Go cross targets. No code changes since the passing focused suite.
Completed: full gate exited 0 with final line GATE GREEN; Python lint/format passed and all 40 Python tests passed in 1.68 seconds. Only test coverage and this required worker record changed in this attempt.
