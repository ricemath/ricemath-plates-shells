# X45: series convergence helper (Rust crate)

Task PLATES-X45-SERIES-CONVERGENCE-HELPER-RS. Owner request 2026-12-15. Source of the request:
`PLAN.md` (Adjustments, item 2): "A convergence helper is later."

## Search result (before the change)

A search of `src/` for convergence, Aitken, Richardson, Shanks, Wynn and epsilon found no series
convergence helper. The only hits were `EPSILON` (the machine epsilon in `src/float.rs`). So the
helper was missing and was built.

## Built (crate `ricemath-plates-shells`, module `convergence`)

| Function | Signature | Method |
|---|---|---|
| `series_sum_st` | `pub fn series_sum_st<T: Float, F: FnMut(u32) -> T>(max_terms: u32, rel_tol: T, term: F) -> Result<(T, u32), Error>` | ST: partial sums, stop when `\|term(k)\| <= rel_tol * \|sum\|` |
| `series_sum_aitken` | `pub fn series_sum_aitken<T: Float, F: FnMut(u32) -> T>(max_terms: u32, rel_tol: T, term: F) -> Result<(T, u32), Error>` | A2: Aitken delta-squared on the last three partial sums; stop when two successive values agree to `rel_tol` |

Both return the sum and the number of terms used. Both take `max_terms >= 1` (ST) or `>= 3` (A2),
`rel_tol` finite and greater than 0, and give an error for a non-finite term or sum, or when no stop
rule holds within `max_terms` terms. Units: dimensionless. Both methods are provided because they
differ: ST stops on the size of the last term and is not a divergence test; A2 accelerates
alternating series and is exact for a geometric sequence of partial sums.

Module doc and each function have units, valid range, citation (Aitken 1926, read: none) and an
example. The doc examples run under `cargo test`.

Tests: `tests/convergence.rs` (11 tests). Reference values and their sources:
- geometric series, sum of r^k = 1/(1-r) (elementary identity, r = 1/2 gives 2);
- Basel series, sum of 1/j^2 = pi^2/6 (Euler, 1734), checked with the tail bound 1/n;
- Leibniz series, sum of (-1)^k/(2k+1) = pi/4 (Gregory-Leibniz), checked with the first omitted term.

These are closed forms, not mpmath values. No fixture was generated and no value was typed as a
fixture. A test records that ST stops on the harmonic series (a divergent series), so ST is not a
divergence test.

## Left out (with the reason)

- Richardson extrapolation, Wynn epsilon and Shanks transformations: not built. The task asks for
  published methods that differ significantly; two (ST and A2) are provided, which meets that. The
  other methods need a source text to be read, and no such text is on this machine (`read: none`).
- Automatic convergence for the Navier double series and the Levy series: not built. The plate
  functions take `terms` from the caller (PLAN.md, adjustment 2), and this helper is not wired into
  them. Wiring it in would change those functions' signatures, which the owner did not ask for.
- Data tables with an unclear licence: none were added.

## For later tasks (other languages)

The function names above are the names to carry over: `series_sum_st` (method ST) and
`series_sum_aitken` (method A2). The semantics are the ones in the module doc of `src/convergence.rs`.
The divergence caveat applies to every port.

## Go port (PLATES-X45-SERIES-CONVERGENCE-HELPER-GO)

`go/convergence.go` ports both functions as `SeriesSumST` and `SeriesSumAitken` with the same stop rules and error checks; tests are in `go/platesshells_test.go` (closed forms only). The divergence caveat applies.

## Bindings (C and wasm)

- C: built. `capi/src/convergence.rs` exports `rm_platesshells_series_sum_st` and
  `rm_platesshells_series_sum_aitken`, declared in `capi/include/ricemath_platesshells.h`, with a
  C callback for the term. `capi/tests/convergence.rs` checks that the C results equal the Rust results bit for bit.
- Python: built (PLATES-X45-SERIES-CONVERGENCE-HELPER-PY). `python/pyrmathplatesshells/_series.py`
  wraps `rm_platesshells_series_sum_st` and `rm_platesshells_series_sum_aitken` through ctypes and
  exports `series_sum_st` and `series_sum_aitken`, with the same signatures as the Rust functions
  but with a Python callable as the term. Tests: `python/tests/test_series.py` (closed forms, and the
  term-exception path). A Python exception in the term is re-raised after the native call.
- wasm and JavaScript/TypeScript: deferred (owner answer, rule R5(f)). A term is a function, and a
  JavaScript callback across the wasm boundary is a design choice that no standing rule settles.
  Rust and C stay the bindings for these two functions.

Deferred to wasm (not exported): series_sum_st, series_sum_aitken.

The guard test `tests/convergence_bindings.rs` fails if this list changes or if `wasm/src/lib.rs`
exports one of these functions.

## Ada and Perl (PLATES-X45-SERIES-CONVERGENCE-HELPER-ADAPL)

Split into two rows: an Ada row scoped to `ada/` and a Perl row scoped to `perl/`.
Ada: built (PLATES-SERIES-SUM-ADA). `ada/src/ricemath_plates_shells-convergence.ads` and `.adb` hold the generic
package `Ricemath_Plates_Shells.Convergence` with `Series_Sum_St` and `Series_Sum_Aitken` (the term is a generic
formal function; `Float` and `Long_Float` through `Real`). Tests: `ada/tests/convergence_cases.adb`. Page: `docs/ada.md`.
Perl: built (PLATES-SERIES-SUM-PERL). `perl/lib/Math/RiceMath/PlatesShells.pm` exports
`series_sum_st` and `series_sum_aitken` through FFI::Platypus closures. The helpers use double
because the C library has only double callbacks and no `_f32` exports for these helpers.
Callback exceptions are rethrown after C returns. Tests: `perl/t/04-series-sum.t`;
checked user examples: `perl/t/20-docs.t`; page: `docs/perl.md`.

## MATLAB/Octave and Excel (PLATES-X45-SERIES-CONVERGENCE-HELPER-MLXL)

- Office.js (`excel/`): not built. The wasm binding is deferred (rule R5(f)), so there is no Office.js function for `series_sum_st` or `series_sum_aitken`.
- XLL (`excel-xll/`): not built. The C API takes a term callback, which a worksheet cell cannot pass; `excel-xll/tests/harness.c` skips both names by design.
- MATLAB/Octave (`matlab/`): built (PLATES-SERIES-SUM-MATLAB). The generated
  `ricemath.platesshells.series_sum_st` and `series_sum_aitken` wrappers use the double precision
  C exports through `matlab/src/mex_core.c`. A local callback context calls function handles with
  `mexCallMATLABWithTrap` and `feval`; callback errors are raised after C returns. Nested calls
  use independent contexts. Tests: `matlab/tests/test_series_sum.m`; user page: `docs/matlab.md`.

Bound in MATLAB/Octave: series_sum_st, series_sum_aitken.
Deferred to Office.js (not bound): series_sum_st, series_sum_aitken.

The guard test `tests/convergence_bindings.rs` checks the MATLAB/Octave bound line and the Office.js deferred line against the function list.

## R (PLATES-LANGUAGES-MISSING-FUNCTIONS)

R: built. `r/src/rm_call.c` (`C_rm_series`) calls the double C exports with a term callback that evaluates an R function under `R_tryEvalSilent`; a term error does not cross the C call and is raised after it returns. Tests: `r/tests/testthat/test-series.R` (closed forms). Page: `r/README.md`.
