# Worker notes demand-d97cae9184e64c25a58587cdaaaf5e26

- Goal: fix refurb FURB173 finding in python/tests/test_pyo3_parity.py:62 (dict unpack merge -> dict `|`).
- Done: replaced `{**run_python(...), ...}` with `run_python(...) | {...}`.
- Next: run ruff/refurb check and python parity test if available; commit.
