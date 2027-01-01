//! Solid circular plate under a point force that is not at the centre, with a simply
//! supported or clamped edge.
//!
//! The plate has radius `a`. The force `p` acts at the radius `c` on the line `theta = 0`
//! (positive in the direction of positive `w`, like [`crate::circular_load::circular_point`]).
//! The result at the point `(r, theta)` is `[w, mr, mt, mrt]`: the deflection, the radial and
//! tangential bending moments and the twisting moment per unit length. The signs follow
//! `Mr = -D (w_rr + nu (w_r / r + w_tt / r^2))`, `Mt = -D (w_r / r + w_tt / r^2 + nu w_rr)`,
//! `Mrt = -D (1 - nu) (w_rt / r - w_t / r^2)` (`w_t`, `w_tt`, `w_rt`: derivatives with
//! respect to `theta`).
//!
//! # Method
//!
//! With `x = r / a` and `xi = c / a` the load is the Fourier series
//! `p / (2 pi c) delta(r - c) (1 + 2 sum cos(n theta))`. The plate has the form
//! `w = (p a^2 / (2 pi D)) sum e_n u_n(x) cos(n theta)` with `e_0 = 1` and `e_n = 2`. Each
//! `u_n` solves the radial biharmonic equation for the mode `n`. It has the regular terms
//! `x^n` and `x^(n+2)` for `x < xi`, and it changes at `x = xi` only by the jump `1 / xi` of
//! `u'''`. The jump part, written with `y = x / xi`, is `xi^2 h_n(y)` with
//!
//! ```text
//! n >= 2: h = ((y^(2-n) - y^n) / (n (n-1)) + (y^(n+2) - y^(-n)) / (n (n+1))) / 8
//! n = 1:  h = (y^3 - 1 / y - 4 y ln y) / 16
//! n = 0:  h = (1 + ln y + (ln y - 1) y^2) / 4
//! ```
//!
//! The two edge conditions at `x = 1` fix the coefficients of `x^n` and `x^(n+2)`: clamped
//! `u = u' = 0`, simply supported `u = 0` and `u'' + nu u' = 0`. For `n >= 2` the code writes
//! the solution for `x >= xi` with the decaying terms `x^(-n)` and `x^(2-n)` and, for
//! `x < xi`, with the ratio `(x / xi)^n`, so no large terms cancel. The angle uses the
//! recurrence for `cos(n theta)` and `sin(n theta)`.
//!
//! The sum is the partial sum over `n = 0 ..= terms`. For a point not at the load it
//! converges like `(min(r, c) / max(r, c))^n`, so use more terms when `r` is close to `c`.
//! At `r = c`, `theta = 0` the moments are infinite and the call is rejected. For `c = 0` the
//! result is the centre-load result of [`crate::circular_load::circular_point`] with
//! `mrt = 0`.
//!
//! Inputs, checked in this order: `a` finite and > 0 (`"a"`); `p` finite (`"p"`); `c` finite
//! and in `[0, a)` (`"c"`); `at` finite with `r` in `(0, a]` (`"at"`), and not the load point;
//! `terms >= 1` (`"terms"`).

use crate::circular_load::circular_point;
use crate::error::{Error, check_finite, check_positive, check_range, invalid};
use crate::float::Float;
use crate::plate::{Edge, Plate};
use crate::uncertain::{Measured, MeasuredPlate, Uncertain, UncertainError};

/// A radial mode value and its first two derivatives with respect to `x`.
#[derive(Clone, Copy)]
struct Radial<T> {
    u: T,
    d1: T,
    d2: T,
}

impl<T: Float> Radial<T> {
    fn zero() -> Self {
        Self {
            u: T::ZERO,
            d1: T::ZERO,
            d2: T::ZERO,
        }
    }

    /// Add `v`, a term proportional to `x^p`.
    fn power(&mut self, v: T, p: T, x: T) {
        self.add3(v, v * p / x, v * p * (p - T::ONE) / (x * x));
    }

    fn add3(&mut self, u: T, d1: T, d2: T) {
        self.u = self.u + u;
        self.d1 = self.d1 + d1;
        self.d2 = self.d2 + d2;
    }
}

/// The coefficients `(e, f)` of `x^n` and `x^(n+2)` that cancel the state `k` (value, slope
/// and second derivative at `x = 1`) of the other terms at the edge.
fn edge_pair<T: Float>(clamped: bool, nu: T, n: T, k: [T; 3]) -> (T, T) {
    let [k0, k1, k2] = k;
    let f = if clamped {
        (n * k0 - k1) / T::TWO
    } else {
        let m1 = n * (n - T::ONE + nu);
        let m2 = (n + T::TWO) * (n + T::ONE + nu);
        (m1 * k0 - k2 - nu * k1) / (m2 - m1)
    };
    (-k0 - f, f)
}

