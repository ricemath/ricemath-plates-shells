Implement the authorized Java jar packaging, bundled native loader, and Maven release workflow.
Read the plan and existing binding first; preserve the core API and platform matrix.
Add focused Java checks and offline gate validation, then run the project gate.
No publishing, tags, remote writes, or fixture changes.
Added failing loader normalization tests, then implemented normalized resource paths and shutdown cleanup; Maven metadata is in place.
Added the five-runner native/package/replay workflow, tag-only Central publishing, metadata validation, and offline jar replay in the gate. Next: focused loader and workflow tests.
127 Node workflow/metadata checks passed. The unsupported-architecture probe initially reached FFM before the loader; changed it to call the loader directly. Focused loader tests now rerun before the full gate.
Focused loader checks passed, including cleanup and unavailable-platform diagnostics. All 127 Node checks passed; workflow YAML parses. Full gate is running through core and binding checks.
Review confirmed YAML structure and native runner parity. Made metadata regression checks version-independent and added shell syntax validation for the runner JDK helper; the full gate continues.
Full gate passed core tests and ARM64 SIMD checks. Corrected reverse-order delete-on-exit fallback registration during review; the Java gate step will compile and check the final loader.
The full gate stopped at staticcheck because its default cache is outside the writable checkout. Rerunning with XDG/Go lint caches under target; no gate requirement is weakened. Maven offline packaging also needs a writable local cache.
Maven offline validation parsed the project but cannot package because Maven plugins are not cached; no downloads attempted. Added process-exit cleanup and missing-platform loader checks to all five CI replay runners.
The cache-local gate rerun is progressing; Maven packaging is deferred to CI because the offline Maven source plugin is absent. All Maven metadata and workflow regression checks remain green.
Gate rerun passed staticcheck with writable caches and is checking the remaining bindings. No source, fixture, or dependency changes were needed for the environment failure.
Java gate passed: bundled-jar replay reported JAVA GREEN (53 C exports, f64/f32 fixtures, expanded plate cases, callbacks and threads). Loader normalization, extraction cleanup, and missing-platform tests passed.
Java jar replay, loader tests, user-page examples and Javadoc all passed in the full gate. C, WebAssembly and Python checks also passed; gate is now running Perl and the remaining wrappers.
- 2026-12-22T23:53:08Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/maven.yml, docs/worker-notes/demand-7f362ea4715f4ef9aeabd80af0c0ca04.md, java/README.md, java/check_pom.py, java/ci-jdk.sh, java/pom.xml, java/src/main/java/com/ricemath/platesshells/NativeLibrary.java, java/src/test/java/com/ricemath/platesshells/LoaderTest.java, tools/gate.sh.
Gate passed Java Javadoc, C, WebAssembly, Python, Perl and Excel checks. XLL Wine checks are running; the long checkout causes Wayland socket warnings, which are being monitored through command output.
Completed: full project gate exited 0 and ended GATE GREEN with caches redirected under target. Bundled Java replay and loader cleanup/error tests passed; 127 Node checks passed. Maven packaging and real-platform CI remain unexecuted locally because Maven plugins are not cached offline. No publish, tag, push, or fixture edit was performed.
