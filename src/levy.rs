//! Rectangular plate with two opposite edges simply supported: the Levy single series for a
//! uniform load, with the other two edges simply supported or clamped.
//!
//! Implements row `LEVY-SERIES`; replay and property tests are in `tests/levy.rs`.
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

use crate::error::{check_finite, check_positive, check_range, finite_result, invalid};
use crate::uncertain::{Measured, MeasuredPlate, Uncertain, UncertainError};
use crate::{Edge, Error, Float, Plate};

/// Levy partial sum for a uniform load with all four edges simply supported.
///
/// Returns `[w, mx, my, mxy]` for `size = [a, b]`, `at = [x, y]`.
/// Sums odd `m <= terms` of `w_m = q_m / (D lam^4) * Y(lam y) * sin(lam x)`,
/// where `q_m = 4 q / (m pi)`, `lam = m pi / a`, `t = lam b / 2`,
/// `Y(s) = 1 + A cosh(s) + B s sinh(s)`, `B = 1 / (2 cosh(t))`,
/// and `A = -(2 + t tanh(t)) / (2 cosh(t))`. Moments follow the second
/// derivatives as specified in the module documentation. Exponential ratios avoid overflow.
///
/// # Usage
///
/// Use it for a rectangular plate under a uniform pressure with all four edges simply
/// supported, when you want the Levy single series (the origin is at mid-width: `y` runs
/// over `[-b/2, b/2]`). With the same edges [`navier_uniform`](crate::navier_uniform) gives
/// the double series; for clamped edges `y = +-b/2` use [`levy_clamped`]. `size = [a, b]`
/// and `at` use one length unit, `q` is force per area (`spec/levy.yaml`); `terms >= 1`
/// counts odd `m` up to `terms`. The spec lists `f32` and `f64`. Common mistakes: `y`
/// measured from an edge (it is from the middle), and `terms = 0`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either size is nonfinite or not positive,
/// `q` is nonfinite, `x` is outside `[0, a]`, `y` is outside `[-b/2, b/2]`
/// (including nonfinite coordinates), or `terms` is zero, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Plate, levy::levy_simply_supported};
/// let plate = Plate::new(12.0_f64, 1.0, 0.3)?;
/// let [w, _, _, _] = levy_simply_supported(&plate, [2.0, 3.0], 1.0, [1.0, 0.0], 41)?;
/// assert!(w > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # See also
///
/// - [`levy_clamped`]: the edges `y = +-b/2` clamped instead of simply supported.
/// - [`navier_uniform`](crate::navier_uniform): the same plate and load by the double series.
///
/// Background: [Lévy solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # Computation
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// # References
///
/// - Method: `docs/methods/levy.md#levy_simply_supported`.
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959).
///   Locator: missing; read: none; see-also; not read; background only.
/// - Status: complete.
pub fn levy_simply_supported<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    levy(plate, size, q, at, terms, Edge::SimplySupported)
}

/// Levy partial sum for a uniform load with the edges `y = +-b/2` clamped.
///
/// The edges `x = 0, a` are simply supported. Returns `[w, mx, my, mxy]`
/// for `size = [a, b]`, `at = [x, y]`. Sums odd `m <= terms` of
/// `w_m = q_m / (D lam^4) * Y(lam y) * sin(lam x)`, where
/// `q_m = 4 q / (m pi)`, `lam = m pi / a`, `t = lam b / 2`,
/// `Y(s) = 1 + A cosh(s) + B s sinh(s)`,
/// `B = sinh(t) / (t + sinh(t) cosh(t))`, and
/// `A = -(sinh(t) + t cosh(t)) / (t + sinh(t) cosh(t))`.
/// Moments follow the second derivatives; exponential ratios avoid overflow.
///
/// # Usage
///
/// Use it for a rectangular plate under a uniform pressure with the edges `x = 0, a` simply
/// supported and `y = +-b/2` clamped; no Navier series exists for this support. If all four
/// edges are simply supported use [`levy_simply_supported`]. `size = [a, b]` and `at` use
/// one length unit, `q` is force per area (`spec/levy.yaml`); `y` is measured from the
/// middle; `terms >= 1` counts odd `m` up to `terms`. The spec lists `f32` and `f64`.
/// Common mistakes: `y` from an edge, and `a` and `b` swapped (the clamped edges are at
/// `y = +-b/2`).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] if either size is nonfinite or not positive,
/// `q` is nonfinite, `x` is outside `[0, a]`, `y` is outside `[-b/2, b/2]`
/// (including nonfinite coordinates), or `terms` is zero, checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Plate, levy::levy_clamped};
/// let plate = Plate::new(12.0_f64, 1.0, 0.3)?;
/// let [w, _, _, _] = levy_clamped(&plate, [2.0, 3.0], 1.0, [1.0, 0.0], 41)?;
/// assert!(w > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # See also
///
/// - [`levy_simply_supported`]: all four edges simply supported.
/// - [`navier_uniform`](crate::navier_uniform): simply supported edges by the double series.
///
/// Background: [Lévy solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # Computation
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// # References
///
/// - Method: `docs/methods/levy.md#levy_clamped`.
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959).
///   Locator: missing; read: none; see-also; not read; background only.
/// - Status: complete.
pub fn levy_clamped<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    levy(plate, size, q, at, terms, Edge::Clamped)
}

