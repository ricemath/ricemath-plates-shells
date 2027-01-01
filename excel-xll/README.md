# Excel XLL

The native Windows add-in calls the C library. See the
[XLL guide](../docs/excel-xll.md) for installation, worksheet names and examples.

`=PLATESSHELLS.VERSION()` returns the linked C library version as text and takes
no arguments. The loader harness compares it with `rm_platesshells_version()`
and checks its registration and repeated calls.

`series_sum_aitken` and `series_sum_st` require a C term callback and context
pointer. Worksheet cells cannot supply native function pointers. These exclusions
are recorded in [language coverage](../docs/language-coverage.md).