/// The jump part `h` of the modes `n = 0` and `n = 1`, with its first two derivatives.
fn h_low<T: Float>(n: u32, y: T) -> [T; 3] {
    let (one, two, four) = (T::ONE, T::TWO, T::from_f64(4.0));
    let l = y.ln();
    if n == 0 {
        [
            (one + l + (l - one) * y * y) / four,
            (one / y + y * (two * l - one)) / four,
            (two * l + one - one / (y * y)) / four,
        ]
    } else {
        let s = T::from_f64(16.0);
        [
            (y * y * y - one / y - four * y * l) / s,
            (T::from_f64(3.0) * y * y + one / (y * y) - four * l - four) / s,
            (T::from_f64(6.0) * y - two / (y * y * y) - four / y) / s,
        ]
    }
}

/// The mode `n = 0` or `n = 1` at `x`, for the load radius `xi`.
fn low_mode<T: Float>(n: u32, clamped: bool, nu: T, xi: T, x: T) -> Radial<T> {
    let nf = T::from_f64(f64::from(n));
    let edge = h_low(n, T::ONE / xi);
    let state = [xi * xi * edge[0], xi * edge[1], edge[2]];
    let (a, b) = edge_pair(clamped, nu, nf, state);
    let mut m = Radial::zero();
    let xn = if n == 0 { T::ONE } else { x };
    m.power(a * xn, nf, x);
    m.power(b * xn * x * x, nf + T::TWO, x);
    if x > xi {
        let h = h_low(n, x / xi);
        m.add3(xi * xi * h[0], xi * h[1], h[2]);
    }
    m
}

/// The mode `n >= 2` at `x`. `pow = [xi^n, x^n, q^n]` with `q = xi / x` for `x >= xi` and
/// `q = x / xi` for `x < xi`; `xs = [xi, x]`.
fn high_mode<T: Float>(n: u32, clamped: bool, nu: T, pow: [T; 3], xs: [T; 2]) -> Radial<T> {
    let [s, xn, rn] = pow;
    let [xi, x] = xs;
    let (one, two) = (T::ONE, T::TWO);
    let nf = T::from_f64(f64::from(n));
    let c1 = -(one / (T::from_f64(8.0) * nf * (nf - one)));
    let c2 = one / (T::from_f64(8.0) * nf * (nf + one));
    // The decaying terms c3 x^(-n) and c4 x^(2-n), both divided by `s`.
    let (ch, dh) = (-(c2 * xi * xi), -c1);
    let k = [
        ch + dh,
        -(nf * ch) + (two - nf) * dh,
        nf * (nf + one) * ch + (nf - one) * (nf - two) * dh,
    ];
    let (e, f) = edge_pair(clamped, nu, nf, k);
    let mut m = Radial::zero();
    m.power(e * s * xn, nf, x);
    m.power(f * s * xn * x * x, nf + two, x);
    if x >= xi {
        m.power(ch * rn, -nf, x);
        m.power(dh * x * x * rn, two - nf, x);
    } else {
        let z = x / xi;
        m.power(-(c1 * xi * xi * rn), nf, x);
        m.power(-(c2 * xi * xi * rn * z * z), nf + two, x);
    }
    m
}

