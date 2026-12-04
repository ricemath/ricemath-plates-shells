# Worker notes PLATES-PYTHON-4
- Plan: add test_threads.py, test_example.py, python/examples/example.py, docs/python.md; edit README, CHANGELOG, PLAN.
- Why: thread proof and checked user doc for the Python package.
- cargo is on ~/.cargo/bin but the sandbox denied running it: no library build, no pytest run, no gate run.
- Wrote all files; ruff check (select ALL) and ruff format pass. Python doc block copied from the C block.
- Last line: untested by pytest and gate (cargo denied).
