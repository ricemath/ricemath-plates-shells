//! Annular plate (a circular plate with a central hole) with a free inner edge, under a
//! uniform load or under a line load on the inner edge.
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
//! Hard cases in the fixtures: `b / a` = 0.01 and 0.99 (a thin ring), `r` next to `a`.

use crate::error::{Error, check_finite, check_positive, check_range, finite_result, invalid};
use crate::float::Float;
use crate::plate::{Edge, Plate};

/// Dimensionless geometry shared by both loads, in the operation order of the module doc.
#[derive(Clone, Copy)]
struct Geom<T> {
    nu: T,
    a: T,
    b: T,
    r: T,
    rho: T,
    rho2: T,
    be2: T,
    lg: T,
    lb: T,
    om: T,
    omb: T,
    den: T,
}

/// Checks `a`, `b`, the load and `r` in that order, then builds [`Geom`].
fn prepare<T: Float>(
    plate: &Plate<T>,
    a: T,
    b: T,
    load: T,
    load_name: &'static str,
    r: T,
) -> Result<Geom<T>, Error> {
    check_positive("a", a)?;
    // `(0, a)` is open: `b = a` is not a ring, so `check_range` (a closed interval) does not fit.
    if !(b.is_finite() && b > T::ZERO && b < a) {
        return Err(invalid("b", "must be finite and in (0, a)"));
    }
    check_finite(load_name, load)?;
    check_range("r", r, b, a)?;
    let nu = plate.nu;
    let rho = r / a;
    let be = b / a;
    let lg = r.ln_ratio(a);
    let lb = b.ln_ratio(a);
    let rho2 = rho * rho;
    let be2 = be * be;
    let om = (a - r) / a * ((a + r) / a);
    let omb = (a - b) / a * ((a + b) / a);
    let den = (T::ONE + nu) * be2 + (T::ONE - nu);
    Ok(Geom {
        nu,
        a,
        b,
        r,
        rho,
        rho2,
        be2,
        lg,
        lb,
        om,
        omb,
        den,
    })
}

/// `[w, slope, mr, mt, qr]` of the uniform pressure, in the module-doc order.
fn uniform_values<T: Float>(edge: Edge, q: T, d: T, g: &Geom<T>) -> [T; 5] {
    let (one, two) = (T::ONE, T::TWO);
    let three = T::from_f64(3.0);
    let four = T::from_f64(4.0);
    let sixteen = T::from_f64(16.0);
    let Geom {
        nu,
        a,
        b,
        r,
        rho,
        rho2,
        be2,
        lg,
        lb,
        om,
        omb,
        den,
    } = *g;
    let (c1, c2) = match edge {
        Edge::Clamped => {
            let rhs1 = be2 * (four * (one + nu) * lb + (one - nu));
            let c2 = -((rhs1 + (one + nu)) * be2) / den;
            (-one - c2, c2)
        }
        Edge::SimplySupported => {
            let c2 =
                -(be2 * ((three + nu) * omb + four * (one + nu) * be2 * lb)) / ((one - nu) * omb);
            let c1 = (four * be2 - (three + nu) + (one - nu) * c2) / (one + nu);
            (c1, c2)
        }
    };
    let kk = q / d * a * a * a / sixteen;
    let m = q * a * a / sixteen;
    let w = -(a * kk)
        * (om * (one + rho2) / four + be2 * om + two * be2 * rho2 * lg + c1 * om / two - c2 * lg);
    let slope = kk * (rho * rho2 - four * be2 * rho * lg + c1 * rho + c2 / rho);
    let mr = -(m
        * ((three + nu) * rho2 - four * be2 * ((one + nu) * lg + one) + (one + nu) * c1
            - (one - nu) * c2 / rho2));
    let mt = -(m
        * ((one + three * nu) * rho2 - four * be2 * ((one + nu) * lg + nu)
            + (one + nu) * c1
            + (one - nu) * c2 / rho2));
    let qr = -(q * a / two) * ((r - b) / a * ((r + b) / a) / rho);
    [w, slope, mr, mt, qr]
}

