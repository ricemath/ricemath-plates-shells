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

## Go port (task PLATES-X45-SERIES-CONVERGENCE-HELPER-GO)

Module `go/`, file `go/convergence.go`, tests in `go/platesshells_test.go` (folded in to keep one new file). Both functions of the table
above are ported with the same names in Go form, and they keep the Rust stop rules and error
checks in the same order:

| Rust function | Go function |
|---|---|
| `series_sum_st` | `SeriesSumST` |
| `series_sum_aitken` | `SeriesSumAitken` |

Each returns `(sum, terms, error)`. The Go tests use the same closed-form references as
`tests/convergence.rs` (geometric, Basel, Leibniz) and the same invalid-input and divergence cases.
The Go port uses the standard library only. The divergence caveat applies to the Go port as well.
