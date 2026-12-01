//! Rectangular plate with two opposite edges simply supported: the Levy single series for a
//! uniform load, with the other two edges simply supported or clamped.
//!
//! Status: planned. Row `LEVY-SERIES` writes this module and its test file `tests/levy.rs`,
//! and sets `status: implemented` in `spec/levy.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn levy_simply_supported<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
//! pub fn levy_clamped<T: Float>(plate: &Plate<T>, size: [T; 2], q: T, at: [T; 2], terms: u32) -> Result<[T; 4], Error>
//! ```
//!
//! The plate is `0 <= x <= a` (edges `x = 0` and `x = a` simply supported) and
//! `-b / 2 <= y <= b / 2` (edges `y = +-b / 2`: simply supported, or clamped), `size = [a, b]`,
//! uniform pressure `q`. `at = [x, y]`; the result `[w, mx, my, mxy]` has the signs of
//! `crate::navier` (`Mxy = -D (1 - nu) w_xy`). Each term is the exact solution
//! `w_m = (q_m / (D lam^4)) (1 + A cosh(lam y) + B lam y sinh(lam y)) sin(lam x)` for the load
//! term `q_m sin(lam x)`, `lam = m pi / a`, `q_m = 4 q / (m pi)`, `t = lam b / 2`; simply
//! supported: `B = 1 / (2 cosh t)`, `A = -(2 + t tanh t) / (2 cosh t)`; clamped:
//! `B = sinh t / (t + sinh t cosh t)`, `A = -(sinh t + t cosh t) / (t + sinh t cosh t)`. The
//! result is the PARTIAL sum over odd `m <= terms`; the fixtures hold the same partial sum.
//! `cosh` overflows for large `t`: write every term with the ratios below (no `cosh`, no
//! `sinh`). Per odd `m`, in this order (left to right; `D = plate.d`, `nu = plate.nu`,
//! `mf = T::from_u32(m)`, `sg = 1` for `y >= 0`, else `-1`):
//!
//! ```text
//! lam = pi * mf / a;  t = lam * b * 0.5;  s = lam * |y|
//! qm2 = 4 * q / (mf * pi) / (lam * lam);  wfac = qm2 / (D * (lam * lam))
//! e = exp(-(t - s));  fs = exp(-(2 * s));  gt = exp(-(2 * t))
//! em2s = exp_m1(-(2 * s));  em2t = exp_m1(-(2 * t))
//! ch = e * (1 + fs) / (1 + gt);  sh = -(e * em2s) / (1 + gt)
//! simply supported: th = -em2t / (1 + gt);  hh = (2 + t * th) / 2
//!   yh = 1 - hh * ch + s / 2 * sh;  y1 = -(hh * sh) + (sh + s * ch) / 2
//!   y2 = s / 2 * sh - t * th / 2 * ch
//! clamped: den = 1 - 4 * t * gt / exp_m1(-(4 * t))
//!   cs = -(e * (1 + fs)) / em2t;  ss = e * em2s / em2t
//!   yh = 1 - (ch + t * cs - s * sh) / den;  y1 = (s * ch - t * ss) / den
//!   y2 = (ch - t * cs + s * sh) / den
//! sx = sin(lam * x);  cx = cos(lam * x)
//! w += wfac * yh * sx;  mx += qm2 * (yh - nu * y2) * sx;  my += qm2 * (nu * yh - y2) * sx
//! mxy += -((1 - nu) * qm2 * sg * y1 * cx)
//! ```
//!
//! Inputs, checked in this order: `size` both finite and > 0 (`InvalidInput` `"size"`); `q`
//! finite (`"q"`); `at`: `x` in `[0, a]` and `y` in `[-b / 2, b / 2]` (`"at"`); `terms >= 1`
//! (`"terms"`).
//!
//! Fixture rows: `levy_simply_supported` and `levy_clamped` (method `-`), `args` =
//! `e,h,nu,a,b,q,x,y,terms`, `index` 0 to 3; `terms` = 1, 7, 41 and 401; `b / a` = 1.5, 4 and
//! 1/6 (with `terms` = 401 and `b / a` = 4, `t` is about 2500: `cosh t` overflows f64).
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`):
//! destructure the arrays. Use the crate-internal helpers `crate::error::{invalid,
//! check_finite, check_positive, check_range}`.
