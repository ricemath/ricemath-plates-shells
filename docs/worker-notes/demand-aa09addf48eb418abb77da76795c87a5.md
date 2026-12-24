Plan: add Measured, result records and uncertain overloads to csharp/, following the Java binding (java/.../Uncertain*.java).
Call the C _propagate functions; replay tests/data/uncertain_reference.tsv; add README and guide section.
Done: csharp/src/Uncertain.cs, PlatesShells.Uncertain.cs, Native.Uncertain.cs, tests/UncertainChecks.cs, README section, guide row, CHANGELOG.
Tests: csharp test program passes (76 reference rows); check_pages ok. Next: run tools/gate.sh.
- 2026-12-24T01:37:57Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: CHANGELOG.md, csharp/README.md, csharp/src/Native.Uncertain.cs, csharp/src/PlatesException.cs, csharp/src/PlatesShells.Uncertain.cs, csharp/src/PlatesShells.cs, csharp/src/Uncertain.cs, csharp/tests/Program.cs, csharp/tests/UncertainChecks.cs, docs/guide/numbers-with-an-uncertainty.md, docs/worker-notes/demand-aa09addf48eb418abb77da76795c87a5.md.
