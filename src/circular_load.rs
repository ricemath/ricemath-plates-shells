//! Solid circular plate under a central point load and under a uniform load on a central
//! disk (patch).
//!
//! A solid circular plate of radius `a` with a simply supported or clamped edge carries either
//! the central point force `p` or the uniform pressure `q` on the disk `r <= c` (positive in
//! the direction of positive `w`). The result at the radius `r` is `[w, slope, mr, mt, qr]`,
//! with the same signs as [`crate::circular::circular_uniform`]:
//! `Mr = -D (w'' + nu w' / r)`, `Mt = -D (w' / r + nu w'')`.
//!
//! `p` is the total force of the point load and `q` the pressure on the disk. The method uses
//! `D = plate.d`, `nu = plate.nu`, `T::PI` and `l(x, y) = x.ln_ratio(y)` (`ln(x / y)`,
//! accurate when `x / y` is near 1). It writes `1 - rho^2` as
//! `om = (a - r) / a * ((a + r) / a)`. The operation order (left to right as written):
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

use crate::error::{Error, check_finite, check_positive, check_range, invalid};
use crate::float::Float;
use crate::plate::{Edge, Plate};

/// The deflection, slope, bending moments and shear of a solid circular plate of radius `a`
/// under the central point force `p`, at the radius `r`: `[w, slope, mr, mt, qr]`.
///
/// The edge at `r = a` is simply supported or clamped (`edge`). With `rho = r / a`,
/// `lg = ln(r / a)`, `om = (a - r) / a * ((a + r) / a)` and `k = p a^2 / (16 pi D)`:
///
/// ```text
/// clamped:           w = k (2 rho^2 lg + om),  slope = (p r /(4 pi D)) lg
/// simply supported:  w = k (((3 + nu) / (1 + nu)) om + 2 rho^2 lg)
/// both:              qr = -p / (2 pi r)
/// ```
///
/// The operation order is in the module doc. `r = 0` is not a valid input: the moments grow
/// without bound at the load.
///
/// # Usage
///
/// Use it for a solid round plate with one force `p` at the centre. For a pressure use
/// [`circular_patch`] (a disk) or [`circular_uniform`](crate::circular_uniform) (the whole
/// plate). Give `a`, `r` in one length unit and `p` in force (`spec/circular_load.yaml`):
/// `a` finite and > 0, `p` finite, `r` in `(0, a]`. The spec lists `f32` and `f64`; use
/// `f64` near `r = 0`, where the moments grow. Common mistakes: `r = 0` (the load point),
/// and `p` as a force per area.
///
/// # Errors
///
/// `InvalidInput` `"a"` when `a` is not finite and > 0; `"p"` when `p` is not finite; `"r"`
/// when `r` is not finite or not in `(0, a]`.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::circular_load::circular_point;
/// use ricemath_plates_shells::{Edge, Plate};
/// let plate = Plate::new(12.0_f64, 1.0, 0.0).unwrap(); // D = 1
/// let pi = core::f64::consts::PI;
/// let [w, slope, mr, mt, qr] =
///     circular_point(&plate, Edge::Clamped, 1.0, 4.0 * pi, 1.0).unwrap();
/// assert_eq!((w, slope, mr, mt, qr), (0.0, 0.0, -1.0, 0.0, -2.0));
/// ```
///
/// # See also
///
/// - [`circular_patch`]: a pressure on a central disk, finite at `r = 0`.
/// - [`circular_uniform`](crate::circular_uniform): a pressure on the whole plate.
/// - [`Plate::new`](crate::Plate::new): the plate this function needs.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/circular_load.md#circular_point`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn circular_point<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    p: T,
    r: T,
) -> Result<[T; 5], Error> {
    check_positive("a", a)?;
    check_finite("p", p)?;
    // `(0, a]`: `check_positive` rejects a non-finite or non-positive radius, then the edge.
    check_positive("r", r)?;
    if r > a {
        return Err(invalid("r", "must be finite and in its stated range"));
    }
    let nu = plate.nu;
    let (one, two, three) = (T::ONE, T::TWO, T::from_f64(3.0));
    let four = T::from_f64(4.0);
    let sixteen = T::from_f64(16.0);
    let pi = T::PI;
    let rho = r / a;
    let lg = r.ln_ratio(a);
    let om = (a - r) / a * ((a + r) / a);
    let k = p / (sixteen * pi) * (a * a) / plate.d;
    let m4 = p / (four * pi);
    let sk = p / (four * pi) * r / plate.d;
    let (w, slope, mr, mt) = match edge {
        Edge::Clamped => (
            k * (two * rho * rho * lg + om),
            sk * lg,
            -(m4 * (one + (one + nu) * lg)),
            -(m4 * (nu + (one + nu) * lg)),
        ),
        Edge::SimplySupported => {
            let cc = (three + nu) / (one + nu);
            (
                k * (cc * om + two * rho * rho * lg),
                sk * (lg - one / (one + nu)),
                -(m4 * (one + nu) * lg),
                m4 * ((one - nu) - (one + nu) * lg),
            )
        }
    };
    let out = [w, slope, mr, mt, -(p / (two * pi)) / r];
    if !out.iter().all(|v| v.is_finite()) {
        return Err(invalid("r", "the result is outside the finite range"));
    }
    Ok(out)
}

