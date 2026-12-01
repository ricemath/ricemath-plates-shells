//! Membrane stress resultants of domes under their own weight and under snow: the spherical
//! dome and the conical roof.
//!
//! Status: planned. Row `DOME-LOADS` writes this module and its test file `tests/dome.rs`,
//! and sets `status: implemented` in `spec/dome.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn spherical_dome_weight<T: Float>(g: T, radius: T, phi: T) -> Result<[T; 2], Error>
//! pub fn spherical_dome_snow<T: Float>(s: T, radius: T, phi: T) -> Result<[T; 2], Error>
//! pub fn conical_roof_weight<T: Float>(g: T, alpha: T, s: T) -> Result<[T; 2], Error>
//! ```
//!
//! Membrane theory, the crown at the top and no hole. `g`: weight per unit area of the shell
//! (downward positive); `s` in `spherical_dome_snow`: load per unit area of the horizontal
//! projection. `phi`: the angle from the crown (the angle of the normal from the vertical
//! axis). Conical roof: apex at the top, `alpha` the half angle at the apex, `s` the distance
//! from the apex along the generator. The result is `[n_meridian, n_hoop]` per unit length
//! (tension positive). In this operation order (left to right):
//!
//! ```text
//! spherical_dome_weight: hc = cos(phi * 0.5);  c = 2 * (hc * hc)        (c = 1 + cos(phi))
//!     [-(g * radius) / c, g * radius * (1 / c - cos(phi))]
//! spherical_dome_snow: [-(s * radius) / 2, -(s * radius / 2 * cos(2 * phi))]
//! conical_roof_weight: c = cos(alpha);  sa = sin(alpha)
//!     [-(g * s / c / 2), -(g * s * (sa * sa) / c)]
//! ```
//!
//! Inputs, checked in this order: `g` or `s` (the load) finite (`InvalidInput` `"g"`, `"s"`);
//! `radius` finite and > 0 (`"radius"`); `phi` finite and in `[0, pi)` for the weight,
//! `[0, pi / 2]` for the snow (`"phi"`); cone: `alpha` finite and in `[0, pi / 2)`
//! (`"alpha"`), `s` finite and >= 0 (`"s"`). Use `T::PI` and `T::PI * T::HALF`.
//!
//! Fixture rows: one function each (method `-`), `args` = the arguments in the order of the
//! signature, `index` 0 and 1. The hard cases: `phi` = 3.1415 (`1 + cos(phi)` cancels: the
//! half-angle form keeps it), `phi` = 0.9046 (the hoop force of the weight passes 0).
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_range}` for the input checks.
