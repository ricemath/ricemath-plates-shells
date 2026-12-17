# Worker notes: PLATES-X45-SERIES-CONVERGENCE-HELPER-PY (demand-d97cae9184e64c25a58587cdaaaf5e26)

- Plan: the Python bindings already exist (python/pyrmathplatesshells/_series.py). Review failures are gate failures: ruff lint (noqa, 27 errors), pytest collection errors (test_pypi_docs, test_readme, test_threads, test_replay import), and a rustfmt diff in the pyo3 crate.
- Step 1: run tools/gate.sh and read the first real failure.
- Step 2: fix the smallest set of lint/format/import problems, without changing the series semantics.
- Step 3: rerun the gate; it must end with GATE GREEN.