fn levy<T: Float>(
    plate: &Plate<T>,
    [a, b]: [T; 2],
    q: T,
    [x, y]: [T; 2],
    terms: u32,
    edge: Edge,
) -> Result<[T; 4], Error> {
    check_positive("size", a)?;
    check_positive("size", b)?;
    check_finite("q", q)?;
    check_range("at", x, T::ZERO, a)?;
    check_range("at", y, -(b / T::TWO), b / T::TWO)?;
    if terms == 0 {
        return Err(invalid("terms", "must be at least 1"));
    }
    let (one, two, four) = (T::ONE, T::TWO, T::from_f64(4.0));
    let sg = if y >= T::ZERO { one } else { -one };
    let (mut w, mut mx, mut my, mut mxy) = (T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    for m in (1..=terms).step_by(2) {
        let mf = T::from_u32(m);
        let lam = T::PI * mf / a;
        let t = lam * b * T::HALF;
        let s = lam * y.abs();
        let qm2 = four * q / (mf * T::PI) / (lam * lam);
        let wfac = qm2 / (plate.d * (lam * lam));
        let e = (-(t - s)).exp();
        let fs = (-(two * s)).exp();
        let gt = (-(two * t)).exp();
        let local_expm1 = (-(two * s)).exp_m1();
        let edge_expm1 = (-(two * t)).exp_m1();
        let ch = e * (one + fs) / (one + gt);
        let sh = -(e * local_expm1) / (one + gt);
        let [yh, y1, y2] = match edge {
            Edge::SimplySupported => {
                let th = -edge_expm1 / (one + gt);
                let hh = (two + t * th) / two;
                [
                    one - hh * ch + s / two * sh,
                    -(hh * sh) + (sh + s * ch) / two,
                    s / two * sh - t * th / two * ch,
                ]
            }
            Edge::Clamped => {
                let den = one - four * t * gt / (-(four * t)).exp_m1();
                let cs = -(e * (one + fs)) / edge_expm1;
                let ss = e * local_expm1 / edge_expm1;
                [
                    one - (ch + t * cs - s * sh) / den,
                    (s * ch - t * ss) / den,
                    (ch - t * cs + s * sh) / den,
                ]
            }
        };
        let sx = (lam * x).sin();
        let cx = (lam * x).cos();
        w = w + wfac * yh * sx;
        mx = mx + qm2 * (yh - plate.nu * y2) * sx;
        my = my + qm2 * (plate.nu * yh - y2) * sx;
        mxy = mxy + -((one - plate.nu) * qm2 * sg * y1 * cx);
    }
    finite_result([w, mx, my, mxy])
}

#[rustfmt::skip]
#[path = "generated/levy.rs"]
mod forms;
pub use forms::*;

/// First-order independent uncertainty for [`levy_simply_supported`].
///
/// # Usage
/// Measured arguments follow the plain units and order; edge settings and terms are exact.
/// Results use the plain field order. The nominal values retain the plain result bits.
///
/// Precision: slopes use f64 central differences with agreement checks, then round once to T.
/// This is a local linear estimate; correlations are not represented.
///
/// # Errors
/// Returns a plain input error or an unavailable error when a finite slope cannot be found.
///
/// # Examples
/// See the executable examples for every form in `docs/methods/uncertainty_rest.md`.
///
/// # See also
/// [`levy_simply_supported`] for the nominal calculation.
///
/// # References
///
/// - Same method as `levy_simply_supported`; see its references.
/// - Status: complete.
pub fn levy_simply_supported_u<T: Float>(
    plate: &MeasuredPlate<T>,
    size: [Measured<T>; 2],
    q: Measured<T>,
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = levy_simply_supported(
        &plate.plain,
        size.map(|v| v.value()),
        q.value(),
        at.map(|v| v.value()),
        terms,
    );
    let [size0, size1] = size;
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, size0, size1, q, at0, at1],
        ["e", "h", "nu", "size0", "size1", "q", "at0", "at1"],
        nominal,
        |&[e, h, nu, size0, size1, q, at0, at1]| {
            levy_simply_supported(
                &Plate::new(e, h, nu).ok()?,
                [size0, size1],
                q,
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}

/// First-order independent uncertainty for [`levy_clamped`].
///
/// # Usage
/// Measured arguments follow the plain units and order; edge settings and terms are exact.
/// Results use the plain field order. The nominal values retain the plain result bits.
///
/// Precision: slopes use f64 central differences with agreement checks, then round once to T.
/// This is a local linear estimate; correlations are not represented.
///
/// # Errors
/// Returns a plain input error or an unavailable error when a finite slope cannot be found.
///
/// # Examples
/// See the executable examples for every form in `docs/methods/uncertainty_rest.md`.
///
/// # See also
/// [`levy_clamped`] for the nominal calculation.
///
/// # References
///
/// - Same method as `levy_clamped`; see its references.
/// - Status: complete.
pub fn levy_clamped_u<T: Float>(
    plate: &MeasuredPlate<T>,
    size: [Measured<T>; 2],
    q: Measured<T>,
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = levy_clamped(
        &plate.plain,
        size.map(|v| v.value()),
        q.value(),
        at.map(|v| v.value()),
        terms,
    );
    let [size0, size1] = size;
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, size0, size1, q, at0, at1],
        ["e", "h", "nu", "size0", "size1", "q", "at0", "at1"],
        nominal,
        |&[e, h, nu, size0, size1, q, at0, at1]| {
            levy_clamped(
                &Plate::new(e, h, nu).ok()?,
                [size0, size1],
                q,
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}
