# Worker notes: PLATES-PYPI-NAME-PYRMATH

- Plan: run the task's rename script (git mv of pyrm* paths, then perl over tracked files that name the old prefix).
- Then add the gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step.
- Then run tools/gate.sh and check that the last line is GATE GREEN and the wheel step is not SKIPPED.
