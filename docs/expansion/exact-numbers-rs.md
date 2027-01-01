# Exact numbers in the Rust source

An exact number has no measurement in it. It is rounded to the float type one time only.

- a. A fraction is two integers and one division (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. For 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow`.
- e. A mathematical constant comes from `core::f64::consts`, or it is one constant with 17 significant digits and its formula in a comment.
- f. A power of ten is `1eN` with N of 0 or more; divide instead of a negative power (`x / 1e7`).
- g. A measured, fitted or chosen number is written as the source prints it, with the mark `cited`.

## Marks

- `// cited: <source>`, or lines between `// cited-begin: <source>` and `// cited-end`.
- `// exact-ok: <reason>`: only a tolerance or a limit of an algorithm.
- Lines between `// exact-ok-begin: <reason>` and `// exact-ok-end`: only a table of constants of rule e.

A mark with no text stops the check. Code after a line `#[cfg(test)]` is not read.

## Scope

`tools/exact_scope.txt` has 23 files. Generated files are not in it. Files that the check refuses stay out
until a later task corrects them:

- `src/uncertain.rs`: 1 refused literal.
- `src/numeric_slope.rs`: 4 refused literals (`1e-3`, `1e-4`: negative powers of ten, rule f).
