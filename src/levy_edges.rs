//! Rectangular plate with two opposite edges simply supported (Levy form): the other two edges
//! simply supported, clamped or free in any pair, under a uniform load, a linearly varying
//! (hydrostatic) load or a point load.
//!
//! The tests are in `tests/levy_edges.rs`.
//! Existing functions ([`levy_simply_supported`](crate::levy_simply_supported),
//! [`levy_clamped`](crate::levy_clamped)) are unchanged.
//!
//! # Derivation (short form)
//!
//! The plate is `0 <= x <= a` with the edges `x = 0, a` simply supported and `-b/2 <= y <= b/2`
//! with the edge conditions at `y = -b/2` (first entry of `edges`) and `y = +b/2` (second
//! entry). The deflection solves `D (w_xxxx + 2 w_xxyy + w_yyyy) = q`. A load that is
//! `q_m(y) sin(lam x)`, `lam = m pi / a`, gives `w = W(y) sin(lam x)` with
//! `W'''' - 2 lam^2 W'' + lam^4 W = q_m / D`, which satisfies the simply supported conditions at
//! `x = 0, a`. With `u = lam y` and `W = (c / (D lam^4)) Y(u)` the equation is
//! `Y'''' - 2 Y'' + Y = rho(u)`; the general solution is a particular solution plus
//! `1, u` times `e^(+-u)`.
//!
//! * Uniform load `q`: `c = 4 / (m pi)` for odd `m`, `rho = q`, particular solution `Y = q`.
//! * Hydrostatic load `q(y)` linear from `q_lo` at `y = -b/2` to `q_hi` at `y = +b/2`, uniform in
//!   `x`: the same `c`; `rho` is linear in `u`, so `Y'' = 0` for the particular solution and
//!   `Y = rho`.
//! * Point load `P` at `(xi, eta)`: `P delta(x - xi) delta(y - eta) = sum (2 P / a) sin(lam xi)
//!   sin(lam x) delta(y - eta)`, all `m >= 1`; `W = (P_m / (D lam^3)) Y(u)`,
//!   `P_m = 2 P sin(lam xi) / a`. `Y` solves the homogeneous equation on each side of
//!   `u_e = lam eta`; `Y, Y', Y''` are continuous and `[Y'''] = +1` (integrate the equation
//!   across the line load).
//!
//! Edge conditions (derivatives with respect to `u`; `nu` is the Poisson ratio):
//! simply supported `Y = 0` and `Y'' = 0`; clamped `Y = 0` and `Y' = 0`; free (bending moment
//! `M_y = 0` and Kirchhoff edge shear `V_y = 0`): `Y'' - nu Y = 0` and
//! `Y''' - (2 - nu) Y' = 0`.
//!
//! Moments (same signs as [`crate::navier`]): `Mx = (c / lam^2) (Y - nu Y'') sin(lam x)`,
//! `My = (c / lam^2) (nu Y - Y'') sin(lam x)`, `Mxy = -(1 - nu) (c / lam^2) Y' cos(lam x)`;
//! for the point load `c` is replaced by `P_m / lam` in the moments (`W` has `P_m / (D lam^3)`).
//!
//! Numerics: each region uses the basis `e^-(u-u0)`, `(u-u0) e^-(u-u0)`, `e^-(u1-u)`,
//! `(u1-u) e^-(u1-u)` of its ends `u0, u1`. Every basis value is at most `max(1, 2 t)` for
//! `t = lam b / 2`, so there is no `cosh` overflow for large `t`. The 4 by 4 (or 8 by 8, point
//! load) system is solved by Gauss elimination with partial pivoting; no allocation.
//! For `b / a` below about 0.1 the basis of the first terms is nearly dependent and digits are
//! lost; use the simply supported or clamped functions of [`crate::levy`] for such strips.
//!
//! The result is the PARTIAL sum over odd `m <= terms` (uniform and hydrostatic) or over
//! `m <= terms` (point load).

