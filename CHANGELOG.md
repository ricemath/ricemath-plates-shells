# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences, plan).
- Shared API: the sealed `Float` trait (f32, f64, libm, `ln_ratio`), `Error`, `Plate` (E, h, nu and
  the flexural rigidity D) and `Edge` (simply supported, clamped).
- `circular_uniform`: the solid circular plate under a uniform load (deflection, slope, bending
  moments, shear; stable forms near the edge), with unit tests and the replay of every fixture row
  (f64 and f32).
- Stub modules and specs for the circular plate under point and patch loads, the annular plate, the
  Navier and Levy series of rectangular plates, the membrane forces of shells under pressure, of domes
  under weight and snow, and the edge bending of a long cylinder; fixtures for all of them from an mpmath
  oracle and an independent mpmath route; fixture, spec and lint checks in the gate.
