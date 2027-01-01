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
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