use crate::error::{check_finite, check_positive, check_range, finite_result, invalid};
use crate::uncertain::{Measured, MeasuredPlate, Uncertain, UncertainError};
use crate::{Error, Float, Plate};

/// The condition at one of the two edges `y = +-b/2` of a plate with `x = 0, a` simply supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevyEdge {
    /// No deflection and no bending moment at the edge.
    SimplySupported,
    /// No deflection and no slope at the edge.
    Clamped,
    /// No bending moment and no Kirchhoff edge shear at the edge.
    Free,
}

fn at<T: Float, const N: usize>(a: &[[T; N]; N], i: usize, j: usize) -> T {
    a.get(i).and_then(|r| r.get(j)).copied().unwrap_or(T::ZERO)
}

fn put<T: Float, const N: usize>(a: &mut [[T; N]; N], i: usize, j: usize, v: T) {
    if let Some(c) = a.get_mut(i).and_then(|r| r.get_mut(j)) {
        *c = v;
    }
}

fn vat<T: Float, const N: usize>(b: &[T; N], i: usize) -> T {
    b.get(i).copied().unwrap_or(T::ZERO)
}

fn vput<T: Float, const N: usize>(b: &mut [T; N], i: usize, v: T) {
    if let Some(c) = b.get_mut(i) {
        *c = v;
    }
}

/// Gauss elimination with partial pivoting; `None` for a zero or nonfinite pivot.
fn gauss<T: Float, const N: usize>(mut a: [[T; N]; N], mut b: [T; N]) -> Option<[T; N]> {
    for col in 0..N {
        let mut p = col;
        let mut best = at(&a, col, col).abs();
        for r in (col + 1)..N {
            let v = at(&a, r, col).abs();
            if v > best {
                best = v;
                p = r;
            }
        }
        if best.is_nan() || best <= T::ZERO {
            return None;
        }
        a.swap(col, p);
        b.swap(col, p);
        let piv = at(&a, col, col);
        for r in (col + 1)..N {
            let f = at(&a, r, col) / piv;
            for c in col..N {
                let v = at(&a, r, c) - f * at(&a, col, c);
                put(&mut a, r, c, v);
            }
            let v = vat(&b, r) - f * vat(&b, col);
            vput(&mut b, r, v);
        }
    }
    let mut x = [T::ZERO; N];
    for i in (0..N).rev() {
        let mut s = vat(&b, i);
        for j in (i + 1)..N {
            s = s - at(&a, i, j) * vat(&x, j);
        }
        vput(&mut x, i, s / at(&a, i, i));
    }
    Some(x)
}

/// The four basis functions on `[u0, u1]` and their derivatives 0 to 3 at `u`.
fn basis<T: Float>(u: T, u0: T, u1: T) -> [[T; 4]; 4] {
    let (one, two, three) = (T::ONE, T::TWO, T::from_f64(3.0));
    let v = u - u0;
    let r = u1 - u;
    let ev = (-v).exp();
    let er = (-r).exp();
    [
        [ev, -ev, ev, -ev],
        [v * ev, (one - v) * ev, (v - two) * ev, (three - v) * ev],
        [er, er, er, er],
        [r * er, (r - one) * er, (r - two) * er, (r - three) * er],
    ]
}

/// The value of edge condition `i` (0 or 1) from the derivatives `d` of a function.
fn cond<T: Float>(kind: LevyEdge, i: usize, d: &[T; 4], nu: T) -> T {
    let [d0, d1, d2, d3] = *d;
    match (kind, i) {
        (LevyEdge::SimplySupported | LevyEdge::Clamped, 0) => d0,
        (LevyEdge::SimplySupported, _) => d2,
        (LevyEdge::Clamped, _) => d1,
        (LevyEdge::Free, 0) => d2 - nu * d0,
        (LevyEdge::Free, _) => d3 - (T::TWO - nu) * d1,
    }
}

