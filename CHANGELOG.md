# Changelog

## Unreleased

- `python/`: ctypes package over the C library, fixture replay, thread test and a documented example checked by pytest (not published).

- `wasm/`: WebAssembly module, private JavaScript wrapper, type checks, fixture replay and a documented Node example checked by the gate.

- `capi/`: C99 library with 41 exported functions, error details, replay and thread tests, and a documented example checked with static and shared linking.

## 0.1.0 (not yet published)

- Release 0.1: every item of the plan is in the crate and at the crate root: `circular_point`,
  `circular_patch`, `annular_uniform`, `annular_inner_load`, `navier_uniform`, `navier_patch`,
  `navier_point`, `levy_simply_supported`, `levy_clamped`, `sphere_pressure`, `cylinder_pressure`,
  `cone_pressure`, `ellipsoid_pressure`, `torus_pressure`, `spherical_dome_weight`,
  `spherical_dome_snow`, `conical_roof_weight` and `cylinder_edge`.
- Validation report: `docs/validation-report.json` (50 lines, f64 and f32) with the measured worst
  difference of each item to the mpmath reference.
- README table of the items with the stated range and the measured error; release checklist for the
  owner in `docs/release-checklist-0.1.md`. `publish = false` is kept until the owner publishes.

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
