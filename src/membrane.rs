//! Membrane stress resultants of thin shells of revolution under an internal pressure:
//! sphere, cylinder, cone, ellipsoid of revolution and torus.
//!
//! Status: planned. Row `MEMBRANE-PRESSURE` writes this module and its test file
//! `tests/membrane.rs`, and sets `status: implemented` in `spec/membrane.yaml`. Nothing else is
//! in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sphere_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error>
//! pub fn cylinder_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error>
//! pub fn cone_pressure<T: Float>(p: T, alpha: T, r0: T) -> Result<[T; 2], Error>
//! pub fn ellipsoid_pressure<T: Float>(p: T, a: T, b: T, phi: T) -> Result<[T; 2], Error>
//! pub fn torus_pressure<T: Float>(p: T, a: T, r0: T, phi: T) -> Result<[T; 2], Error>
//! ```
//!
//! Membrane theory (no bending). The result is `[n_meridian, n_hoop]`, the forces per unit
//! length (tension positive) for the pressure `p` (positive outward). `phi` is the angle of
//! the shell normal from the axis of revolution. In this operation order (left to right):
//!
//! ```text
//! sphere_pressure:   [p * radius / 2, p * radius / 2]
//! cylinder_pressure: [p * radius / 2, p * radius]          (axial force of closed ends)
//! cone_pressure:     c = cos(alpha);  [p * r0 / c / 2, p * r0 / c]
//!                    (alpha: half angle at the apex; r0: radius of the parallel circle)
//! ellipsoid_pressure: (a: equator semi-axis, b: polar semi-axis)
//!     s = sin(phi);  gg = hypot(a * s, b * cos(phi));  r2 = a / gg * a
//!     [p * r2 / 2, p * r2 * (b * b - (a - b) * (a + b) * (s * s)) / (2 * b * b)]
//! torus_pressure:    (a: radius of the tube circle, r0: distance of its centre from the axis)
//!     r = r0 + a * sin(phi);  [p * a * (r + r0) / (2 * r), p * a / 2]
//! ```
//!
//! Inputs, checked in this order: `p` finite (`InvalidInput` `"p"`); `radius` finite and > 0
//! (`"radius"`); cone: `alpha` finite and in `[0, pi / 2)` (`"alpha"`), `r0` finite and > 0
//! (`"r0"`); ellipsoid: `a`, `b` finite and > 0 (`"a"`, `"b"`), `phi` finite and in `[0, pi]`
//! (`"phi"`); torus: `a` finite and > 0 (`"a"`), `r0` finite and > `a` (`"r0"`), `phi` finite
//! (`"phi"`). Use `T::PI * T::HALF` for `pi / 2`.
//!
//! Fixture rows: one function each (method `-`), `args` = `p` then the other arguments in the
//! order of the signature, `index` 0 and 1. The hard cases: the ellipsoid with
//! `a = 1.41421356 b` (the hoop force passes 0 at the equator) and `a < b`; the torus with
//! `r0` just above `a` and `phi` on the inner side (`sin(phi) < 0`).
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_range}` for the input checks.
