//! Simply supported rectangular plate: the Navier double sine series for a uniform load, a
//! uniform load on a rectangular patch, and a point load.
//!
//! Status: planned. Row `NAVIER-SERIES` writes this module and its test file
//! `tests/navier.rs`, and sets `status: implemented` in `spec/navier.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn navier_uniform<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
//! pub fn navier_patch<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, patch: [T; 4], at: [T; 2], terms: u32) -> Result<[T; 4], Error>
//! pub fn navier_point<T: Float>(plate: &Plate<T>, size: [T; 2], p: T, load: [T; 2], at: [T; 2], terms: u32) -> Result<[T; 4], Error>
//! ```
//!
//! The plate is `0 <= x <= a`, `0 <= y <= b` (`size = [a, b]`), all four edges simply
//! supported. `at = [x, y]` is the point of the result `[w, mx, my, mxy]`:
//! `Mx = -D (w_xx + nu w_yy)`, `My = -D (w_yy + nu w_xx)`, `Mxy = -D (1 - nu) w_xy`.
//! `patch = [xi, eta, u, v]`: the pressure `q` on the rectangle of centre `(xi, eta)` and
//! sides `u` (along x) and `v`. `load = [xi, eta]`: the point of the force `p`. The result is
//! the PARTIAL sum over `m = 1..=terms`, `n = 1..=terms` (uniform and patch: odd `m` and odd
//! `n` only; their other terms are 0); the fixtures hold the same partial sum, so the result
//! is exact up to rounding for every `terms` (the series converges slowly: the caller picks
//! `terms`). Loop `m` outer and `n` inner, and add each term in this order (left to right; `D =
//! plate.d`, `nu = plate.nu`, `pi = T::PI`, `pi2 = pi * pi`, `mf = T::from_u32(m)`,
//! `nf = T::from_u32(n)`, `sn(k, x, a) = (pi * (k * x / a)).sin()`, `cs` the same with cos):
//!
//! ```text
//! c0 = 16 * q / pi2 (uniform, patch);  c0 = 4 * p / a / b (point)
//! uniform: cmn = c0 / (mf * nf)
//! patch:   cmn = c0 / (mf * nf) * sn(mf, xi, a) * sn(nf, eta, b) * sn(mf, u, 2 * a) * sn(nf, v, 2 * b)
//! point:   cmn = c0 * sn(mf, xi, a) * sn(nf, eta, b)
//! am = mf / a;  bn = nf / b;  s2 = am * am + bn * bn;  g = cmn / (pi2 * (s2 * s2))
//! sxy = sn(mf, x, a) * sn(nf, y, b);  cxy = cs(mf, x, a) * cs(nf, y, b)
//! w += g / pi2 / D * sxy
//! mx += g * (am * am + nu * (bn * bn)) * sxy
//! my += g * (bn * bn + nu * (am * am)) * sxy
//! mxy += -(g * (1 - nu) * (am * bn) * cxy)
//! ```
//!
//! (`sn(mf, u, 2 * a)` is `(pi * (mf * u / (2 * a))).sin()`.) Inputs, checked in this order:
//! `size` both finite and > 0 (`InvalidInput` `"size"`); `q` or `p` finite (`"q"`, `"p"`);
//! `patch`: `u`, `v` finite and > 0, `xi - u / 2 >= 0`, `xi + u / 2 <= a`, the same for `eta`,
//! `v`, `b` (`"patch"`); `load` inside `[0, a] x [0, b]` (`"load"`); `at` inside
//! `[0, a] x [0, b]` (`"at"`); `terms >= 1` (`"terms"`).
//!
//! Fixture rows: `navier_uniform`, `navier_patch`, `navier_point` (method `-`), `args` =
//! `e,h,nu,a,b,q,x,y,terms` (patch: `e,h,nu,a,b,q,xi,eta,u,v,x,y,terms`; point:
//! `e,h,nu,a,b,p,xi,eta,x,y,terms`), `index` 0 to 3; `terms` = 1, 6 and 25. Route X: numpy
//! float64 of the same partial sum.
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`):
//! destructure the arrays (`let [a, b] = size;`). Use the crate-internal helpers
//! `crate::error::{invalid, check_finite, check_positive, check_range}`.
