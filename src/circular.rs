//! Solid circular plate under a uniform load (seed).
//!
//! Design points D4 and D5 (`PLAN.md`). A solid circular plate of radius `a` with a simply
//! supported or clamped edge carries the uniform pressure `q` (positive in the direction of
//! positive `w`). The result at the radius `r` (`0 <= r <= a`) is
//! `[w, slope, mr, mt, qr]`: the deflection, the slope `dw/dr`, the radial and the
//! tangential bending moments per unit length (`Mr = -D (w'' + nu w' / r)`,
//! `Mt = -D (w' / r + nu w'')`) and the radial shear force per unit length.
//!
//! The method writes `a^2 - r^2` as `s = (a - r)(a + r)` (exact near the edge) and keeps each
//! closed form as a sum of terms with `s`:
//!
//! ```text
//! clamped:  w = q/D s^2 / 64                 slope = -(q/D) r s / 16
//!           mr = q ((3 + nu) s - 2 a^2) / 16  mt = q ((1 + 3 nu) s - 2 nu a^2) / 16
//! simply supported:
//!           w = q/D s (4 a^2 / (1 + nu) + s) / 64
//!           slope = -(q/D) r (2 a^2 / (1 + nu) + s) / 16
//!           mr = q (3 + nu) s / 16            mt = q (2 (1 - nu) a^2 + (1 + 3 nu) s) / 16
//! both:     qr = -q r / 2
//! ```

use crate::error::{Error, check_finite, check_positive, check_range};
use crate::float::Float;
use crate::plate::{Edge, Plate};

/// The deflection, slope, bending moments and shear force of a solid circular plate of radius
/// `a` under the uniform load `q`, at the radius `r`: `[w, slope, mr, mt, qr]`.
///
/// The edge at `r = a` is simply supported or clamped (`edge`). The method and the operation
/// order are in the module doc; the results have a few units of rounding relative to the sum
/// of the absolute values of the terms of each closed form (`spec/circular.yaml`).
///
/// # Usage
///
/// Use it for a solid round plate under a pressure `q` that is the same on the whole plate.
/// For a central point force use [`circular_point`](crate::circular_point); for a pressure on a central disk only
/// use [`circular_patch`](crate::circular_patch). Give `a` and `r` in one length unit and `q` in force per area of
/// that unit (`spec/circular.yaml`): `a` finite and > 0, `q` finite, `r` in `[0, a]`. The
/// spec lists `f32` and `f64`; `a^2` and `q a^4 / D` must stay finite in the type, so use
/// `f64` when `q a^4 / D` is large. A common mistake is a mixed unit (`E` in `GPa` with `q`
/// in Pa), and `r` larger than `a`.
///
/// # Errors
///
/// `InvalidInput` `"a"` when `a` is not finite and > 0; `"q"` when `q` is not finite; `"r"`
/// when `r` is not finite or not in `[0, a]`.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Edge, Plate, circular_uniform};
/// let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap(); // D = 1
/// let [w, slope, _mr, _mt, qr] = circular_uniform(&p, Edge::Clamped, 2.0, 64.0, 0.0).unwrap();
/// assert_eq!((w, slope, qr), (16.0, 0.0, 0.0)); // q a^4 / (64 D) at the centre
/// ```
///
/// # See also
///
/// - [`circular_point`](crate::circular_point): a central point force instead of a pressure.
/// - [`circular_patch`](crate::circular_patch): a pressure on a central disk; `c = a` gives this load.
/// - [`navier_uniform`](crate::navier_uniform): the same load on a rectangular plate.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Method: `docs/methods/circular.md#circular_uniform`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn circular_uniform<T: Float>(
    plate: &Plate<T>,
    edge: Edge,
    a: T,
    q: T,
    r: T,
) -> Result<[T; 5], Error> {
    check_positive("a", a)?;
    check_finite("q", q)?;
    check_range("r", r, T::ZERO, a)?;
    let nu = plate.nu;
    let (one, two, three) = (T::ONE, T::TWO, T::from_f64(3.0));
    let (sixteen, sixty_four) = (T::from_f64(16.0), T::from_f64(64.0));
    let s = (a - r) * (a + r);
    let qd = q / plate.d;
    let [w, slope, mr, mt] = match edge {
        Edge::Clamped => [
            qd * s / sixty_four * s,
            -(qd * r / sixteen * s),
            q * ((three + nu) * s - two * a * a) / sixteen,
            q * ((one + three * nu) * s - two * nu * a * a) / sixteen,
        ],
        Edge::SimplySupported => [
            qd * s / sixty_four * (T::from_f64(4.0) * a * a / (one + nu) + s),
            -(qd * r / sixteen * (two * a * a / (one + nu) + s)),
            q * ((three + nu) * s) / sixteen,
            q * (two * (one - nu) * a * a + (one + three * nu) * s) / sixteen,
        ],
    };
    let out = [w, slope, mr, mt, -(q * r / two)];
    if !out.iter().all(|v| v.is_finite()) {
        return Err(crate::error::invalid(
            "a",
            "the result is outside the finite range",
        ));
    }
    Ok(out)
}

