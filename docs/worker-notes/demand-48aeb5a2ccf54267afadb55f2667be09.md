Implement assistant descriptions and search questions from the documented Python API.
Keep the supplied checker intact except for repository-specific record handling and lint needs.
Verify examples, search ranking, package resources, and the focused gate steps.
The full gate is reserved for the factory, as required by the session instructions.
The package-resource test fails as expected before the catalog exists; the C library built successfully.
The supplied checker passes ruff after adding dataclass serialization and geometric callback construction.
- 2026-12-31T12:35:02Z launcher: no commit for 79 s; 232 s elapsed. Files changed so far: docs/worker-notes/demand-48aeb5a2ccf54267afadb55f2667be09.md, python/tests/test_assistant.py, tools/check_assistant.py.
Wrote all 27 descriptions and one plain-language search question per function, using documented inputs and SI units.
Examples will be generated through the compiled C binding; next verify search failures and resource packaging.
All 27 searches and examples pass; inspected every generated result, including equal sphere forces, 2:1 cylinder forces, and prescribed pipe-end moment/shear.
Corrected spreadsheet aliases to match the existing add-in identifiers; source resource comparison and ruff pass.
Building the wheel offline to check its resource after installation; the new gate part runs both checker modes and the installed-resource test.
Offline wheel build succeeded and explicitly included assistant.json. Installing into an isolated virtual environment for the resource comparison.
The focused source tests and both relevant ruff configurations pass. Basics initially needed the ignored bibliography output; bibliography --check generated it and Basics now passes.
Installed-wheel resource test passed in isolation (1 test, 0.05 seconds); catalog and installed copy are byte-identical.
Final focused verification runs the new gate part itself, both checker modes, source resource/build settings tests, ruff, formatting, parts, Basics, user-text and diff checks. Full gate remains for the factory as instructed.
Complete: the new gate part passed (27 functions, 27 questions, installed resource test); both source tests passed in 0.04 seconds. All focused lint, formatting, parts, Basics, user-text and diff checks passed. No full gate was run.
