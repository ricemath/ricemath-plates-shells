Plan: add Measured, result records and uncertain overloads to csharp/, following the Java binding (java/.../Uncertain*.java).
Call the C _propagate functions; replay tests/data/uncertain_reference.tsv; add README and guide section.
Done: csharp/src/Uncertain.cs, PlatesShells.Uncertain.cs, Native.Uncertain.cs, tests/UncertainChecks.cs, README section, guide row, CHANGELOG.
Tests: csharp test program passes (76 reference rows); check_pages ok. Next: run tools/gate.sh.