/// `[w, slope, mr, mt, qr]` of the inner line load, in the module-doc order.
fn inner_values<T: Float>(edge: Edge, p: T, d: T, g: &Geom<T>) -> [T; 5] {
    let (one, two, nu) = (T::ONE, T::TWO, g.nu);
    let four = T::from_f64(4.0);
    let (c1, c2) = match edge {
        Edge::Clamped => {
            let c2 = ((one + nu) * g.lb + one) * g.be2 / g.den;
            (-c2, c2)
        }
        Edge::SimplySupported => {
            let c2 = (one + nu) * g.lb * g.be2 / ((one - nu) * g.omb);
            let c1 = (-one + (one - nu) * c2) / (one + nu);
            (c1, c2)
        }
    };
    let m = p / (four * T::PI);
    let kk = m * g.a / d;
    let w = -(g.a * kk) * (-(g.om / four) - g.rho2 * g.lg / two + c1 * g.om / two - c2 * g.lg);
    let slope = kk * (g.rho * g.lg + c1 * g.rho + c2 / g.rho);
    let mr = -(m * ((one + nu) * g.lg + one + (one + nu) * c1 - (one - nu) * c2 / g.rho2));
    let mt = -(m * ((one + nu) * g.lg + nu + (one + nu) * c1 + (one - nu) * c2 / g.rho2));
    let qr = -(p / (two * T::PI)) / g.r;
    [w, slope, mr, mt, qr]
}

/// The deflection, slope, bending moments and shear of an annular plate under the uniform
/// pressure `q`, at the radius `r`: `[w, slope, mr, mt, qr]`.
///
/// The plate runs from the free inner edge `b` to the outer edge `a` (`edge` is simply
/// supported or clamped). With `D = plate.d` and the symbols of the module doc (`rho = r / a`,
/// `be = b / a`, `lg = ln(r / a)`, `lb = ln(b / a)` by `ln_ratio`, `om` and `omb` the grouped
/// gaps, `den = (1 + nu) be^2 + (1 - nu)`):
///
/// ```text
/// clamped: rhs1 = be^2 (4 (1 + nu) lb + (1 - nu)); c2 = -((rhs1 + 1 + nu) be^2) / den; c1 = -1 - c2
/// simply supported: c2 = -(be^2 ((3 + nu) omb + 4 (1 + nu) be^2 lb)) / ((1 - nu) omb)
///                   c1 = (4 be^2 - (3 + nu) + (1 - nu) c2) / (1 + nu)
/// kk = q / D * a^3 / 16;  m = q a^2 / 16
/// w = -(a kk) (om (1 + rho^2) / 4 + be^2 om + 2 be^2 rho^2 lg + c1 om / 2 - c2 lg)
/// slope = kk (rho^3 - 4 be^2 rho lg + c1 rho + c2 / rho)
/// mr = -m ((3 + nu) rho^2 - 4 be^2 ((1 + nu) lg + 1) + (1 + nu) c1 - (1 - nu) c2 / rho^2)
/// mt = -m ((1 + 3 nu) rho^2 - 4 be^2 ((1 + nu) lg + nu) + (1 + nu) c1 + (1 - nu) c2 / rho^2)
/// qr = -(q a / 2) ((r - b) / a * (r + b) / a / rho)
/// ```
///
/// # Errors
///
/// `InvalidInput` `"a"` when `a` is not finite and > 0; `"b"` when `b` is not finite or not
/// in `(0, a)`; `"q"` when `q` is not finite; `"r"` when `r` is not finite or not in `[b, a]`.
/// Inputs are checked in that order.
///
/// # Usage
///
/// Use it for a ring-shaped plate with a free inner edge (radius `b`) and a pressure `q` that
/// is the same on the whole ring. For a line load on the inner edge use [`annular_inner_load`].
/// Give `a`, `b` and `r` in one length unit and `q` in force per area of that unit
/// (`spec/annular.yaml`). A common mistake is `r` outside `[b, a]`.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::annular::annular_uniform;
/// use ricemath_plates_shells::{Edge, Plate};
/// let plate = Plate::new(12.0_f64, 1.0, 0.0).unwrap(); // D = 1
/// let [w, _slope, _mr, _mt, _qr] =
///     annular_uniform(&plate, Edge::Clamped, 2.0, 1.0, 16.0, 2.0).unwrap();
/// let [_w, _slope, _mr, _mt, qr] =
///     annular_uniform(&plate, Edge::Clamped, 2.0, 1.0, 16.0, 1.0).unwrap();
/// assert_eq!((w, qr), (0.0, 0.0)); // w = 0 at the outer edge, Qr = 0 on the free inner edge
/// ```
///
/// # See also
///
/// - [`annular_inner_load`]: a line load on the inner edge instead of a pressure.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/annular.md#annular_uniform`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn annular_uniform<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    b: T,
    q: T,
    r: T,
) -> Result<[T; 5], Error> {
    let g = prepare(plate, a, b, q, "q", r)?;
    finite_result(uniform_values(edge, q, plate.d, &g))
}

