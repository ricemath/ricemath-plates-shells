//! Simply supported rectangular plate: the Navier double sine series for a uniform load, a
//! uniform load on a rectangular patch, and a point load.
//!
//! Row `NAVIER-SERIES`; replay and property tests are in `tests/navier.rs`.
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

use crate::error::{Error, check_finite, check_positive, check_range, finite_result, invalid};
use crate::float::Float;
use crate::plate::Plate;
use crate::uncertain::{Measured, MeasuredPlate, Uncertain, UncertainError};

/// Returns `[w, mx, my, mxy]` for uniform pressure `q` using the module's partial sum.
/// The sine coefficient is `16 q / (pi² m n)` for odd indices, zero otherwise.
///
/// # Usage
///
/// Use it for a rectangular plate, simply supported on all four edges, under a uniform
/// pressure `q`. For a pressure on part of the plate use [`navier_patch`]; for a point force
/// use [`navier_point`]; for clamped edges see [`levy_clamped`](crate::levy_clamped).
/// `size = [a, b]` and `at = [x, y]` use one length unit (origin at a corner), `q` is force
/// per area (`spec/navier.yaml`); `terms >= 1` is the largest index summed. The spec lists
/// `f32` and `f64`. Common mistakes: `at` from the centre (it is from a corner), and too
/// few `terms` for a point near an edge.
///
/// # Errors
/// Checks in order: finite positive `size`, finite `q`, `at` inside the plate,
/// and positive `terms`. Failures name `"size"`, `"q"`, `"at"`, or `"terms"`.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::{Plate, navier::navier_uniform};
/// let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
/// let [w, ..] = navier_uniform(&p, [1.0, 1.0], 1.0, [0.5, 0.5], 25).unwrap();
/// assert!(w > 0.0);
/// ```
///
/// # See also
///
/// - [`navier_patch`]: the pressure on a rectangle only.
/// - [`navier_point`]: a point force.
/// - [`levy_simply_supported`](crate::levy_simply_supported): the same plate by a single series.
///
/// Background: [Navier solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # Computation
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// # References
///
/// - Method: `docs/methods/navier.md#navier_uniform`.
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959).
///   Locator: missing; read: none; see-also; not read; background only.
/// - Status: complete.
pub fn navier_uniform<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    check_size(size)?;
    check_finite("q", q)?;
    let c0 = T::from_f64(16.0) * q / (T::PI * T::PI);
    sum(plate, size, at, terms, 2, |mf, nf| c0 / (mf * nf))
}

/// Returns `[w, mx, my, mxy]` for pressure `q` on `patch = [xi, eta, u, v]`.
/// Its coefficient is the uniform coefficient times
/// `sin(m pi xi/a) sin(n pi eta/b) sin(m pi u/(2a)) sin(n pi v/(2b))`.
/// Odd indices only are summed, in the order specified in the module doc.
///
/// # Usage
///
/// Use it for a simply supported rectangular plate with a pressure `q` on a rectangle only.
/// For the whole plate use [`navier_uniform`]; for a point force use [`navier_point`].
/// `patch = [xi, eta, u, v]` is the patch centre and its side lengths, in the unit of
/// `size = [a, b]` (origin at a corner); `q` is force per area (`spec/navier.yaml`);
/// `terms >= 1`. The spec lists `f32` and `f64`. Common mistakes: `u`, `v` as half sides, and
/// a patch that crosses an edge (an error).
///
/// # Errors
/// Checks in order: finite positive `size`, finite `q`, finite positive patch
/// sides with the whole patch inside the plate, finite `at` inside the plate,
/// positive `terms`. Error names are `"size"`, `"q"`, `"patch"`, `"at"`, `"terms"`.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::{Plate, navier::navier_patch};
/// let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
/// let v = navier_patch(&p, [2.0, 3.0], 1.0, [1.0, 1.5, 1.0, 1.0], [0.4, 0.7], 11).unwrap();
/// assert!(v[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`navier_uniform`]: the pressure on the whole plate.
/// - [`navier_point`]: a point force instead of a patch.
///
/// Background: [Navier solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # Computation
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// # References
///
/// - Method: `docs/methods/navier.md#navier_patch`.
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959).
///   Locator: missing; read: none; formula; not read; the formula is not yet traced to a text.
/// - Status: open gap: differs from the source: the full patch sine projection includes even indices for off-centre patches; the code sums odd indices only.
pub fn navier_patch<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    q: T,
    patch: [T; 4],
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    check_size(size)?;
    check_finite("q", q)?;
    let [a, b] = size;
    let [xi, eta, u, v] = patch;
    check_positive("patch", u)?;
    check_positive("patch", v)?;
    for (centre, width, side) in [(xi, u, a), (eta, v, b)] {
        check_range("patch", centre - width / T::TWO, T::ZERO, side)?;
        check_range("patch", centre + width / T::TWO, T::ZERO, side)?;
    }
    let c0 = T::from_f64(16.0) * q / (T::PI * T::PI);
    sum(plate, size, at, terms, 2, |mf, nf| {
        c0 / (mf * nf)
            * sn(mf, xi, a)
            * sn(nf, eta, b)
            * sn(mf, u, T::TWO * a)
            * sn(nf, v, T::TWO * b)
    })
}

