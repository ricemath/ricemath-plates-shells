Implement the approved double-only Perl series convergence bindings and checked documentation.
Read the plan and existing ABI first, then start with a failing Perl test.
Keep callbacks alive through each C call and rethrow callback failures after returning to Perl.
Run focused Perl tests and the full project gate; leave Rust, C, and fixtures unchanged.
Added reference, invalid-input, callback-failure and nested-call tests; first run checks missing exports.
Implemented lexical FFI closures and double-only exports; added user entries, function lists and executable documentation checks.
Focused tests and checked examples pass; correcting lint findings before full gate.
Perl lint fixes complete; full gate is running. Investigating shutdown warnings from focused tests.
Confirmed reference and docs tests pass in seconds, with Perl critic clean. Gate is still in prerequisite tests.
Shutdown warnings also occur in the unchanged smoke test. Added uint32 range/truncation rejection so Perl cannot silently wrap max_terms.
Validation remains within the authorized scope; no Rust, C, fixture or gate changes were needed.
Gate passed workspace tests and is continuing across native targets and language checks; focused Perl tests remain green.
Confirmed native series errors have status 1 and unknown position; Perl-only range errors now follow that convention.
Focused tests pass after matching native error status; page and fixture integrity checks pass. Full gate continues.
Full gate has passed workspace and cross-architecture SIMD checks and reached no_std checks; no additional scope changes.
Review confirmed both exported signatures and documentation example checks; waiting for remaining gate stages.
Gate stopped at staticcheck: its default cache is read-only in this sandbox. Rerun unchanged gate with XDG and Go lint caches in /tmp.
Completed remaining f64 Rust property coverage: overflow, NaN tolerance, harmonic caveat, growing-series exhaustion and Aitken zero denominator.
The expanded focused series test passes; gate rerun uses writable temporary caches and is progressing.
Gate rerun remains active with writable caches; final focused series coverage is 69 passing assertions.
Go lint passed with zero issues after cache redirection; remaining gate stages continue.