/// Two rows of the edge conditions of `kind`; the basis `bas` has its columns from `col0`.
fn edge_rows<T: Float, const N: usize>(
    sys: &mut ([[T; N]; N], [T; N]),
    row0: usize,
    col0: usize,
    kind: LevyEdge,
    bas: &[[T; 4]; 4],
    particular: &[T; 4],
    nu: T,
) {
    for i in 0..2 {
        for (k, bk) in bas.iter().enumerate() {
            put(&mut sys.0, row0 + i, col0 + k, cond(kind, i, bk, nu));
        }
        vput(&mut sys.1, row0 + i, -cond(kind, i, particular, nu));
    }
}

/// The derivatives 0 to 3 of `Y` for the coefficients `c` of the basis `bas` and the particular part.
fn eval<T: Float>(c: &[T], bas: &[[T; 4]; 4], particular: &[T; 4]) -> [T; 4] {
    let mut out = *particular;
    for (ck, bk) in c.iter().zip(bas.iter()) {
        for (o, d) in out.iter_mut().zip(bk.iter()) {
            *o = *o + *ck * *d;
        }
    }
    out
}

/// `Y` and its derivatives at `u` for a load that is linear in `u` over one region `[-t, t]`.
fn y_linear<T: Float>(nu: T, t: T, u: T, edges: [LevyEdge; 2], rho: [T; 2]) -> Option<[T; 4]> {
    let [rlo, rhi] = rho;
    let slope = (rhi - rlo) / (T::TWO * t);
    let at_u = |s: T| [rlo + slope * (s + t), slope, T::ZERO, T::ZERO];
    let mut sys = ([[T::ZERO; 4]; 4], [T::ZERO; 4]);
    let [lo, hi] = edges;
    edge_rows(&mut sys, 0, 0, lo, &basis(-t, -t, t), &at_u(-t), nu);
    edge_rows(&mut sys, 2, 0, hi, &basis(t, -t, t), &at_u(t), nu);
    let c = gauss(sys.0, sys.1)?;
    Some(eval(&c, &basis(u, -t, t), &at_u(u)))
}

/// `Y` and its derivatives at `u` for a unit line load at `ue` (`-t < ue < t`).
fn y_line<T: Float>(nu: T, t: T, ue: T, u: T, edges: [LevyEdge; 2]) -> Option<[T; 4]> {
    let zero4 = [T::ZERO; 4];
    let mut sys = ([[T::ZERO; 8]; 8], [T::ZERO; 8]);
    let [lo, hi] = edges;
    edge_rows(&mut sys, 0, 0, lo, &basis(-t, -t, ue), &zero4, nu);
    edge_rows(&mut sys, 2, 4, hi, &basis(t, ue, t), &zero4, nu);
    let b1 = basis(ue, -t, ue);
    let b2 = basis(ue, ue, t);
    for order in 0..4 {
        let row = 4 + order;
        for (k, (d1, d2)) in b1.iter().zip(b2.iter()).enumerate() {
            put(
                &mut sys.0,
                row,
                k,
                -d1.get(order).copied().unwrap_or(T::ZERO),
            );
            put(
                &mut sys.0,
                row,
                4 + k,
                d2.get(order).copied().unwrap_or(T::ZERO),
            );
        }
        vput(&mut sys.1, row, if order == 3 { T::ONE } else { T::ZERO });
    }
    let x = gauss(sys.0, sys.1)?;
    let (c1, c2) = x.split_at(4);
    if u <= ue {
        Some(eval(c1, &basis(u, -t, ue), &zero4))
    } else {
        Some(eval(c2, &basis(u, ue, t), &zero4))
    }
}

/// Adds one Fourier term to `[w, mx, my, mxy]`.
fn accumulate<T: Float>(acc: [T; 4], nu: T, y: [T; 4], wfac: T, mfac: T, lx: T) -> [T; 4] {
    let [w, mx, my, mxy] = acc;
    let [y0, y1, y2, _] = y;
    let (sx, cx) = (lx.sin(), lx.cos());
    [
        w + wfac * y0 * sx,
        mx + mfac * (y0 - nu * y2) * sx,
        my + mfac * (nu * y0 - y2) * sx,
        mxy - (T::ONE - nu) * mfac * y1 * cx,
    ]
}