/// The deflection, slope, bending moments and shear of a solid circular plate of radius `a`
/// under the uniform pressure `q` on the central disk `r <= c`, at the radius `r`:
/// `[w, slope, mr, mt, qr]`.
///
/// The edge at `r = a` is simply supported or clamped (`edge`). Inside the disk the slope is
/// `(q a^3 / (16 D)) (rho^3 + k1 rho)`; outside it is
/// `(q a^3 / (16 D)) (g^4 / rho + 4 g^2 rho ln(r / c) + k1 rho)`, with `g = c / a`,
/// `rho = r / a` and `k1` from the edge (the module doc). `c = a` is the uniform load on the
/// whole plate. The shear follows statics: `qr = -q r / 2` for `r <= c` and
/// `qr = -q c^2 / (2 r)` outside the disk.
///
/// # Usage
///
/// Use it for a pressure `q` on a central disk of radius `c` of a solid round plate. For a
/// pressure on the whole plate use [`circular_uniform`](crate::circular_uniform) (or `c = a`
/// here); for a point force use [`circular_point`]. Give `a`, `c`, `r` in one length unit and
/// `q` in force per area (`spec/circular_load.yaml`): `a` > 0, `q` finite, `c` in `(0, a]`,
/// `r` in `[0, a]`. The spec lists `f32` and `f64`. Common mistakes: `c` as a diameter, and
/// `c` larger than `a`.
///
/// # Errors
///
/// `InvalidInput` `"a"` when `a` is not finite and > 0; `"q"` when `q` is not finite; `"c"`
/// when `c` is not finite or not in `(0, a]`; `"r"` when `r` is not finite or not in `[0, a]`.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::circular_load::circular_patch;
/// use ricemath_plates_shells::{Edge, Plate};
/// let plate = Plate::new(12.0_f64, 1.0, 0.0).unwrap(); // D = 1
/// // q a^4 / (64 D) at the centre when the loaded disk is the whole plate.
/// let [w, slope, mr, mt, qr] =
///     circular_patch(&plate, Edge::Clamped, 1.0, 64.0, 1.0, 0.0).unwrap();
/// assert_eq!((w, slope, mr, mt, qr), (1.0, 0.0, 4.0, 4.0, 0.0));
/// ```
///
/// # See also
///
/// - [`circular_uniform`](crate::circular_uniform): the whole plate loaded (`c = a`).
/// - [`circular_point`]: a point force at the centre instead of a disk.
/// - [`Plate::new`](crate::Plate::new): the plate this function needs.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/circular_load.md#circular_patch`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn circular_patch<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    q: T,
    c: T,
    r: T,
) -> Result<[T; 5], Error> {
    check_positive("a", a)?;
    check_finite("q", q)?;
    // `(0, a]`: a zero or negative disk radius is `"c"`, and so is a disk past the edge.
    check_positive("c", c)?;
    if c > a {
        return Err(invalid("c", "must be finite and in its stated range"));
    }
    check_range("r", r, T::ZERO, a)?;
    let nu = plate.nu;
    let (one, two) = (T::ONE, T::TWO);
    let (three, four) = (T::from_f64(3.0), T::from_f64(4.0));
    let sixteen = T::from_f64(16.0);
    let g = c / a;
    let rho = r / a;
    let lg = c.ln_ratio(a);
    let g2 = g * g;
    let g4 = g2 * g2;
    let rho_sq = rho * rho;
    let k1 = match edge {
        Edge::Clamped => four * g2 * lg - g4,
        Edge::SimplySupported => {
            ((one - nu) * g4 + four * g2 * ((one + nu) * lg - one)) / (one + nu)
        }
    };
    let kk = q / plate.d * a * a * a / sixteen;
    let m16 = q * a * a / sixteen;
    let omg = (a - c) / a * ((a + c) / a);
    if r <= c {
        let wg = -(a * kk) * (-((g4 + two * g2) * lg) + (k1 / two - g2) * omg);
        let d2 = (c - r) / a * ((c + r) / a);
        let w = wg - a * kk * (d2 * ((g2 + rho_sq) / four + k1 / two));
        let slope = kk * rho * (rho_sq + k1);
        let mr = -(m16 * ((three + nu) * rho_sq + (one + nu) * k1));
        let mt = -(m16 * ((one + three * nu) * rho_sq + (one + nu) * k1));
        let qr = -(q * r) / two;
        finite_out([w, slope, mr, mt, qr])
    } else {
        let lr = r.ln_ratio(a);
        let lrg = r.ln_ratio(c);
        let om = (a - r) / a * ((a + r) / a);
        let w = -(a * kk)
            * (-(g4 * lr) - two * g2 * lg - two * g2 * rho_sq * lrg + (k1 / two - g2) * om);
        let slope = kk * (g4 / rho + four * g2 * rho * lrg + k1 * rho);
        let mr = -(m16
            * (four * g2 * ((one + nu) * lrg + one) + (one + nu) * k1 - (one - nu) * g4 / rho_sq));
        let mt = -(m16
            * (four * g2 * ((one + nu) * lrg + nu) + (one + nu) * k1 + (one - nu) * g4 / rho_sq));
        let qr = -(q * c * (c / r)) / two;
        finite_out([w, slope, mr, mt, qr])
    }
}

