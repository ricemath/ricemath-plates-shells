//! Solid circular plate under a central point load and under a uniform load on a central
//! disk (patch).
//!
//! Status: planned. Row `CIRCULAR-POINT-AND-PATCH` writes this module and its test file
//! `tests/circular_load.rs`, and sets `status: implemented` in `spec/circular_load.yaml`.
//! Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn circular_point<T: Float>(plate: &Plate<T>, edge: Edge, a: T, p: T, r: T) -> Result<[T; 5], Error>
//! pub fn circular_patch<T: Float>(plate: &Plate<T>, edge: Edge, a: T, q: T, c: T, r: T) -> Result<[T; 5], Error>
//! ```
//!
//! Both give `[w, slope, mr, mt, qr]` at the radius `r`, as `crate::circular::circular_uniform`
//! (same signs: `Mr = -D (w'' + nu w' / r)`, `Mt = -D (w' / r + nu w'')`). `p` is the total
//! force of the point load, `q` the pressure on the disk `r <= c`. Use `D = plate.d`,
//! `nu = plate.nu`, `T::PI`, and `l(x, y) = x.ln_ratio(y)` (the `Float` method: `ln(x / y)`,
//! accurate when `x / y` is near 1). Write `1 - rho^2` as `om = (a - r) / a * ((a + r) / a)`.
//! The operation order (left to right as written):
//!
//! ```text
//! circular_point:  rho = r / a;  lg = l(r, a);  k = p / (16 pi) * (a * a) / D
//!   m4 = p / (4 pi);  sk = p / (4 pi) * r / D
//!   clamped: w = k * (2 * rho * rho * lg + om);  slope = sk * lg
//!            mr = -(m4 * (1 + (1 + nu) * lg));  mt = -(m4 * (nu + (1 + nu) * lg))
//!   simply supported: cc = (3 + nu) / (1 + nu)
//!            w = k * (cc * om + 2 * rho * rho * lg);  slope = sk * (lg - 1 / (1 + nu))
//!            mr = -(m4 * (1 + nu) * lg);  mt = m4 * ((1 - nu) - (1 + nu) * lg)
//!   qr = -(p / (2 pi)) / r
//! circular_patch:  g = c / a;  rho = r / a;  lg = l(c, a);  g2 = g * g;  g4 = g2 * g2
//!   rho2 = rho * rho
//!   clamped: k1 = 4 * g2 * lg - g4
//!   simply supported: k1 = ((1 - nu) * g4 + 4 * g2 * ((1 + nu) * lg - 1)) / (1 + nu)
//!   kk = q / D * a * a * a / 16;  m16 = q * a * a / 16;  omg = (a - c) / a * ((a + c) / a)
//!   r <= c: wg = -(a * kk) * (-((g4 + 2 * g2) * lg) + (k1 / 2 - g2) * omg)
//!           d2 = (c - r) / a * ((c + r) / a)
//!           w = wg - a * kk * (d2 * ((g2 + rho2) / 4 + k1 / 2))
//!           slope = kk * rho * (rho2 + k1)
//!           mr = -(m16 * ((3 + nu) * rho2 + (1 + nu) * k1))
//!           mt = -(m16 * ((1 + 3 * nu) * rho2 + (1 + nu) * k1));  qr = -(q * r) / 2
//!   r > c:  lr = l(r, a);  lrg = l(r, c)
//!           w = -(a * kk) * (-(g4 * lr) - 2 * g2 * lg - 2 * g2 * rho2 * lrg + (k1 / 2 - g2) * om)
//!           slope = kk * (g4 / rho + 4 * g2 * rho * lrg + k1 * rho)
//!           mr = -(m16 * (4 * g2 * ((1 + nu) * lrg + 1) + (1 + nu) * k1 - (1 - nu) * g4 / rho2))
//!           mt = -(m16 * (4 * g2 * ((1 + nu) * lrg + nu) + (1 + nu) * k1 + (1 - nu) * g4 / rho2))
//!           qr = -(q * c * (c / r)) / 2
//! ```
//!
//! Inputs, checked in this order: `a` finite and > 0 (`InvalidInput` `"a"`); `p` or `q`
//! finite (`"p"`, `"q"`); `circular_patch`: `c` finite and in `(0, a]` (`"c"`);
//! `circular_point`: `r` finite and in `(0, a]` (`"r"`: the moments are infinite at the
//! load); `circular_patch`: `r` finite and in `[0, a]` (`"r"`).
//!
//! Fixture rows: `circular_point` and `circular_patch`, methods `ss` and `clamped`, `args` =
//! `e,h,nu,a,p,r` and `e,h,nu,a,q,c,r` (the first three make the `Plate`), `index` 0 to 4.
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_range}` for the input checks.
