I will improve the existing Rust user page and preserve its correct technical content.
I will read the plan, provenance rules, shared function descriptions, and page checks first.
I will add function details and execute README examples to generate their printed results.
I will update the page tests and run focused tests and the declared project gate.
Read the plan and shared page text. Added criteria tests for the new order and complete per-function sections before changing the README.
- 2026-12-13T23:31:12Z launcher: no commit for 61 s; 154 s elapsed. Files changed so far: docs/worker-notes/demand-b7a184ac48534dcca2a850d9af21f49c.md, tests/readme_for_users.rs.
- 2026-12-13T23:32:15Z launcher: no commit for 61 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-b7a184ac48534dcca2a850d9af21f49c.md, tests/readme_for_users.rs.
The new page tests failed against the old README as expected. Built all 20 function sections from the shared descriptions and actual Rust signatures; page check passes. Next, execute the examples and capture their output.
README now passes the shared page checker. Updated guide checks for absolute links and added a single compilation test that extracts all README examples and compares stdout.
Executing all README programs in one Rust compilation; output blocks are generated from stdout rather than entered by hand. Focused tests now cover page structure, complete function sections, guide links, and executable examples.
Captured real output for all 23 examples. Focused tests found a removed guide anchor and a library-discovery assumption; restored the anchor and made the runner discover actual build artifacts. Started the full project gate.
All 26 focused tests pass, including all 23 extracted programs in about four seconds. Clippy found naming, formatting, and function-length issues in the new runner; split it into small helpers without lint exceptions.
Regenerated the example outputs after making the cylinder result readable. The focused tests had passed; the final lint and full gate are now running after the runner refactor.
Clippy now passes without exceptions. The full gate has passed page, formatting, source, and C/JavaScript/Python lint checks. Final documentation review corrected the cylinder error names to m0 and q0.
Final review is complete. Source and dependency files remain unchanged. The full gate is running the Rust workspace tests after all lint checks passed.
The gate has passed the README structure tests and is continuing through the existing workspace regression tests; no additional edits are needed.
The full Rust workspace tests and doctests passed. The gate is now checking no_std mode and will continue through the language bindings.
The gate passed Rust, no_std, rustdoc, and embedded builds, then staticcheck failed because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME in writable /tmp.
The gate retry is running with a writable tool cache. No repository configuration or source changes were needed for the cache issue.
The gate retry passed Rust validation again and has reached Go checks with the writable cache; waiting for the remaining binding checks.
Go staticcheck, golangci-lint, race tests, and benchmarks passed with the redirected cache. The gate is cross-building the remaining targets.
The gate passed Go cross-builds, then the environment git shim returned an invalid archive. Verified that /usr/bin/git can read and archive the checkout. Rerunning the unchanged gate with real Git selected through a temporary PATH entry.
The gate is rerunning with writable caches and the installed Git executable. All task changes remain limited to the README, provenance, documentation tests, and required work notes.
The final gate run continues after passing the page checks and extracted-example tests again. Waiting for the remaining unchanged project checks.
The final gate passed standalone Go checks and C header, symbol, smoke, and documented-example checks. WebAssembly and the remaining bindings are being checked.
WebAssembly replay and its documented examples passed. The gate is building the Python extension and checking its existing package tests.
Python extension lint passed; its release build is still running. The requested page and tests are complete, with full-gate verification remaining.
Python tests passed (84 passed, 3 skipped). The gate is checking the built wheel and the remaining Perl binding steps.
The built Python wheel passed its eight replay tests. Perl syntax and lint checks passed; its existing test suite is running.
Complete: all 20 API sections and 23 executable README examples are documented and checked. The full unchanged project gate exited 0 and ended with GATE GREEN, using a writable temporary cache and system Git.