/// Returns `[w, mx, my, mxy]` for a force `p` at `load = [xi, eta]`.
/// The coefficient is `4 p / a / b * sin(m pi xi/a) * sin(n pi eta/b)`;
/// all indices from 1 through `terms` are included (a partial sum).
///
/// # Usage
///
/// Use it for a simply supported rectangular plate with one force `p` at `load`. For a
/// pressure use [`navier_uniform`] or [`navier_patch`]. `size = [a, b]`, `load` and `at` use
/// one length unit (origin at a corner), `p` is a force, not a pressure (`spec/navier.yaml`);
/// `terms >= 1`. The spec lists `f32` and `f64`. Common mistakes: `p` as a pressure, and
/// too few `terms` near the load, where the moments converge slowly.
///
/// # Errors
/// Checks in order: finite positive `size`, finite `p`, finite `load` inside
/// the plate, finite `at` inside the plate, positive `terms`. Error names are
/// `"size"`, `"p"`, `"load"`, `"at"`, and `"terms"`.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::{Plate, navier::navier_point};
/// let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
/// let v = navier_point(&p, [1.0, 1.0], 1.0, [0.5, 0.5], [0.5, 0.5], 25).unwrap();
/// assert!(v[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`navier_uniform`]: a pressure on the whole plate.
/// - [`navier_patch`]: a pressure on a rectangle.
/// - [`circular_point`](crate::circular_point): a point force on a round plate.
///
/// Background: [Navier solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # Computation
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// # References
///
/// - Method: `docs/methods/navier.md#navier_point`.
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959).
///   Locator: missing; read: none; see-also; not read; background only.
/// - Status: complete.
pub fn navier_point<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    p: T,
    load: [T; 2],
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    check_size(size)?;
    check_finite("p", p)?;
    check_position("load", size, load)?;
    let [a, b] = size;
    let [xi, eta] = load;
    let c0 = T::from_f64(4.0) * p / a / b;
    sum(plate, size, at, terms, 1, |mf, nf| {
        c0 * sn(mf, xi, a) * sn(nf, eta, b)
    })
}

fn check_size<T: Float>([a, b]: [T; 2]) -> Result<(), Error> {
    check_positive("size", a)?;
    check_positive("size", b)
}

fn check_position<T: Float>(
    name: &'static str,
    [a, b]: [T; 2],
    [x, y]: [T; 2],
) -> Result<(), Error> {
    check_range(name, x, T::ZERO, a)?;
    check_range(name, y, T::ZERO, b)
}

fn sn<T: Float>(k: T, x: T, a: T) -> T {
    (T::PI * (k * x / a)).sin()
}

