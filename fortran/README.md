# Fortran binding of platesshells

This folder holds a Fortran module, `ricemath_platesshells`, that calls the C library of `capi/`
(header `capi/include/ricemath_platesshells.h`) through `iso_c_binding`. It is an fpm package:
`fpm.toml`, `src/` and `test/`.

## What is in it

- Every C function of the header, in the `double` and the `_f32` (`real(c_float)`) form, with the
  same name, for example `rm_platesshells_circular_uniform`.
- The plate and result types (`rm_platesshells_plate`, `rm_platesshells_result5`, and so on).
- The last argument `detail` is optional. Leave it out and the C library gets a null pointer.
- A function returns 0, or a code. `rm_platesshells_error_kind(code)` gives the kind, and
  `rm_platesshells_text(rm_platesshells_error_kind_name(code))` gives its name as a Fortran string.
- A bad input gives a code. The program does not stop.

## Build and test

Build the C library first: `cargo build --release -p ricemath-plates-shells-capi`. Then:

```
fpm test --link-flag "<repository>/target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm"
```

The replay test reads the file named by `RICEMATH_PLATES_SHELLS_RESULTS`. The gate makes it with
`cargo run -p ricemath-plates-shells-wasm --example fixture_results`. Each row is called through
the module, and the result bits, the status and the error field must equal the row. The error test
checks input that the library rejects. `tools/gate.sh` runs both (it needs `gfortran` and `fpm`,
in `$HOME/.local/rlang/bin` or on the PATH).

Nothing is published from this folder.
