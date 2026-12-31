Task: repair the five reported refurb findings in tools/sverif/mutation_scope.py.
Read repository rules and verification records before editing.
Keep behavior unchanged; run focused lint and regression checks, not the whole gate.
Reproduced all five refurb findings before editing; replaced environment unpacking with union and iteration lists with tuples.
Focused validation passed: Refurb, Ruff check and format, both fresh-point Rust tests, and mocked subprocess environment checks.
All five requested author post-check repairs are complete; the full gate remains reserved for factory merge tests.