fn singular() -> Error {
    invalid("size", "the edge system is singular for this plate")
}

fn check_size<T: Float>([a, b]: [T; 2]) -> Result<(), Error> {
    check_positive("size", a)?;
    check_positive("size", b)
}

fn check_at<T: Float>(size: [T; 2], at: [T; 2], terms: u32) -> Result<(), Error> {
    let [a, b] = size;
    let [x, y] = at;
    check_range("at", x, T::ZERO, a)?;
    check_range("at", y, -(b / T::TWO), b / T::TWO)?;
    if terms == 0 {
        return Err(invalid("terms", "must be at least 1"));
    }
    Ok(())
}

/// Shared sum for the uniform and the hydrostatic load.
fn linear_load<T: Float>(
    plate: &Plate<T>,
    edges: [LevyEdge; 2],
    [a, b]: [T; 2],
    rho: [T; 2],
    [x, y]: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    let mut acc = [T::ZERO; 4];
    for m in (1..=terms).step_by(2) {
        let mf = T::from_u32(m);
        let lam = T::PI * mf / a;
        let t = lam * b * T::HALF;
        let c = T::from_f64(4.0) / (mf * T::PI);
        let mfac = c / (lam * lam);
        let wfac = mfac / (plate.d * (lam * lam));
        let yv = y_linear(plate.nu, t, lam * y, edges, rho).ok_or_else(singular)?;
        acc = accumulate(acc, plate.nu, yv, wfac, mfac, lam * x);
    }
    finite_result(acc)
}

/// Levy partial sum for a uniform load `q` and the edges `y = -b/2`, `y = +b/2` of any type.
///
/// Returns `[w, mx, my, mxy]` at `at = [x, y]` for `size = [a, b]` (`x` from the edge `x = 0`,
/// `y` from the middle). The edges `x = 0, a` are simply supported; `edges = [lo, hi]` gives
/// the edge at `y = -b/2` and the edge at `y = +b/2`. The sum is over odd `m <= terms`.
/// Signs as in [`crate::navier_uniform`]. The derivation is in the module doc.
///
/// # Usage
///
/// Plain call: `levy_edges_uniform(&plate, [LevyEdge::SimplySupported; 2], [a, b], q, [x, y],
/// terms)`. The other edge types make the same call with `Clamped` or `Free`. All lengths use
/// one unit, `q` is force per area, moments are force times length per length. With both edges
/// simply supported or both clamped the result equals [`crate::levy_simply_supported`] or
/// [`crate::levy_clamped`] within rounding.
///
/// # Errors
///
/// [`Error::InvalidInput`] if `size` is nonfinite or not positive (`"size"`), `q` is nonfinite
/// (`"q"`), `x` is outside `[0, a]` or `y` outside `[-b/2, b/2]` (`"at"`), or `terms` is zero
/// (`"terms"`), checked in that order; also `"result"` if the sum is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Plate, levy_edges::{levy_edges_uniform, LevyEdge}};
/// let plate = Plate::new(12.0_f64, 1.0, 0.3)?;
/// let edges = [LevyEdge::SimplySupported, LevyEdge::Free];
/// let [w, _, _, _] = levy_edges_uniform(&plate, edges, [2.0, 3.0], 1.0, [1.0, 0.0], 41)?;
/// assert!(w > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # See also
///
/// [`levy_edges_hydrostatic`], [`levy_edges_point`], [`crate::levy_simply_supported`].
///
/// Background: [Lévy solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # References
///
/// - Method: `docs/methods/levy_edges.md#levy_edges_uniform`.
/// - Status: complete.
pub fn levy_edges_uniform<T: Float>(
    plate: &Plate<T>,
    edges: [LevyEdge; 2],
    size: [T; 2],
    q: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    check_size(size)?;
    check_finite("q", q)?;
    check_at(size, at, terms)?;
    linear_load(plate, edges, size, [q, q], at, terms)
}

