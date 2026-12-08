# Worker notes: PLATES-PYPI-NAME-PYRMATH

- Plan: rename the package folder with git mv, then rewrite the old prefix in tracked files with perl.
- Added the gate step `Python: package name prefix is pyrmath` before the first Python lint step.
- Gate run 1: the rename is done; the gate failed only on this notes file (it named the old prefix). Fixed the notes.
- Next: rerun the gate and check GATE GREEN and the wheel step.