/// First-order uncertainty for [`circular_uniform`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{circular::circular_uniform_u, uncertain::Measured, Plate, Edge};
/// let plate = Plate::new_u(Measured::exact(12.0_f64), Measured::exact(1.0), Measured::exact(0.3)).unwrap();
/// let result = circular_uniform_u(&plate, Edge::Clamped, Measured::exact(2.0), Measured::exact(3.0), Measured::exact(0.7)).unwrap();
/// assert!(result.w.is_ok());
/// ```
/// # See also
/// [`circular_uniform_propagate`] for full gradients and correlations.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `circular_uniform`; see its references.
/// - Status: complete.
pub fn circular_uniform_u<T: Float>(
    plate: &crate::uncertain::MeasuredPlate<T>,
    edge: Edge,
    a: crate::uncertain::Measured<T>,
    q: crate::uncertain::Measured<T>,
    r: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Circular<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Uniform,
        edge,
        [
            plate.e.value(),
            plate.h.value(),
            plate.nu.value(),
            a.value(),
            q.value(),
            r.value(),
        ],
        [
            plate.e.std_dev(),
            plate.h.std_dev(),
            plate.nu.std_dev(),
            a.std_dev(),
            q.std_dev(),
            r.std_dev(),
        ],
        None,
        false,
        || circular_uniform(&plate.plain, edge, a.value(), q.value(), r.value()),
    )
    .map(crate::uncertain::circular)
}

/// Full exact gradient and correlated uncertainty for [`circular_uniform`].
/// # Usage
/// Arrays are ordered `[e, h, nu, a, q, r]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{circular::circular_uniform_propagate, Edge};
/// let result = circular_uniform_propagate(Edge::Clamped, [12.0, 1.0, 0.3, 2.0, 3.0, 0.7_f64], [0.0; 6], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`circular_uniform_u`] for measured arguments.
///
/// Background: [Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory).
///
/// # References
///
/// - Same method as `circular_uniform`; see its references.
/// - Status: complete.
pub fn circular_uniform_propagate<T: Float>(
    edge: Edge,
    values: [T; 6],
    std_devs: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<crate::uncertain::Fields<T, 6, 5>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Uniform,
        edge,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [e, h, nu, a, q, r] = values;
            let plate = Plate::new(e, h, nu)?;
            circular_uniform(&plate, edge, a, q, r)
        },
    )
}

#[rustfmt::skip]
#[path = "generated/circular.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::circular_uniform;
    use crate::error::Error;
    use crate::plate::{Edge, Plate};

    #[test]
    fn centre_and_edge_values() {
        let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap();
        let c = circular_uniform(&p, Edge::Clamped, 2.0, 64.0, 0.0).unwrap();
        assert_eq!(c[0].to_bits(), 16.0_f64.to_bits());
        let e = circular_uniform(&p, Edge::Clamped, 2.0, 64.0, 2.0).unwrap();
        assert_eq!((e[0].to_bits(), e[1].abs().to_bits()), (0, 0));
        let s = circular_uniform(&p, Edge::SimplySupported, 2.0, 64.0, 2.0).unwrap();
        assert_eq!((s[0].to_bits(), s[2].to_bits()), (0, 0));
        // Simply supported centre deflection: (5 + nu) / (1 + nu) times the clamped one.
        let s0 = circular_uniform(&p, Edge::SimplySupported, 2.0, 64.0, 0.0).unwrap();
        assert_eq!(s0[0].to_bits(), 80.0_f64.to_bits());
    }

    #[test]
    fn input_errors() {
        let p = Plate::new(1.0_f32, 1.0, 0.3).unwrap();
        assert!(matches!(
            circular_uniform(&p, Edge::Clamped, 0.0, 1.0, 0.0),
            Err(Error::InvalidInput { name: "a", .. })
        ));
        assert!(matches!(
            circular_uniform(&p, Edge::Clamped, 1.0, f32::NAN, 0.0),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert!(matches!(
            circular_uniform(&p, Edge::SimplySupported, 1.0, 1.0, 1.5),
            Err(Error::InvalidInput { name: "r", .. })
        ));
    }
}
