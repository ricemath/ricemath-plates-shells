# Expansion plan after release 0.1 (SVERIF 3)

This document writes no code. It scopes functions to add after the crates of the catalog reach their
done bar (`docs/sverif/dod.md`). Crate: `ricemath-plates-shells` (catalog shelf row STRUCT-5).

## Sources, licence and network

- Read: `AGENTS.md`, `PLAN.md`, `PROVENANCE.md`, `spec/*.yaml`, the `pub use` lines of `src/lib.rs`.
- SKIPPED: no download of upstream sources. The crate has no upstream module (PROVENANCE.md lists only
  mpmath and numpy for the oracle, and the book of Timoshenko and Woinowsky-Krieger, `read: none`).
  Siblings come from the list "Later (not 0.1)" of PLAN.md; adjacent topics come from textbook topic names.
- Licence of every candidate: written new from the mathematics, `MIT OR Apache-2.0`. No data with its own
  source terms is used. The book has no text copied; a table of the book is never copied (cite only).
- Denylist (AGENTS.md section 1): no Numerical Recipes, no GSL or other GPL/LGPL code, no design code
  content. Candidates that need Bessel or Kelvin functions need a written-new routine, not a port.
- Oracle routes as in `spec/`: O (mpmath, 60 digits, same method), X (numpy, independent package; none
  exists for plates or shells, so X is "none" unless stated), P (properties in the test file).
- Size: rows of size m. A Rust function with spec, oracle and fixtures is 1 to 2 rows. Each done-bar
  binding (C, wasm, Go, ctypes, pyo3) adds about 1 row per binding family; the table gives the Rust rows
  and "+B" for the binding rows of the whole group (about 3 rows for a group of up to 3 functions).

## Candidates

