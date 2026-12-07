# demand-619fc13bf686457aba84d96d1df5cea5
Goal: fix gate findings for pyo3 package (PLATES-PYTHON-PYO3-PYRMPLATESSHELLS-1).
Plan: make python/pyo3/Cargo.toml [lints] workspace=true only (or match gate rule), remove noqa in python/tests/test_pyo3.py, run tools/gate.sh until GATE GREEN.
- moved pyo3 lint tables to [workspace.lints.*] + [lints] workspace=true; removed noqa comments. Next: build + gate.