/// Levy partial sum for a load that varies linearly in `y` and is uniform in `x`.
///
/// `q = [q_lo, q_hi]` is the pressure at `y = -b/2` and at `y = +b/2`; for a hydrostatic load
/// use `[0.0, q_max]` (or the reverse). Other arguments, result and signs as in
/// [`levy_edges_uniform`].
///
/// # Usage
///
/// Plain call: `levy_edges_hydrostatic(&plate, edges, [a, b], [q_lo, q_hi], [x, y], terms)`.
/// `q` is force per area; `q = [q0, q0]` is the uniform load.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"size"`, `"q"` (either value nonfinite), `"at"`, `"terms"`, in that
/// order; `"result"` if the sum is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Plate, levy_edges::{levy_edges_hydrostatic, LevyEdge}};
/// let plate = Plate::new(12.0_f64, 1.0, 0.3)?;
/// let edges = [LevyEdge::Clamped, LevyEdge::Free];
/// let [w, _, _, _] =
///     levy_edges_hydrostatic(&plate, edges, [2.0, 3.0], [0.0, 1.0], [1.0, 0.5], 41)?;
/// assert!(w > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # See also
///
/// [`levy_edges_uniform`], [`levy_edges_point`].
///
/// Background: [Lévy solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # References
///
/// - Method: `docs/methods/levy_edges.md#levy_edges_hydrostatic`.
/// - Status: complete.
pub fn levy_edges_hydrostatic<T: Float>(
    plate: &Plate<T>,
    edges: [LevyEdge; 2],
    size: [T; 2],
    q: [T; 2],
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    check_size(size)?;
    check_finite("q", q[0])?;
    check_finite("q", q[1])?;
    check_at(size, at, terms)?;
    linear_load(plate, edges, size, q, at, terms)
}

/// Levy partial sum for a point load `p` at `load_at = [xi, eta]`.
///
/// Result and signs as in [`levy_edges_uniform`]; the sum is over all `m <= terms`. The load
/// must be inside the plate: `xi` in `[0, a]`, `eta` in the open interval `(-b/2, b/2)`.
/// The deflection converges as `1/m^4` and the moments slowly at the load point (the moments
/// are infinite there); do not evaluate the moments at `at == load_at`.
///
/// # Usage
///
/// Plain call: `levy_edges_point(&plate, edges, [a, b], p, [xi, eta], [x, y], terms)`. `p` is
/// a force; `p > 0` gives `w > 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"size"`, `"p"` (nonfinite), `"load_at"` (outside the plate or the
/// open interval), `"at"`, `"terms"`, in that order; `"result"` if the sum is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Plate, levy_edges::{levy_edges_point, LevyEdge}};
/// let plate = Plate::new(12.0_f64, 1.0, 0.3)?;
/// let edges = [LevyEdge::Free, LevyEdge::Free];
/// let [w, _, _, _] =
///     levy_edges_point(&plate, edges, [2.0, 3.0], 1.0, [1.0, 0.0], [1.0, 0.5], 41)?;
/// assert!(w > 0.0);
/// # Ok::<(), ricemath_plates_shells::Error>(())
/// ```
///
/// # See also
///
/// [`levy_edges_uniform`], [`levy_edges_hydrostatic`], [`crate::navier_point`].
///
/// Background: [Lévy solution for plates](https://en.wikipedia.org/wiki/Bending_of_plates).
///
/// # References
///
/// - Method: `docs/methods/levy_edges.md#levy_edges_point`.
/// - Status: complete.
pub fn levy_edges_point<T: Float>(
    plate: &Plate<T>,
    edges: [LevyEdge; 2],
    size: [T; 2],
    p: T,
    load_at: [T; 2],
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    let [a, b] = size;
    let [xi, eta] = load_at;
    check_size(size)?;
    check_finite("p", p)?;
    check_range("load_at", xi, T::ZERO, a)?;
    check_range("load_at", eta, -(b / T::TWO), b / T::TWO)?;
    if eta.abs() >= b / T::TWO {
        return Err(invalid("load_at", "the load must be inside the plate"));
    }
    check_at(size, at, terms)?;
    let [x, y] = at;
    let mut acc = [T::ZERO; 4];
    for m in 1..=terms {
        let lam = T::PI * T::from_u32(m) / a;
        let t = lam * b * T::HALF;
        let pm = T::TWO * p * (lam * xi).sin() / a;
        let mfac = pm / lam;
        let wfac = pm / (plate.d * (lam * lam * lam));
        let yv = y_line(plate.nu, t, lam * eta, lam * y, edges).ok_or_else(singular)?;
        acc = accumulate(acc, plate.nu, yv, wfac, mfac, lam * x);
    }
    finite_result(acc)
}

