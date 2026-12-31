# Excel add-in

The Office.js custom functions call the WebAssembly wrapper. See the
[Excel guide](../docs/excel.md) for installation, worksheet names and examples.

`series_sum_aitken` and `series_sum_st` require a callable term. Worksheet
arguments cannot pass a callback across the add-in and WebAssembly boundary.
These exclusions are recorded in [language coverage](../docs/language-coverage.md).
