Implement the Ada circular plate API from the Rust definition and existing Ada helpers.
Read the project plan and provenance, then write fixture replay and property tests first.
Keep changes in ada/ except this required progress record.
Run focused Ada tests and the configured project gate; record any limitations.
The merged circular package and tests are already present. Checking their current build before adding missing regression coverage.
Added near-edge accuracy, exact edge, signed/zero load, per-precision overflow, and negative-infinity error-order regressions to the existing Ada test.
The expanded AUnit suite passes for Float and Long_Float. The library format check and full configured gate are running.
The full gate passed prerequisite, fixture integrity, spec, Rust formatting, and Clippy checks; it is continuing through language bindings.
No gate failures so far. C, JavaScript, Python, shell lint and the Go HOME regression passed; the wider Rust tests are running.
Waiting for the full gate Rust test build; the focused Ada suite and format check remain green.
Rust tests, including circular fixtures and the near-edge/overflow regressions, passed. The gate continues through remaining configurations and bindings.
The Rust workspace and doctests passed. The gate is now checking SIMD configurations before the language ports.
SIMD x86 checks passed; ARM64 QEMU and the remaining gate steps are running. No source correction has been needed.
ARM64 QEMU batch tests passed in all configurations. The gate is checking no_std mode next.
- 2026-12-15T06:06:19Z launcher: no commit for 60 s; 491 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, AGENTS.md, CHANGELOG.md, Cargo.toml, ada/tests/test_circular.adb, docs/worker-notes/demand-cfc683e6b38c452f97aedfb3f50c3c70.md, spec/batch.yaml, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/aarch64.rs.
The no_std gate build is still running; all completed checks remain green.
The gate stopped at Go staticcheck because its default cache is read-only. Retry with XDG_CACHE_HOME under target/; no project code change is needed.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Continuing the full gate with a writable cache; monitoring its output for completion or failures.
Completed: full gate exited 0 with final line GATE GREEN using XDG_CACHE_HOME under target/. Ada build, format, proof step and all AUnit tests passed; gnatcheck was unavailable and skipped. The existing circular API needed no source correction; added regression coverage is complete.
