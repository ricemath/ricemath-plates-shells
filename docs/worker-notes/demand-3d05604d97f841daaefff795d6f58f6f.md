I will reproduce the retained XLL harness failure and inspect its torus sample against the C ABI.
I will preserve all UDF registration and fixture replay checks and make the smallest supported correction.
I will run the focused XLL checks and the declared full gate, recording their results here.
The shared four-argument sample has a=3 and r0=2.5, violating the torus r0>a domain; focused gate steps are running to reproduce the failure before correcting the sample.
Corrected only the harness sample dimensions (a=2.5, r0=3); both ellipsoid and torus samples now satisfy their domains, with expected bits still obtained from C calls.
The focused XLL build and static checks passed; Wine could not start because its server directory under /run/user/1000 is read-only. Namespace isolation is unavailable; the full gate is running with the correction.
Full gate prerequisite tests (106), Rust clippy, lint-standard checks, fixtures and specs have passed so far; the corrected focused harness is rebuilding with the unchanged replay checks.
Corrected XLL sources pass mingw -Werror, clang-tidy and cppcheck. The full gate continues through language-binding checks; Wine remains blocked by the sandbox runtime directory permission.
- 2026-12-15T08:49:51Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: ada/src/ricemath_plates_shells-annular.adb, ada/src/ricemath_plates_shells-annular.ads, ada/tests/annular_cases.adb, ada/tests/annular_cases.ads, ada/tests/test_annular.adb, ada/tests/test_runner.adb, docs/worker-notes/demand-3d05604d97f841daaefff795d6f58f6f.md, excel-xll/tests/harness.c.
The full gate is still running; native C confirms the old torus sample returns 769 and both corrected samples return 0. No further code changes are needed for the retained finding.
The full gate is still running; native C confirms the old torus sample returns 769 and both corrected samples return 0. No further code changes are needed for the retained finding.
The full gate is still running; native C confirms the old torus sample returns 769 and both corrected samples return 0. No further code changes are needed for the retained finding.
The full gate is still running; native C confirms the old torus sample returns 769 and both corrected samples return 0. No further code changes are needed for the retained finding.
The full gate is still running; native C confirms the old torus sample returns 769 and both corrected samples return 0. No further code changes are needed for the retained finding.