/// The deflection and the moments of a solid circular plate of radius `a` under the force
/// `p` at the radius `c`, at the point `at = [r, theta]`: `[w, mr, mt, mrt]`.
///
/// The edge is simply supported or clamped (`edge`). The method, the sign convention and the
/// convergence of the partial sum over `n = 0 ..= terms` are in the module doc.
///
/// # Usage
///
/// Use it for a round plate loaded by one force away from the centre. For the centre use
/// [`circular_point`]. Give `a`, `c`, `r` in one length unit, `p` in force and `theta` in
/// radians. `w` is a length, the moments are force times length per length. Common mistakes:
/// `r = c` with `theta = 0` (the load point), and too few `terms` when `r` is near `c`.
///
/// # Errors
///
/// `InvalidInput` `"a"` when `a` is not finite and > 0; `"p"` when `p` is not finite; `"c"`
/// when `c` is not finite or not in `[0, a)`; `"at"` when `r` is not in `(0, a]`, `theta` is
/// not finite, or the point is the load point; `"terms"` when `terms` is 0; `"result"` when
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::circular_offcentre::circular_offcentre;
/// use ricemath_plates_shells::{Edge, Plate};
/// let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
/// let [w, _, _, _] =
///     circular_offcentre(&plate, Edge::Clamped, 1.0, 1.0, 0.5, [0.5, 1.0], 60).unwrap();
/// assert!(w > 0.0);
/// ```
///
/// # See also
///
/// - [`circular_point`]: the force at the centre.
///
/// Background: [Fourier series](https://en.wikipedia.org/wiki/Fourier_series).
///
/// # References
///
/// - Method: `docs/methods/circular_offcentre.md#circular_offcentre`.
/// - Status: complete.
pub fn circular_offcentre<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    p: T,
    c: T,
    at: [T; 2],
    terms: u32,
) -> Result<[T; 4], Error> {
    check_positive("a", a)?;
    check_finite("p", p)?;
    check_range("c", c, T::ZERO, a)?;
    if c >= a {
        return Err(invalid("c", "must be finite and in [0, a)"));
    }
    let [r, theta] = at;
    check_positive("at", r)?;
    check_finite("at", theta)?;
    if r > a {
        return Err(invalid("at", "r must be finite and in (0, a]"));
    }
    let (ct, st) = (theta.cos(), theta.sin());
    if r == c && ct == T::ONE {
        return Err(invalid("at", "the moments are infinite at the load point"));
    }
    if terms == 0 {
        return Err(invalid("terms", "must be at least 1"));
    }
    if c == T::ZERO {
        let [w, _, mr, mt, _] = circular_point(plate, edge, a, p, r)?;
        return Ok([w, mr, mt, T::ZERO]);
    }
    let clamped = edge == Edge::Clamped;
    let nu = plate.nu;
    let (x, xi) = (r / a, c / a);
    let ratio = if x >= xi { xi / x } else { x / xi };
    let (mut s, mut xn, mut rn) = (T::ONE, T::ONE, T::ONE);
    let (mut cn, mut sn) = (T::ONE, T::ZERO);
    let (mut sum_w, mut sum_radial, mut sum_hoop, mut sum_twist) =
        (T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    for n in 0..=terms {
        let nf = T::from_f64(f64::from(n));
        let m = match n {
            0 | 1 => low_mode(n, clamped, nu, xi, x),
            _ => high_mode(n, clamped, nu, [s, xn, rn], [xi, x]),
        };
        let e = if n == 0 { T::ONE } else { T::TWO };
        let tan = m.d1 / x - nf * nf * m.u / (x * x);
        sum_w = sum_w + e * m.u * cn;
        sum_radial = sum_radial + e * (m.d2 + nu * tan) * cn;
        sum_hoop = sum_hoop + e * (tan + nu * m.d2) * cn;
        sum_twist = sum_twist + e * nf * (m.u / (x * x) - m.d1 / x) * sn;
        s = s * xi;
        xn = xn * x;
        rn = rn * ratio;
        (cn, sn) = (cn * ct - sn * st, sn * ct + cn * st);
    }
    let two_pi = T::TWO * T::PI;
    let k = -(p / two_pi);
    let out = [
        p * a * a / (two_pi * plate.d) * sum_w,
        k * sum_radial,
        k * sum_hoop,
        k * (T::ONE - nu) * sum_twist,
    ];
    if !out.iter().all(|v| v.is_finite()) {
        return Err(invalid("result", "the result is outside the finite range"));
    }
    Ok(out)
}

#[rustfmt::skip]
#[path = "generated/circular_offcentre.rs"]
mod forms;
pub use forms::*;

/// First-order independent uncertainty for [`circular_offcentre`].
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
/// [`circular_offcentre`] for the nominal calculation.
///
/// # References
///
/// - Same method as `circular_offcentre`; see its references.
/// - Status: complete.
pub fn circular_offcentre_u<T: Float>(
    plate: &MeasuredPlate<T>,
    edge: Edge,
    a: Measured<T>,
    p: Measured<T>,
    c: Measured<T>,
    at: [Measured<T>; 2],
    terms: u32,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = circular_offcentre(
        &plate.plain,
        edge,
        a.value(),
        p.value(),
        c.value(),
        at.map(|v| v.value()),
        terms,
    );
    let [at0, at1] = at;
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, a, p, c, at0, at1],
        ["e", "h", "nu", "a", "p", "c", "at0", "at1"],
        nominal,
        |&[e, h, nu, a, p, c, at0, at1]| {
            circular_offcentre(
                &Plate::new(e, h, nu).ok()?,
                edge,
                a,
                p,
                c,
                [at0, at1],
                terms,
            )
            .ok()
        },
    )
}
