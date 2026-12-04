Port the dome and Levy formulas into the existing Go API.
Write fixture replays and mechanical property tests before implementation.
Keep source changes within the four assigned Go files; run the project gate.
The merged head already contains all four Go files; the CodeGraph index is empty. Checking parity and extending missing test coverage before changing formulas.
Compared all Rust tests with the existing Go ports. Added typed dome endpoint checks and stronger simultaneous-invalid-input coverage; focused race tests are running.
Focused race tests pass, including all 636 fixture rows per type and the new endpoint/order checks. The four Go files total 360 lines; the full gate is progressing through repository-wide checks.
The gate passed Rust tests, docs, microcontroller build, and Go build/vet/formatting, then staticcheck could not write its external cache. Retrying with XDG_CACHE_HOME redirected to a writable temporary directory.
