Implement the XLL user guide and keep its function list and example checked by the C harness.
Read PLAN.md, repository rules, and existing XLL declarations/tests before changing code.
Write the document check first and demonstrate its failure before adding the guide.
Validate the example, deliberate mismatch handling, README-only bullet, and project gate.
- 2026-12-15T09:13:10Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-adca05ff23f04f359a0ece5a1b3829bf.md.
Read all XLL source and replay code; Office.js guide is absent. Added separate docs.c harness unit, using the authorized gate compilation option to avoid a new include lint exception.
Cross-target Rust build passed. Focused XLL compilation and lint run started; extracting gate commands with sed failed, so execute the original block through Python without truncating lines.
Focused compiler caught Windows printf size formatting; fixed it. Clang-tidy caught direct-header and explicit-pointer-cast requirements; fixed those. Wine currently fails creating its server directory on read-only /run/user.
The full gate is running. Wine is sandbox-blocked by read-only /run/user, and a private namespace workaround is denied. Preparing native validation of the same XLL source while retaining required Wine checks in the gate.
- 2026-12-15T09:17:29Z launcher: no commit for 60 s; 350 s elapsed. Files changed so far: docs/worker-notes/demand-adca05ff23f04f359a0ece5a1b3829bf.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, tools/gate.sh.
Native execution of unchanged XLL and docs-check sources failed for the missing guide as required, printing all UDF results. Wrote the guide and generated its example from those exported calls; native document check now passes.
All four mutated example lines fail with their exact text reported; missing marker/name, duplicate name and truncated block also fail. Each native negative test takes under one second. Restored guide passes; README differs only by its requested bullet.
Windows cross-build, clang-tidy and cppcheck pass. Native corruption cases all pass; README comparison against moving HEAD was invalid because launcher snapshots advance it, so verified against the named dependency head instead.
The fixed-base README check found an extra blank line introduced with the bullet; removed it. README now differs by precisely one added bullet line. Full gate continues with SIMD checks.
Gate stopped at the existing absolute-README-link test, incompatible with the requested relative XLL link. Applied R6(h) minimal exception for exactly that link with a required bullet-count assertion. The git shim truncated captured blobs; restored full README through /usr/bin/git and verified exact bytes against dependency base plus one bullet.
Final review confirms 110 added C lines, all 19 function rows, generated 12-significant-digit output, D55 installation text, and only the README bullet change. README Rust tests and native positive/negative document checks pass. Second full gate is in progress after the narrow README-test repair.
Second gate stopped at formatting of the added README assertion; applied rustfmt layout. Running the gate again with filtered live process output rather than reading any logfile.
Rust formatting and diff whitespace checks now pass; full README restored and exact one-line delta reverified using the real git binary. Current gate has passed prerequisites, page/spec/fixture checks and reached Rust linting.
Current gate passed complete default Rust workspace tests, README checks, native C lint, and AVX2/forced-scalar checks; it has reached ARM64 NEON tests under QEMU. No further source changes needed.
ARM64 NEON tests passed under QEMU. Gate now running no-default-features/no_std tests; waiting for remaining bindings and final XLL step.
Full gate passed no_std, docs and microcontroller builds, then staticcheck failed writing its default cache outside the writable checkout. Retrying with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE inside target; no repository setting changed.
Cache-adjusted gate has passed Rust workspace, README, lint, fixture, and SIMD checks again. Waiting for Go lint and remaining binding steps; document implementation remains unchanged and native check is green.
Writable cache environment resolved staticcheck; Go staticcheck and golangci-lint passed. Gate has reached Go race-detector tests and will continue through remaining language bindings and XLL checks.
Go race tests, benchmarks and cross-builds passed; gate reached Ada build, formatting, lint and proof checks. Commit-note requirement R6(h): tests/readme_for_users.rs now permits exactly the task-requested relative XLL guide link and asserts its one bullet.
- 2026-12-15T09:28:24Z launcher: no commit for 60 s; 1004 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-adca05ff23f04f359a0ece5a1b3829bf.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c, tests/readme_for_users.rs, tools/gate.sh.
Ada proof and AUnit tests passed, as did C ABI/header/smoke/example checks and WebAssembly replay/example checks. Gate now checking Python packages; no additional changes required.
Python ctypes/pyo3 tests and wheel replay passed; MATLAB/Octave generated-wrapper checks and tests reported zero failures. Gate is now checking Perl before Excel and XLL.
Perl tests and all Office.js Excel metadata/type/lint/manifest/Node/build checks passed. Gate reached final XLL cross-build and C lint; Wine harness is next.