/// Returns the five values, or an error when one is outside the finite range.
fn finite_out<T: Float>(out: [T; 5]) -> Result<[T; 5], Error> {
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err(invalid("q", "the result is outside the finite range"))
    }
}

/// First-order uncertainty for [`circular_point`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{circular_load::circular_point_u, uncertain::Measured, Plate, Edge};
/// let plate = Plate::new_u(Measured::exact(12.0_f64), Measured::exact(1.0), Measured::exact(0.3)).unwrap();
/// let result = circular_point_u(&plate, Edge::Clamped, Measured::exact(2.0), Measured::exact(3.0), Measured::exact(0.7)).unwrap();
/// assert!(result.w.is_ok());
/// ```
/// # See also
/// [`circular_point_propagate`] for full gradients and correlations.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `circular_point`; see its references.
/// - Status: complete.
pub fn circular_point_u<T: Float>(
    plate: &crate::uncertain::MeasuredPlate<T>,
    edge: Edge,
    a: crate::uncertain::Measured<T>,
    p: crate::uncertain::Measured<T>,
    r: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Circular<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Point,
        edge,
        [
            plate.e.value(),
            plate.h.value(),
            plate.nu.value(),
            a.value(),
            p.value(),
            r.value(),
        ],
        [
            plate.e.std_dev(),
            plate.h.std_dev(),
            plate.nu.std_dev(),
            a.std_dev(),
            p.std_dev(),
            r.std_dev(),
        ],
        None,
        false,
        || circular_point(&plate.plain, edge, a.value(), p.value(), r.value()),
    )
    .map(crate::uncertain::circular)
}

