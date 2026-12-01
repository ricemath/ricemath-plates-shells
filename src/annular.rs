//! Annular plate (a circular plate with a central hole) with a free inner edge, under a
//! uniform load or under a line load on the inner edge.
//!
//! Status: planned. Row `ANNULAR-PLATES` writes this module and its test file
//! `tests/annular.rs`, and sets `status: implemented` in `spec/annular.yaml`. Nothing else is
//! in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn annular_uniform<T: Float>(plate: &Plate<T>, edge: Edge, a: T, b: T, q: T, r: T) -> Result<[T; 5], Error>
//! pub fn annular_inner_load<T: Float>(plate: &Plate<T>, edge: Edge, a: T, b: T, p: T, r: T) -> Result<[T; 5], Error>
//! ```
//!
//! Outer radius `a` (edge `edge`: simply supported or clamped), inner radius `b`, inner edge
//! free. `annular_uniform`: the pressure `q` on `b <= r <= a`. `annular_inner_load`: the total
//! force `p` spread along the inner edge. Both give `[w, slope, mr, mt, qr]` at `r` with the
//! signs of `crate::circular::circular_uniform`. Method: the slope is `phi = w'` =
//! particular + `c1 rho + c2 / rho` (the shear `qr` follows from statics); `c1`, `c2` from
//! `Mr(b) = 0` and the outer condition (2 by 2, solved in closed form below); `w = -int_r^a
//! phi`. Use `D = plate.d`, `nu = plate.nu`, `T::PI`, `l(x, y) = x.ln_ratio(y)`. The operation
//! order (left to right as written):
//!
//! ```text
//! rho = r / a;  be = b / a;  lg = l(r, a);  lb = l(b, a);  rho2 = rho * rho;  be2 = be * be
//! om = (a - r) / a * ((a + r) / a);  omb = (a - b) / a * ((a + b) / a)
//! den = (1 + nu) * be2 + (1 - nu)
//! annular_uniform:
//!   clamped: rhs1 = be2 * (4 * (1 + nu) * lb + (1 - nu));  c2 = -((rhs1 + (1 + nu)) * be2) / den
//!            c1 = -1 - c2
//!   simply supported: c2 = -(be2 * ((3 + nu) * omb + 4 * (1 + nu) * be2 * lb)) / ((1 - nu) * omb)
//!            c1 = (4 * be2 - (3 + nu) + (1 - nu) * c2) / (1 + nu)
//!   kk = q / D * a * a * a / 16;  m = q * a * a / 16
//!   w = -(a * kk) * (om * (1 + rho2) / 4 + be2 * om + 2 * be2 * rho2 * lg + c1 * om / 2 - c2 * lg)
//!   slope = kk * (rho * rho2 - 4 * be2 * rho * lg + c1 * rho + c2 / rho)
//!   mr = -(m * ((3 + nu) * rho2 - 4 * be2 * ((1 + nu) * lg + 1) + (1 + nu) * c1 - (1 - nu) * c2 / rho2))
//!   mt = -(m * ((1 + 3 * nu) * rho2 - 4 * be2 * ((1 + nu) * lg + nu) + (1 + nu) * c1 + (1 - nu) * c2 / rho2))
//!   qr = -(q * a / 2) * ((r - b) / a * ((r + b) / a) / rho)
//! annular_inner_load:
//!   clamped: c2 = ((1 + nu) * lb + 1) * be2 / den;  c1 = -c2
//!   simply supported: c2 = (1 + nu) * lb * be2 / ((1 - nu) * omb);  c1 = (-1 + (1 - nu) * c2) / (1 + nu)
//!   m = p / (4 pi);  kk = m * a / D
//!   w = -(a * kk) * (-(om / 4) - rho2 * lg / 2 + c1 * om / 2 - c2 * lg)
//!   slope = kk * (rho * lg + c1 * rho + c2 / rho)
//!   mr = -(m * ((1 + nu) * lg + 1 + (1 + nu) * c1 - (1 - nu) * c2 / rho2))
//!   mt = -(m * ((1 + nu) * lg + nu + (1 + nu) * c1 + (1 - nu) * c2 / rho2))
//!   qr = -(p / (2 pi)) / r
//! ```
//!
//! Inputs, checked in this order: `a` finite and > 0 (`InvalidInput` `"a"`); `b` finite and
//! in `(0, a)` (`"b"`); `q` or `p` finite (`"q"`, `"p"`); `r` finite and in `[b, a]` (`"r"`).
//!
//! Fixture rows: `annular_uniform` and `annular_inner_load`, methods `ss` and `clamped`,
//! `args` = `e,h,nu,a,b,q,r` (`p` for the inner load; the first three make the `Plate`),
//! `index` 0 to 4. The hard cases: `b / a` = 0.01 and 0.99 (a thin ring), `r` next to `a`.
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_range}` for the input checks.
