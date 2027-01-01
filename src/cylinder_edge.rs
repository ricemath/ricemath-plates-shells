//! Bending of a long thin cylindrical shell under an edge moment and an edge shear force.
//!
//! A long circular cylinder of radius `radius` and wall `plate` (thickness `plate.h`) with
//! an axisymmetric radial deflection `w(x)`: `D w'''' + (E h / R^2) w = 0`, `x >= 0` from
//! the loaded edge. `loads = [m0, q0]`: the edge moment and the edge shear force per unit
//! length of the circumference, with `Mx = -D w''` and `Qx = -D w'''`, so `Mx(0) = m0` and
//! `Qx(0) = q0`. The solution that decays with `x` has
//! `beta^4 = 3 (1 - nu^2) / (R^2 h^2)`. The result is `[w, slope, mx, qx]` at `x`.
//!
//! In this operation order (left to right; `D = plate.d`, `nu = plate.nu`, `h = plate.h`):
//!
//! ```text
//! be = sqrt(sqrt(3 * ((1 - nu) * (1 + nu)))) / sqrt(radius * h)
//! bx = be * x;  e = exp(-bx);  f1 = e * cos(bx);  f2 = e * sin(bx)
//! w = (be * m0 * (f2 - f1) - q0 * f1) / (2 * be * be * be * D)
//! slope = (2 * be * m0 * f1 + q0 * (f1 + f2)) / (2 * be * be * D)
//! mx = m0 * (f1 + f2) + q0 / be * f2
//! qx = q0 * (f1 - f2) - 2 * be * m0 * f2
//! ```
//!
//! Inputs, checked in this order: `radius` finite and > 0; `m0`, `q0` finite; `x` finite
//! and >= 0.

use crate::error::{Error, check_finite, check_positive, check_range, finite_result};
use crate::float::Float;
use crate::plate::Plate;
use crate::uncertain::{Measured, MeasuredPlate, Uncertain, UncertainError};

/// The deflection, slope, bending moment and shear force of a long thin cylinder at `x`:
/// `[w, slope, mx, qx]`.
///
/// `plate` is the wall, `radius` the cylinder radius and `loads = [m0, q0]` the edge moment
/// and the edge shear force per unit length of the circumference. With
/// `beta^4 = 3 (1 - nu^2) / (radius^2 h^2)`, `f1 = exp(-beta x) cos(beta x)` and
/// `f2 = exp(-beta x) sin(beta x)` (`D = plate.d`):
///
/// ```text
/// w = (beta m0 (f2 - f1) - q0 f1) / (2 beta^3 D)
/// slope = (2 beta m0 f1 + q0 (f1 + f2)) / (2 beta^2 D)
/// mx = m0 (f1 + f2) + q0 / beta f2
/// qx = q0 (f1 - f2) - 2 beta m0 f2
/// ```
///
/// The operation order is in the module doc. At the loaded edge, `mx = m0` and `qx = q0`.
///
/// # Usage
///
/// Use it for the bending near the end of a long thin cylinder that carries an edge moment
/// and an edge shear force; the effect decays with `x`. For the membrane forces under a
/// pressure use [`cylinder_pressure`](crate::cylinder_pressure). Give `radius`, `x` in one
/// length unit, `m0` per unit length of circumference and `q0` as force per unit length
/// (`spec/cylinder_edge.yaml`): `radius` > 0, `m0`, `q0` finite, `x` >= 0 from the loaded
/// edge. The spec lists `f32` and `f64`. Common mistakes: `x` measured from the far end, and
/// a wall `plate.h` that is not the shell thickness.
///
/// # Errors
///
/// `InvalidInput` `"radius"` when `radius` is not finite and > 0; `"m0"` or `"q0"` when the
/// load is not finite; `"x"` when `x` is not finite or is negative.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::cylinder_edge::cylinder_edge;
/// use ricemath_plates_shells::Plate;
/// let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap(); // D = 1
/// let [_w, _slope, mx, qx] = cylinder_edge(&p, 1.0, [2.0, -3.0], 0.0).unwrap();
/// assert_eq!((mx, qx), (2.0, -3.0));
/// ```
///
/// # See also
///
/// - [`cylinder_pressure`](crate::cylinder_pressure): membrane forces of a closed cylinder under pressure.
/// - [`Plate::new`](crate::Plate::new): the wall this function needs.
///
/// Background: [thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure).
///
/// # Computation
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// # References
///
/// - Method: `docs/methods/cylinder_edge.md#cylinder_edge`.
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959).
///   Locator: missing; read: none; see-also; not read; background only.
/// - Status: complete.
pub fn cylinder_edge<T: Float>(
    plate: &Plate<T>,
    radius: T,
    loads: [T; 2],
    x: T,
) -> Result<[T; 4], Error> {
    check_positive("radius", radius)?;
    let [m0, q0] = loads;
    check_finite("m0", m0)?;
    check_finite("q0", q0)?;
    check_range("x", x, T::ZERO, T::MAX)?;
    let (nu, h, d) = (plate.nu, plate.h, plate.d);
    let (two, three) = (T::TWO, T::from_f64(3.0));
    let be = (three * ((T::ONE - nu) * (T::ONE + nu))).sqrt().sqrt() / (radius * h).sqrt();
    let bx = be * x;
    let e = (-bx).exp();
    let f1 = e * bx.cos();
    let f2 = e * bx.sin();
    let w = (be * m0 * (f2 - f1) - q0 * f1) / (two * be * be * be * d);
    let slope = (two * be * m0 * f1 + q0 * (f1 + f2)) / (two * be * be * d);
    let mx = m0 * (f1 + f2) + q0 / be * f2;
    let qx = q0 * (f1 - f2) - two * be * m0 * f2;
    finite_result([w, slope, mx, qx])
}

#[rustfmt::skip]
#[path = "generated/cylinder_edge.rs"]
mod forms;
pub use forms::*;

/// First-order independent uncertainty for [`cylinder_edge`].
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
/// [`cylinder_edge`] for the nominal calculation.
///
/// # References
///
/// - Same method as `cylinder_edge`; see its references.
/// - Status: complete.
pub fn cylinder_edge_u<T: Float>(
    plate: &MeasuredPlate<T>,
    radius: Measured<T>,
    loads: [Measured<T>; 2],
    x: Measured<T>,
) -> Result<[Uncertain<T>; 4], UncertainError> {
    let nominal = cylinder_edge(
        &plate.plain,
        radius.value(),
        loads.map(|v| v.value()),
        x.value(),
    );
    let [loads0, loads1] = loads;
    crate::uncertain::numerical(
        [plate.e, plate.h, plate.nu, radius, loads0, loads1, x],
        ["e", "h", "nu", "radius", "loads0", "loads1", "x"],
        nominal,
        |&[e, h, nu, radius, loads0, loads1, x]| {
            cylinder_edge(&Plate::new(e, h, nu).ok()?, radius, [loads0, loads1], x).ok()
        },
    )
}