/// Full exact gradient and correlated uncertainty for [`circular_point`].
/// # Usage
/// Arrays are ordered `[e, h, nu, a, p, r]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{circular_load::circular_point_propagate, Edge};
/// let result = circular_point_propagate(Edge::Clamped, [12.0, 1.0, 0.3, 2.0, 3.0, 0.7_f64], [0.0; 6], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`circular_point_u`] for measured arguments.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `circular_point`; see its references.
/// - Status: complete.
pub fn circular_point_propagate<T: Float>(
    edge: Edge,
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<crate::uncertain::Fields<T, 6, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Point,
        edge,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [e, h, nu, a, p, r] = values;
            let plate = Plate::new(e, h, nu)?;
            circular_point(&plate, edge, a, p, r)
        },
    )
}

/// First-order uncertainty for [`circular_patch`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{circular_load::circular_patch_u, uncertain::Measured, Plate, Edge};
/// let plate = Plate::new_u(Measured::exact(12.0_f64), Measured::exact(1.0), Measured::exact(0.3)).unwrap();
/// let result = circular_patch_u(&plate, Edge::Clamped, Measured::exact(2.0), Measured::exact(3.0), Measured::exact(0.8), Measured::exact(0.7)).unwrap();
/// assert!(result.w.is_ok());
/// ```
/// # See also
/// [`circular_patch_propagate`] for full gradients and correlations.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `circular_patch`; see its references.
/// - Status: complete.
pub fn circular_patch_u<T: Float>(
    plate: &crate::uncertain::MeasuredPlate<T>,
    edge: Edge,
    a: crate::uncertain::Measured<T>,
    q: crate::uncertain::Measured<T>,
    c: crate::uncertain::Measured<T>,
    r: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Circular<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Patch,
        edge,
        [
            plate.e.value(),
            plate.h.value(),
            plate.nu.value(),
            a.value(),
            q.value(),
            c.value(),
            r.value(),
        ],
        [
            plate.e.std_dev(),
            plate.h.std_dev(),
            plate.nu.std_dev(),
            a.std_dev(),
            q.std_dev(),
            c.std_dev(),
            r.std_dev(),
        ],
        None,
        false,
        || {
            circular_patch(
                &plate.plain,
                edge,
                a.value(),
                q.value(),
                c.value(),
                r.value(),
            )
        },
    )
    .map(crate::uncertain::circular)
}

/// Full exact gradient and correlated uncertainty for [`circular_patch`].
/// # Usage
/// Arrays are ordered `[e, h, nu, a, q, c, r]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{circular_load::circular_patch_propagate, Edge};
/// let result = circular_patch_propagate(Edge::Clamped, [12.0, 1.0, 0.3, 2.0, 3.0, 0.8, 0.7_f64], [0.0; 7], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`circular_patch_u`] for measured arguments.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `circular_patch`; see its references.
/// - Status: complete.
pub fn circular_patch_propagate<T: Float>(
    edge: Edge,
    values: [T; 7],
    std_devs: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<crate::uncertain::Fields<T, 7, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Patch,
        edge,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [e, h, nu, a, q, c, r] = values;
            let plate = Plate::new(e, h, nu)?;
            circular_patch(&plate, edge, a, q, c, r)
        },
    )
}

#[rustfmt::skip]
#[path = "generated/circular_load.rs"]
mod forms;
pub use forms::*;