/// The deflection, slope, bending moments and shear of an annular plate under a line load of
/// total force `p` on the free inner edge, at the radius `r`: `[w, slope, mr, mt, qr]`.
///
/// The outer edge `a` is simply supported or clamped. With `D = plate.d`, `pi`, and the
/// symbols of the module doc:
///
/// ```text
/// clamped: c2 = ((1 + nu) lb + 1) be^2 / den; c1 = -c2
/// simply supported: c2 = (1 + nu) lb be^2 / ((1 - nu) omb); c1 = (-1 + (1 - nu) c2) / (1 + nu)
/// m = p / (4 pi);  kk = m a / D
/// w = -(a kk) (-(om / 4) - rho^2 lg / 2 + c1 om / 2 - c2 lg)
/// slope = kk (rho lg + c1 rho + c2 / rho)
/// mr = -m ((1 + nu) lg + 1 + (1 + nu) c1 - (1 - nu) c2 / rho^2)
/// mt = -m ((1 + nu) lg + nu + (1 + nu) c1 + (1 - nu) c2 / rho^2)
/// qr = -(p / (2 pi)) / r
/// ```
///
/// # Errors
///
/// `InvalidInput` `"a"` when `a` is not finite and > 0; `"b"` when `b` is not finite or not
/// in `(0, a)`; `"p"` when `p` is not finite; `"r"` when `r` is not finite or not in `[b, a]`.
/// Inputs are checked in that order.
///
/// # Usage
///
/// Use it for a ring-shaped plate with a free inner edge (radius `b`) that carries a line load
/// of total force `p` on that edge. For a pressure on the whole ring use [`annular_uniform`].
/// Give `a`, `b` and `r` in one length unit and `p` as a force (`spec/annular.yaml`). A common
/// mistake is `p` given per length instead of as a total force.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::annular::annular_inner_load;
/// use ricemath_plates_shells::{Edge, Plate};
/// let plate = Plate::new(12.0_f64, 1.0, 0.0).unwrap(); // D = 1
/// let p = 2.0 * core::f64::consts::PI;
/// let [w, _slope, _mr, _mt, _qr] =
///     annular_inner_load(&plate, Edge::SimplySupported, 2.0, 1.0, p, 2.0).unwrap();
/// let [_w, _slope, _mr, _mt, qr] =
///     annular_inner_load(&plate, Edge::SimplySupported, 2.0, 1.0, p, 1.0).unwrap();
/// assert_eq!((w, qr), (0.0, -1.0)); // w = 0 at the outer edge; Qr = -P / (2 pi r) at r = b
/// ```
///
/// # See also
///
/// - [`annular_uniform`]: a pressure on the whole ring instead of an inner line load.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/annular.md#annular_inner_load`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn annular_inner_load<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    b: T,
    p: T,
    r: T,
) -> Result<[T; 5], Error> {
    let g = prepare(plate, a, b, p, "p", r)?;
    finite_result(inner_values(edge, p, plate.d, &g))
}

/// First-order uncertainty for [`annular_uniform`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{annular::annular_uniform_u, uncertain::Measured, Plate, Edge};
/// let plate = Plate::new_u(Measured::exact(12.0_f64), Measured::exact(1.0), Measured::exact(0.3)).unwrap();
/// let result = annular_uniform_u(&plate, Edge::Clamped, Measured::exact(2.0), Measured::exact(0.4), Measured::exact(3.0), Measured::exact(0.7)).unwrap();
/// assert!(result.w.is_ok());
/// ```
/// # See also
/// [`annular_uniform_propagate`] for full gradients and correlations.
///
/// # References
///
/// - Same method as `annular_uniform`; see its references.
/// - Status: complete.
pub fn annular_uniform_u<T: Float>(
    plate: &crate::uncertain::MeasuredPlate<T>,
    edge: Edge,
    a: crate::uncertain::Measured<T>,
    b: crate::uncertain::Measured<T>,
    q: crate::uncertain::Measured<T>,
    r: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Circular<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Annular,
        edge,
        [
            plate.e.value(),
            plate.h.value(),
            plate.nu.value(),
            a.value(),
            b.value(),
            q.value(),
            r.value(),
        ],
        [
            plate.e.std_dev(),
            plate.h.std_dev(),
            plate.nu.std_dev(),
            a.std_dev(),
            b.std_dev(),
            q.std_dev(),
            r.std_dev(),
        ],
        None,
        false,
        || {
            annular_uniform(
                &plate.plain,
                edge,
                a.value(),
                b.value(),
                q.value(),
                r.value(),
            )
        },
    )
    .map(crate::uncertain::circular)
}

