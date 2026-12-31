# Language coverage

Each language folder of this library should have the same functions as the C header. A function
that a language does not have yet is in the list `tools/language_gaps.txt`. A function that a
language cannot have, or has with another name, is in the table below with the reason. The check
`tools/check_language_functions.py` reads the table and the list.

| language | function | reason |
| --- | --- | --- |
| excel | series_sum_aitken | Requires a callable term; worksheet arguments cannot pass a callback across the add-in and WebAssembly boundary. |
| excel | series_sum_st | Requires a callable term; worksheet arguments cannot pass a callback across the add-in and WebAssembly boundary. |
| excel-xll | series_sum_aitken | Requires a C term callback and context pointer; worksheet cells cannot supply native function pointers. |
| excel-xll | series_sum_st | Requires a C term callback and context pointer; worksheet cells cannot supply native function pointers. |
