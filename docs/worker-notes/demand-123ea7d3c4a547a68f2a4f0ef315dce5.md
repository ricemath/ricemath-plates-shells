Read the plan and repository rules, then inspect existing plain API coverage.
Pin public signatures and scalar results using generated data without changing library code.
Document uncertainty scope and measured plain-call costs, then run focused tests and the project gate.
- 2026-12-23T09:50:53Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-123ea7d3c4a547a68f2a4f0ef315dce5.md.
Added read-only pin tests, source inventory and generator; the actual C header is ricemath_platesshells.h (the packet spells it differently). Initial focused build is running; next add scope and seams.
Focused tests now exercise missing baseline data and scope rows; source inventory covers Float methods too. The numerical in-scope branch is circular_patch at r=c; logarithm stability branches also need seam calculations.
Measured plain f64 calls with the optimized bench harness: sphere 6.343 ns, cylinder 9.141 ns, circular uniform 27.646 ns. Correcting inventory handling before freezing the baseline and completing scope calculations.
- 2026-12-23T09:54:24Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: benches/plain_calls.rs, docs/worker-notes/demand-123ea7d3c4a547a68f2a4f0ef315dce5.md, tests/data/plain_api.txt, tests/plain_api_unchanged.rs, tests/plain_support/mod.rs, tools/oracle/gen_plain_api.py.
Generated the complete 48-function scope table and 50-digit patch/logarithm seam calculations. Plain calls use three valid points per type; benchmarks include inputs, timing method and the lack of usage telemetry.
Focused API and scope tests pass in 0.06 seconds; the first full gate stopped on rustfmt after the inventory correction. Fixed Python lint issues; next rerun formatting and gate, and strengthen per-function logarithm seam evidence.
The complete inventory now pins 48 Rust and 53 C signatures plus 156 result records. Added full-record, one-sided logarithm seam derivatives; the full gate has reached workspace tests with no library-source changes.
Full gate workspace tests are passing, including the new API/scope test; final focused checks also cover nonempty scope reasons and required scalar signature pins. Reviewing generated seams and changed paths before the final gate pass.
Both generators reproduce byte-identical data. Final focused tests, clippy, Ruff and page checks pass; full gate has passed ordinary workspace tests and benchmark checks and is running SIMD/no_std validation.
The gate passed AVX2 and forced-scalar checks and has reached ARM64 NEON under QEMU. No additional implementation changes are planned while the remaining language and platform checks run.
Verified the change stays below 3000 added lines and 50 new functions (27 named functions). Waiting for the gate's no_std, binding, and platform checks; all task-specific checks are green.
Full gate passed Rust, SIMD, no_std, docs and the microcontroller build, then staticcheck failed because its default cache directory is read-only. Rerunning with tool caches in a writable temporary directory; no gate weakening is needed.
The final gate is rerunning with writable XDG and golangci caches. Task-specific tests, generated data, and documentation are complete; the remaining work is verification.
The gate rerun continues successfully with writable caches; focused compatibility tests and generated-output checks remain green. No source or baseline changes have been made during this verification run.
Writable caches resolved the environment failure: staticcheck, golangci-lint and Go race tests passed. The full gate is continuing through the bindings; the implementation remains unchanged.
Go cross builds and standalone-module checks passed; Ada build, formatting and proof steps completed, and its tests are running. The gate reports the existing optional gnatcheck step as SKIPPED.
Ada's 13 tests, Java's 53-export replay, C smoke tests and WebAssembly bit replay passed. The gate is checking Python bindings, then the remaining language integrations.
Python completed with 98 passing tests and existing skips/warnings. Octave package and API checks are passing; the remaining gate integrations continue without any change to implementation or data.
Octave replay finished with zero differences and the built Python wheel passed all eight installation/replay tests. Perl syntax and lint checks passed, and the Perl test suite is running.
- 2026-12-23T10:07:31Z launcher: no commit for 60 s; 1088 s elapsed. Files changed so far: Cargo.toml, benches/plain_calls.rs, docs/benchmarks.md, docs/uncertainty-scope.md, docs/worker-notes/demand-123ea7d3c4a547a68f2a4f0ef315dce5.md, tests/data/plain_api.txt, tests/plain_api_unchanged.rs, tests/plain_support/mod.rs, tools/gate.sh, tools/oracle/gen_plain_api.py, tools/oracle/gen_uncertainty_scope.py.
Perl passed 998 tests and its standalone distribution check; Excel passed all 15 Node tests including bit replay. The gate is building and testing the Windows XLL extension.
The Windows XLL harness reported zero failures and zero replay differences; COBOL replay also passed. The gate is now running Fortran integration checks.
Finished: the full project gate exited 0 with final line GATE GREEN using writable temporary tool caches. Compatibility/scope tests, scalar benchmark checks, reproducible generators and page checks passed; no library source changed.
