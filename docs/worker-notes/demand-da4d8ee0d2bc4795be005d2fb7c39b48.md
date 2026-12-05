I will inspect the two arithmetic mutations and add focused regression tests.
I will use existing fixtures or exact mathematical identities as references.
I will verify each mutation fails, restore production code, and run the project gate.
Only the authorized tests and mutation report will change, plus this required work record.

Mutation run started; CodeGraph has no indexed Rust symbols, so named source files were read directly.
Added a bitwise log-ratio regression using the exact increment above 3, plus Levy fixture replay.
Focused tests pass (2 tests, 0.29 s total). Levy survivor is division by a sign of exactly plus or minus one; documented as equivalent.
Focused clippy passed with warnings denied; checking the single Float mutation against the new test while the original full sweep continues.
Formatting and focused clippy passed. Full gate started; initial mutation sweep and targeted Float check are still running.
The targeted mutation survived: y=3 stayed inside both branch bounds. Scaled the adjacent pair by exact powers of two so y+2 rounds to y; rerunning the focused check.
Verification continues: total_mutants=117, caught=98, missed=1, timeout=0, unviable=18; waiting for mutation sweep and gate results.
Verification continues: total_mutants=150, caught=126, missed=1, timeout=0, unviable=23; waiting for mutation sweep and gate results.
Verification continues: total_mutants=177, caught=150, missed=1, timeout=0, unviable=26; waiting for mutation sweep and gate results.
Verification continues: total_mutants=203, caught=176, missed=1, timeout=0, unviable=26; waiting for mutation sweep and gate results.
Verification continues: total_mutants=2, caught=1, missed=0, timeout=0, unviable=1; waiting for mutation sweep and gate results.
Verification continues: total_mutants=31, caught=22, missed=0, timeout=0, unviable=9; waiting for mutation sweep and gate results.
Verification continues: total_mutants=62, caught=50, missed=0, timeout=0, unviable=12; waiting for mutation sweep and gate results.
Verification continues: total_mutants=96, caught=80, missed=0, timeout=0, unviable=16; waiting for mutation sweep and gate results.
Verification continues: total_mutants=129, caught=109, missed=0, timeout=0, unviable=20; waiting for mutation sweep and gate results.
Verification continues: total_mutants=163, caught=138, missed=0, timeout=0, unviable=25; waiting for mutation sweep and gate results.
Verification continues: total_mutants=194, caught=168, missed=0, timeout=0, unviable=26; waiting for mutation sweep and gate results.
Verification continues: total_mutants=223, caught=197, missed=0, timeout=0, unviable=26; waiting for mutation sweep and gate results.
Final mutation sweep: 226 tested, 199 caught, 1 equivalent survivor, 26 unviable, 0 timeouts. Initial gate stopped at read-only staticcheck cache; rerunning with writable cache under target.
Mutation verification is complete; final gate continues with writable caches under target.
Gate run completed; reviewing its exit status and final output before handoff.
Complete: final gate exited 0 with GATE GREEN using writable target caches; Float mutant caught, Levy sign mutation proved equivalent, no production source changed.
