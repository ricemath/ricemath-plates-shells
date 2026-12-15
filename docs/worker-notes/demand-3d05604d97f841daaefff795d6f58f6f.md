I will reproduce the retained XLL harness failure and inspect its torus sample against the C ABI.
I will preserve all UDF registration and fixture replay checks and make the smallest supported correction.
I will run the focused XLL checks and the declared full gate, recording their results here.
The shared four-argument sample has a=3 and r0=2.5, violating the torus r0>a domain; focused gate steps are running to reproduce the failure before correcting the sample.
Corrected only the harness sample dimensions (a=2.5, r0=3); both ellipsoid and torus samples now satisfy their domains, with expected bits still obtained from C calls.
The focused XLL build and static checks passed; Wine could not start because its server directory under /run/user/1000 is read-only. Namespace isolation is unavailable; the full gate is running with the correction.
Full gate prerequisite tests (106), Rust clippy, lint-standard checks, fixtures and specs have passed so far; the corrected focused harness is rebuilding with the unchanged replay checks.
Corrected XLL sources pass mingw -Werror, clang-tidy and cppcheck. The full gate continues through language-binding checks; Wine remains blocked by the sandbox runtime directory permission.
