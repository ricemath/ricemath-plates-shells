Plan: read the committed task files and Python test setup.
Then declare the runtime export names in the pyo3 stub and compare `__all__` without mypy.
I will check the three allowed files against the base and run focused Python checks only.
Focused pytest: 1 passed, 7 skipped because the compiled pyo3 module is unavailable; the first local sort check used raw ASCII and failed because it puts uppercase names before underscore.
Next I verified the list with the repository's existing case-insensitive name ordering; inspect diff and report the skipped runtime parity limit.
