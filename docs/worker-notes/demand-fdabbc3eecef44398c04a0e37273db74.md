I will inspect the existing Ada implementation and the reported line-budget failure.
I will reduce duplication and keep the fixture reader, float helpers, and replay behavior.
I will run the Ada checks and the declared project gate before handing in the change.
- 2026-12-15T00:36:20Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-fdabbc3eecef44398c04a0e37273db74.md.
The first reduction passes all nine AUnit tests; more shared test setup is needed to reach 400 lines. The existing libm provenance question remains unresolved.
Shared replay cases now test both precisions across exact, inside-bound, outside-bound, short-result, and wrong-error modes. All five AUnit groups pass after consolidating setup.
The implementation is below the reported 400-line net budget. Required reader and replay cases pass; the redundant plate evaluator and ancillary callback-exception test were replaced by shared replay modes. Next: full project gate.
The net Ada change is 396 lines against dependency head 6f09d8869a7b15ca678fc271e0d41eb98490f508. AUnit passes in 0.52 seconds; the full gate is running. The SPARK aspect is set on both the test spec and body.
Restored unrelated test-runner formatting from the dependency baseline, reducing the Ada delta to 388 lines. The gate has passed fixture integrity, Rust lint, and specification checks so far.
The full gate stopped at staticcheck because its default cache is read-only. Retry with XDG_CACHE_HOME under target/. The final Ada net delta is 387 lines (correcting the previous count).
Restoring the test-runner import puts the final Ada delta at 388 lines. The rebuilt AUnit suite passes in 0.53 seconds. The retry has passed Rust tests and reached the Go checks.
- 2026-12-15T00:42:54Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: ada/tests/fixture_tests.adb, ada/tests/fixture_tests.ads, ada/tests/fixtures.adb, ada/tests/fixtures.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-fdabbc3eecef44398c04a0e37273db74.md.
The gate passed Ada build, formatting, proof, and AUnit; gnatcheck is unavailable and was skipped. Python tests and wheel replay passed; Perl checks are running.
Finished: the final Ada delta is 387 lines, AUnit passes after the final formatting edit, and the full gate exited 0 with GATE GREEN. Native libm helpers and Rust-bit tests still require the existing owner provenance decision in NEEDS_OWNER.json.