fn sum<T: Float>(
    plate: &Plate<T>,
    size: [T; 2],
    at: [T; 2],
    terms: u32,
    step: usize,
    coefficient: impl Fn(T, T) -> T,
) -> Result<[T; 4], Error> {
    check_position("at", size, at)?;
    if terms == 0 {
        return Err(invalid("terms", "must be greater than 0"));
    }
    let [a, b] = size;
    let [x, y] = at;
    let pi2 = T::PI * T::PI;
    let nu = plate.nu;
    let (mut w, mut mx, mut my, mut mxy) = (T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    for m in (1..=terms).step_by(step) {
        let mf = T::from_u32(m);
        for n in (1..=terms).step_by(step) {
            let nf = T::from_u32(n);
            let cmn = coefficient(mf, nf);
            let am = mf / a;
            let bn = nf / b;
            let s2 = am * am + bn * bn;
            let g = cmn / (pi2 * (s2 * s2));
            let sxy = sn(mf, x, a) * sn(nf, y, b);
            let cxy = (T::PI * (mf * x / a)).cos() * (T::PI * (nf * y / b)).cos();
            w = w + g / pi2 / plate.d * sxy;
            mx = mx + g * (am * am + nu * (bn * bn)) * sxy;
            my = my + g * (bn * bn + nu * (am * am)) * sxy;
            mxy = mxy + (-(g * (T::ONE - nu) * (am * bn) * cxy));
        }
    }
    finite_result([w, mx, my, mxy])
}

#[rustfmt::skip]
#[path = "generated/navier.rs"]
mod forms;
pub use forms::*;

/// First-order independent uncertainty for [`navier_uniform`].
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
/// [`navier_uniform`] for the nominal calculation.
///
/// # References
///
/// - Same method as `navier_uniform`; see its references.
/// - Status: complete.
pub fn navier_uniform_u<T: Float>(
    plate: &MeasuredPlate<T>,
    size: [Measured<T>; 2],
    q: Measured<T>,
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = navier_uniform(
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
            navier_uniform(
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

/// First-order independent uncertainty for [`navier_patch`].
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
/// [`navier_patch`] for the nominal calculation.
///
/// # References
///
/// - Method: `docs/methods/uncertainty_rest.md#navier_patch_u`.
/// - Status: complete.
pub fn navier_patch_u<T: Float>(
    plate: &MeasuredPlate<T>,
    size: [Measured<T>; 2],
    q: Measured<T>,
    patch: [Measured<T>; 4],
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = navier_patch(
        &plate.plain,
        size.map(|v| v.value()),
        q.value(),
        patch.map(|v| v.value()),
        at.map(|v| v.value()),
        terms,
    );
    let [size0, size1] = size;
    let [patch0, patch1, patch2, patch3] = patch;
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [
            plate.e, plate.h, plate.nu, size0, size1, q, patch0, patch1, patch2, patch3, at0, at1,
        ],
        [
            "e", "h", "nu", "size0", "size1", "q", "patch0", "patch1", "patch2", "patch3", "at0",
            "at1",
        ],
        nominal,
        |&[
            e,
            h,
            nu,
            size0,
            size1,
            q,
            patch0,
            patch1,
            patch2,
            patch3,
            at0,
            at1,
        ]| {
            navier_patch(
                &Plate::new(e, h, nu).ok()?,
                [size0, size1],
                q,
                [patch0, patch1, patch2, patch3],
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}

/// First-order independent uncertainty for [`navier_point`].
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
/// [`navier_point`] for the nominal calculation.
///
/// # References
///
/// - Same method as `navier_point`; see its references.
/// - Status: complete.
pub fn navier_point_u<T: Float>(
    plate: &MeasuredPlate<T>,
    size: [Measured<T>; 2],
    p: Measured<T>,
    load: [Measured<T>; 2],
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = navier_point(
        &plate.plain,
        size.map(|v| v.value()),
        p.value(),
        load.map(|v| v.value()),
        at.map(|v| v.value()),
        terms,
    );
    let [size0, size1] = size;
    let [load0, load1] = load;
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [
            plate.e, plate.h, plate.nu, size0, size1, p, load0, load1, at0, at1,
        ],
        [
            "e", "h", "nu", "size0", "size1", "p", "load0", "load1", "at0", "at1",
        ],
        nominal,
        |&[e, h, nu, size0, size1, p, load0, load1, at0, at1]| {
            navier_point(
                &Plate::new(e, h, nu).ok()?,
                [size0, size1],
                p,
                [load0, load1],
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}