#[rustfmt::skip]
#[path = "generated/levy_edges.rs"]
mod forms;
pub use forms::*;

/// First-order independent uncertainty for [`levy_edges_uniform`].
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
/// [`levy_edges_uniform`] for the nominal calculation.
///
/// # References
///
/// - Same method as `levy_edges_uniform`; see its references.
/// - Status: complete.
pub fn levy_edges_uniform_u<T: Float>(
    plate: &MeasuredPlate<T>,
    edges: [LevyEdge; 2],
    size: [Measured<T>; 2],
    q: Measured<T>,
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = levy_edges_uniform(
        &plate.plain,
        edges,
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
            levy_edges_uniform(
                &Plate::new(e, h, nu).ok()?,
                edges,
                [size0, size1],
                q,
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}

/// First-order independent uncertainty for [`levy_edges_hydrostatic`].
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
/// [`levy_edges_hydrostatic`] for the nominal calculation.
///
/// # References
///
/// - Same method as `levy_edges_hydrostatic`; see its references.
/// - Status: complete.
pub fn levy_edges_hydrostatic_u<T: Float>(
    plate: &MeasuredPlate<T>,
    edges: [LevyEdge; 2],
    size: [Measured<T>; 2],
    q: [Measured<T>; 2],
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = levy_edges_hydrostatic(
        &plate.plain,
        edges,
        size.map(|v| v.value()),
        q.map(|v| v.value()),
        at.map(|v| v.value()),
        terms,
    );
    let [size0, size1] = size;
    let [q0, q1] = q;
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, size0, size1, q0, q1, at0, at1],
        ["e", "h", "nu", "size0", "size1", "q0", "q1", "at0", "at1"],
        nominal,
        |&[e, h, nu, size0, size1, q0, q1, at0, at1]| {
            levy_edges_hydrostatic(
                &Plate::new(e, h, nu).ok()?,
                edges,
                [size0, size1],
                [q0, q1],
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}

/// First-order independent uncertainty for [`levy_edges_point`].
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
/// [`levy_edges_point`] for the nominal calculation.
///
/// # References
///
/// - Same method as `levy_edges_point`; see its references.
/// - Status: complete.
pub fn levy_edges_point_u<T: Float>(
    plate: &MeasuredPlate<T>,
    edges: [LevyEdge; 2],
    size: [Measured<T>; 2],
    p: Measured<T>,
    load_at: [Measured<T>; 2],
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = levy_edges_point(
        &plate.plain,
        edges,
        size.map(|v| v.value()),
        p.value(),
        load_at.map(|v| v.value()),
        at.map(|v| v.value()),
        terms,
    );
    let [size0, size1] = size;
    let [load_at0, load_at1] = load_at;
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [
            plate.e, plate.h, plate.nu, size0, size1, p, load_at0, load_at1, at0, at1,
        ],
        [
            "e", "h", "nu", "size0", "size1", "p", "load_at0", "load_at1", "at0", "at1",
        ],
        nominal,
        |&[e, h, nu, size0, size1, p, load_at0, load_at1, at0, at1]| {
            levy_edges_point(
                &Plate::new(e, h, nu).ok()?,
                edges,
                [size0, size1],
                p,
                [load_at0, load_at1],
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}
