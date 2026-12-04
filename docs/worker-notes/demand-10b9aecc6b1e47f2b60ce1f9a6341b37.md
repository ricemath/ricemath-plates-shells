Implement the authorized Perl FFI loader, records, errors and first nine functions.
Read PLAN.md and repository rules before implementation; preserve scope and provenance.
Write failing Perl tests first, verify C ABI and compare results with Rust core output.
Run focused Perl validation and tools/gate.sh; report any unavailable checks.
Confirmed all required C exports exist; wrote native-bit replay tests before implementation and started the existing Rust reference runner.
The populated native replay fails on the scaffold as required. Implemented table-driven calls, ABI records and error subclasses; correcting pointer record types after the first focused run exposed a by-value ABI mismatch.
Native-bit comparisons now pass for two inputs per function and precision; error cases check class, status, kind, field and position. Resolving Perl lint findings and shutdown lifetime warnings before the full gate.
Focused suite passes 271 checks in less than one second. Lint now needs only a final return adjustment; investigating optional-library shutdown warnings and adding loader/detail-mask coverage before running the complete gate.