/// Full exact gradient and correlated uncertainty for [`annular_uniform`].
/// # Usage
/// Arrays are ordered `[e, h, nu, a, b, q, r]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{annular::annular_uniform_propagate, Edge};
/// let result = annular_uniform_propagate(Edge::Clamped, [12.0, 1.0, 0.3, 2.0, 0.4, 3.0, 0.7_f64], [0.0; 7], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`annular_uniform_u`] for measured arguments.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `annular_uniform`; see its references.
/// - Status: complete.
pub fn annular_uniform_propagate<T: Float>(
    edge: Edge,
    values: [T; 7],
    std_devs: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<crate::uncertain::Fields<T, 7, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Annular,
        edge,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [e, h, nu, a, b, q, r] = values;
            let plate = Plate::new(e, h, nu)?;
            annular_uniform(&plate, edge, a, b, q, r)
        },
    )
}

/// First-order uncertainty for [`annular_inner_load`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{annular::annular_inner_load_u, uncertain::Measured, Plate, Edge};
/// let plate = Plate::new_u(Measured::exact(12.0_f64), Measured::exact(1.0), Measured::exact(0.3)).unwrap();
/// let result = annular_inner_load_u(&plate, Edge::Clamped, Measured::exact(2.0), Measured::exact(0.4), Measured::exact(3.0), Measured::exact(0.7)).unwrap();
/// assert!(result.w.is_ok());
/// ```
/// # See also
/// [`annular_inner_load_propagate`] for full gradients and correlations.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `annular_inner_load`; see its references.
/// - Status: complete.
pub fn annular_inner_load_u<T: Float>(
    plate: &crate::uncertain::MeasuredPlate<T>,
    edge: Edge,
    a: crate::uncertain::Measured<T>,
    b: crate::uncertain::Measured<T>,
    p: crate::uncertain::Measured<T>,
    r: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Circular<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Inner,
        edge,
        [
            plate.e.value(),
            plate.h.value(),
            plate.nu.value(),
            a.value(),
            b.value(),
            p.value(),
            r.value(),
        ],
        [
            plate.e.std_dev(),
            plate.h.std_dev(),
            plate.nu.std_dev(),
            a.std_dev(),
            b.std_dev(),
            p.std_dev(),
            r.std_dev(),
        ],
        None,
        false,
        || {
            annular_inner_load(
                &plate.plain,
                edge,
                a.value(),
                b.value(),
                p.value(),
                r.value(),
            )
        },
    )
    .map(crate::uncertain::circular)
}

/// Full exact gradient and correlated uncertainty for [`annular_inner_load`].
/// # Usage
/// Arrays are ordered `[e, h, nu, a, b, p, r]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{annular::annular_inner_load_propagate, Edge};
/// let result = annular_inner_load_propagate(Edge::Clamped, [12.0, 1.0, 0.3, 2.0, 0.4, 3.0, 0.7_f64], [0.0; 7], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`annular_inner_load_u`] for measured arguments.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `annular_inner_load`; see its references.
/// - Status: complete.
pub fn annular_inner_load_propagate<T: Float>(
    edge: Edge,
    values: [T; 7],
    std_devs: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<crate::uncertain::Fields<T, 7, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Inner,
        edge,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [e, h, nu, a, b, p, r] = values;
            let plate = Plate::new(e, h, nu)?;
            annular_inner_load(&plate, edge, a, b, p, r)
        },
    )
}

#[rustfmt::skip]
#[path = "generated/annular.rs"]
mod forms;
pub use forms::*;