| # | Kind | Name and Rust signature sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `circular_ring<T>(plate, edge, a, p_line, c, r) -> Result<[T;5],Error>`: ring line load at radius `c` | A sensor or tank base loaded on a ring (textbook topic: circular plate under a ring load) | New from the biharmonic solution; MIT OR Apache-2.0 | O, P | 2 + B | none |
| 2 | Convenience | `circular_uniform_inverse<T>(plate, edge, a, w_target) -> Result<T,Error>`: load that gives a centre deflection | Users know the allowed deflection, not the load (inverse form; frequent use in diaphragm design) | Linear scaling of the existing function; MIT OR Apache-2.0 | O, P | 1 + B | none |
| 3 | Convenience | `membrane_stress<T>(n: [T;2], h: T) -> Result<[T;2],Error>`: force per length to stress | Users have wall thickness and want stress (frequent use; the other normalisation) | Definition `N / h`; MIT OR Apache-2.0 | O, P | 1 | none |
| 4 | Convenience | `circular_uniform_profile<T>(plate, edge, a, q, out: &mut [[T;5]]) -> Result<(),Error>`: values at evenly spaced radii | Plots and tables need many points (batch form; no allocation, the caller gives the slice) | Loop over `circular_uniform`; MIT OR Apache-2.0 | P (equal to the single call) | 1 + B | none |
| 5 | Convenience | `plate_from_rigidity<T>(d, nu, h) -> Result<Plate<T>,Error>`: build a `Plate` from D | Datasheets give D, not E (inputs users have instead of the derived quantity) | Definition of D (PLAN.md D2); MIT OR Apache-2.0 | O, P | 1 | edit of `src/plate.rs`, a seed file |
| 6 | Convenience | `sphere_thickness<T>(p, radius, allowable) -> Result<T,Error>`: wall thickness for a stress limit given by the user | Inverse of `sphere_pressure` with `membrane_stress`; the limit is the user's input, no code factor | Closed form; MIT OR Apache-2.0 | O, P | 1 | rule check: no design code content |
| 7 | Sibling | `navier_converged<T>(..., tol, max_terms) -> Result<([T;4],u32),Error>`: partial sum until the change is below `tol` | PLAN.md adjustment 2: no convergence rule in 0.1. Reason: keep the sum exact for the caller's `terms`. Still holds for the existing functions; a new function does not break it | New; MIT OR Apache-2.0 | O (at the returned terms), P | 2 | research: a safe stop rule for the slow moment series |
| 8 | Sibling | `levy_free_edge<T>(plate, size, q, at, terms)`: Levy series, two edges free or one free, one simply supported | PLAN.md adjustment 3: free and mixed edges later. Reason: more edge cases per row. Holds | New; MIT OR Apache-2.0 | O, P | 2 + B | research: the root-form constants with no `cosh` overflow |
| 9 | Sibling | `levy_hydrostatic<T>(...)`: triangular load along the Levy direction | PLAN.md adjustment 3: hydrostatic loads later. Tanks, silo walls. Holds | New; MIT OR Apache-2.0 | O, P | 2 + B | none beyond #8 pattern |
| 10 | Sibling | `rect_clamped<T>(plate, size, q, at, terms)`: all edges clamped, superposition series | PLAN.md "Later": common boundary case. Reason: needs a linear system, no allocation. Holds, the caller can give work memory | New; MIT OR Apache-2.0 | O, P (against `levy_clamped` for a long plate) | 3 + B | a work-memory API design |
| 11 | Sibling | `annular_inner_clamped<T>(plate, edge, a, b, q, r)`: clamped inner edge | PLAN.md adjustment 4: other inner edges later. Holds | New; MIT OR Apache-2.0 | O, P (the limit `b -> 0` equals the solid plate) | 1 to 2 + B | none |
| 12 | Sibling | `circular_off_centre<T>(plate, edge, a, p, rho0, r, theta)`: point load off the centre, Fourier series | PLAN.md adjustment 4: non-central loads later. Holds | New; MIT OR Apache-2.0 | O, P | 3 + B | research: the series form and its convergence |
| 13 | Adjacent | `foundation_circular<T>(plate, k, ...)`: plate on an elastic foundation | Footings and tank floors (textbook topic). Owner crate: this crate | New; MIT OR Apache-2.0 | O, P | 3 + B | Kelvin functions written new in a new `Float` helper (a seed file); research |
| 14 | Adjacent | `spherical_shell_edge<T>(...)`: bending of a spherical cap under edge loads | Domes with edge rings (textbook topic; PLAN.md "Later"). Owner: this crate | New; MIT OR Apache-2.0 | O, P | 3 + B | research: asymptotic edge solution; Kelvin or Bessel functions |
| 15 | Adjacent | `plate_modes` (natural frequencies of rectangular and circular plates) | Vibration checks for diaphragms (textbook topic). Owner: a vibration crate if the catalog has one, else this crate | New | O, P | 3 | the owner names the owner crate; roots of Bessel functions |
| 16 | Adjacent | buckling of plates and shells | Stability checks. Owner: STRUCT-4 `ricemath-stability` (PLAN.md adjustment 5) | not this crate | none here | 0 here | another crate |
| 17 | Adjacent | `navier_orthotropic<T>(...)`: rectangular plate with two rigidities | Ribbed and composite plates (textbook topic). Owner: this crate | New; MIT OR Apache-2.0 | O, P | 2 + B | a new plate type (`Plate` is a seed file) |

## Ranked list (best ratio of use to size first)

Each draft spec is in `docs/sverif/proposed/` (status proposed). One line per candidate: what the owner
must decide before work starts.

1. `membrane_stress` (#3, `proposed/membrane_stress.yaml`): decide the module (`membrane` or a new one) and
   whether the stress is per thickness only (no stress limits).
2. `circular_uniform_inverse` (#2, `proposed/circular_inverse.yaml`): decide the target (centre deflection
   or edge stress) and the result when the load factor is 0.
3. `circular_ring` (#1, `proposed/circular_ring.yaml`): decide the result at `r = c` (the shear jumps, give
   the value from the inside).
4. `circular_uniform_profile` (#4, `proposed/circular_profile.yaml`): decide the spacing rule and the
   error when the slice is empty.
5. `annular_inner_clamped` (#11, `proposed/annular_inner_clamped.yaml`): decide if it is a new function or
   an argument of the inner edge on the existing ones (the second breaks the 0.1 API).
6. #5 `plate_from_rigidity`: decide if a seed file may be edited.
7. #6 `sphere_thickness`: decide that a user limit is not a design code limit.
8. #7 `navier_converged`: decide the stop rule.
9. #8 and #9 Levy free edge and hydrostatic: decide the edge set.
10. #10 `rect_clamped`: decide the work-memory API.
11. #13, #14, #17: decide the new function types (Kelvin, orthotropic plate).
12. #12, #15: decide the owner crate and the series form.
13. #16: not this crate (STRUCT-4).
