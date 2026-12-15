Port the dome and Levy public functions to the native Ada generic library.
Read the plan, source methods, existing Ada helpers, and replay tests first.
Write tests before implementation and preserve Rust checks and operation order.
Keep code changes in ada/ and run the declared project gate.
- 2026-12-15T09:49:40Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-241130defe244ff2acbed7650ca54add.md. Tests now exercise all five fixture functions and mechanical properties; the build fails because the Dome and Levy packages do not yet exist.
- 2026-12-15T09:51:13Z launcher: no commit for 60 s; 186 s elapsed. Files changed so far: ada/tests/dome_levy_cases.adb, ada/tests/dome_levy_cases.ads, ada/tests/test_dome_levy.adb, ada/tests/test_runner.adb, docs/worker-notes/demand-241130defe244ff2acbed7650ca54add.md. Implemented both generic packages using the existing math helpers; formatting and compilation now check the public contracts and stable arithmetic.
The compiler found Ada syntax and body-order style issues; corrected unary negation and deferred the Levy sign calculation until coordinates pass validation. Both generic packages compile with warnings as errors. The AUnit run is checking all fixture rows in Float and Long_Float before final input-order coverage.
All five fixture replays and mechanical property checks pass in both precisions. Added the Rust invalid-input cases, including nonfinite values and validation precedence. The complete AUnit suite passes, including all ported input-order cases. The full project gate is now running; source and tests remain within the row line limit.
- 2026-12-15T09:57:11Z launcher: no commit for 61 s; 543 s elapsed. Files changed so far: ada/src/ricemath_plates_shells-dome.adb, ada/src/ricemath_plates_shells-dome.ads, ada/src/ricemath_plates_shells-levy.adb, ada/src/ricemath_plates_shells-levy.ads, ada/tests/dome_levy_cases.adb, ada/tests/dome_levy_cases.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-241130defe244ff2acbed7650ca54add.md. Final AUnit replay and Rust property/input tests pass in 2.33 seconds; the full gate has reached the Rust repository tests after passing initial lint steps.
The full gate continues through repository verification tests; all completed checks pass. No fixture or shared implementation changes were needed. Rust verification and doctests pass; the gate is now checking SIMD and platform builds. Ada fixture replay remains green.
SIMD checks pass. The full gate has reached ARM64 validation; the implementation is complete and only the remaining gate steps are pending. ARM64 tests pass; no_std host tests are in progress. The Ada suite already passed for both generic instances.
The no_std host suite passed, including independent mechanics checks. Waiting for the remaining build and binding gate steps. The gate stopped at staticcheck because its default cache is read-only. Rerun with XDG, staticcheck and golangci caches under target/; no source change is needed.
The gate retry is running with writable caches under target/. No implementation changes were made after the passing Ada suite. The retry passes the initial checks and Rust fixture tests again. Writable cache paths are process environment only; repository configuration is unchanged.
The cached gate retry has passed Rust verification and reached ARM64 again; no numerical failures have appeared.
Staticcheck and golangci-lint pass with zero issues using the writable caches. The gate is running Go race tests before the Ada checks.
Go race tests and cross builds pass. Ada build and formatting pass; gnatcheck is unavailable and the gate skips it. The proof step is running.
Ada proof and all nine AUnit groups pass inside the gate, including Dome and Levy. C and WebAssembly checks pass; Python binding checks are next.
Python reports 87 passed and 3 skipped. Octave replayed 11130 fixture rows with no differences. Wheel and add-in gate checks remain.
Wheel, Perl and Excel replay tests pass. The gate has reached the Windows XLL build; the Ada changes remain fully validated.
The gate reached the XLL harness, then Wine failed on a read-only runtime directory. Rerun with XDG_RUNTIME_DIR under target/, alongside the writable caches.
Final gate retry is running with writable cache and Wine runtime directories. Source, configuration and fixtures are unchanged by these environment fixes.
The final retry passes Rust, SIMD and ARM64 again and is progressing with cached builds toward the remaining integration checks.
The final retry passes Go, Ada, C and WebAssembly checks. It is completing Python and add-in tests before repeating the Wine harness.
Python, Octave and wheel checks pass again; Perl and Excel checks lead into the final Wine harness.
Wine still tries /run/user/1000/wine although the gate explicitly supplies a runtime directory under target/. Checking that directory permissions permit a checkout-only fix.
