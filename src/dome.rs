//! Membrane stress resultants of domes under their own weight and under snow: the spherical
//! dome and the conical roof.
//!
//! Row `DOME-LOADS`; see `spec/dome.yaml` for the formulas, input rules, citations and
//! validation routes. Public signatures:
//!
//! ```text
//! pub fn spherical_dome_weight<T: Float>(g: T, radius: T, phi: T) -> Result<[T; 2], Error>
//! pub fn spherical_dome_snow<T: Float>(s: T, radius: T, phi: T) -> Result<[T; 2], Error>
//! pub fn conical_roof_weight<T: Float>(g: T, alpha: T, s: T) -> Result<[T; 2], Error>
//! ```
//!
//! Membrane theory, the crown at the top and no hole. `g`: weight per unit area of the shell
//! (downward positive); `s` in `spherical_dome_snow`: load per unit area of the horizontal
//! projection. `phi`: the angle from the crown (the angle of the normal from the vertical
//! axis). Conical roof: apex at the top, `alpha` the half angle at the apex, `s` the distance
//! from the apex along the generator. The result is `[n_meridian, n_hoop]` per unit length
//! (tension positive). In this operation order (left to right):
//!
//! ```text
//! spherical_dome_weight: hc = cos(phi * 0.5);  c = 2 * (hc * hc)        (c = 1 + cos(phi))
//!     [-(g * radius) / c, g * radius * (1 / c - cos(phi))]
//! spherical_dome_snow: [-(s * radius) / 2, -(s * radius / 2 * cos(2 * phi))]
//! conical_roof_weight: c = cos(alpha);  sa = sin(alpha)
//!     [-(g * s / c / 2), -(g * s * (sa * sa) / c)]
//! ```
//!
//! Inputs, checked in this order: `g` or `s` (the load) finite (`InvalidInput` `"g"`, `"s"`);
//! `radius` finite and > 0 (`"radius"`); `phi` finite and in `[0, pi)` for the weight,
//! `[0, pi / 2]` for the snow (`"phi"`); cone: `alpha` finite and in `[0, pi / 2)`
//! (`"alpha"`), `s` finite and >= 0 (`"s"`). Use `T::PI` and `T::PI * T::HALF`.
//!
//! Fixture rows: one function each (method `-`), `args` = the arguments in the order of the
//! signature, `index` 0 and 1. The hard cases: `phi` = 3.1415 (`1 + cos(phi)` cancels: the
//! half-angle form keeps it), `phi` = 0.9046 (the hoop force of the weight passes 0).
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_range}` for the input checks.

use crate::error::{Error, check_finite, check_positive, check_range, finite_result, invalid};
use crate::float::Float;

/// Membrane forces `[n_meridian, n_hoop]` under weight `g` per unit shell area.
///
/// For sphere radius `radius` and angle `phi` from the crown, the forces are
/// `[-g R / (1 + cos(phi)), g R (1 / (1 + cos(phi)) - cos(phi))]`.
/// Tension is positive. The denominator uses `2 cos²(phi / 2)` to retain accuracy
/// near `pi`. Negative finite loads are permitted.
///
/// # Usage
///
/// Use it for a spherical dome under its own weight (membrane theory, crown at the top, no
/// hole). For snow on the horizontal projection use [`spherical_dome_snow`]; for a cone use
/// [`conical_roof_weight`]. `g` is the weight per unit shell area (down positive), `radius`
/// and the result use one unit system, `phi` is in radians in `[0, pi)`
/// (`spec/dome.yaml`). The spec lists `f32` and `f64`; near `phi = pi` the half-angle form
/// keeps accuracy. Common mistakes: `phi` in degrees, and `phi = pi`.
///
/// # Errors
///
/// Returns `InvalidInput` for nonfinite `g`, nonfinite or nonpositive `radius`,
/// or nonfinite `phi` outside `[0, pi)`, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::dome::spherical_dome_weight;
/// let [meridian, hoop] = spherical_dome_weight(2.0_f64, 5.0, 0.0).unwrap();
/// assert_eq!((meridian, hoop), (-5.0, -5.0));
/// ```
///
/// # See also
///
/// - [`spherical_dome_snow`]: a load per horizontal area, `phi` up to `pi / 2`.
/// - [`conical_roof_weight`]: the weight of a cone instead of a sphere.
/// - [`sphere_pressure`](crate::sphere_pressure): a sphere under an inner pressure.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/dome.md#spherical_dome_weight`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn spherical_dome_weight<T: Float>(g: T, radius: T, phi: T) -> Result<[T; 2], Error> {
    check_finite("g", g)?;
    check_positive("radius", radius)?;
    check_range("phi", phi, T::ZERO, T::PI)?;
    if phi >= T::PI {
        return Err(invalid("phi", "must be less than pi"));
    }
    let hc = (phi * T::HALF).cos();
    let c = T::TWO * (hc * hc);
    finite_result([-(g * radius) / c, g * radius * (T::ONE / c - phi.cos())])
}

/// Membrane forces `[n_meridian, n_hoop]` under snow load `s` per horizontal area.
///
/// For sphere radius `radius` and angle `phi` from the crown, the forces are
/// `[-s R / 2, -(s R / 2) cos(2 phi)]`, with tension positive.
/// Negative finite loads are permitted.
///
/// # Usage
///
/// Use it for a snow (or other) load `s` per unit of horizontal projection on a spherical
/// dome. For a load per shell area (own weight) use [`spherical_dome_weight`]. `radius` and
/// `s` use one unit system, `phi` is in radians in `[0, pi / 2]` (`spec/dome.yaml`). The
/// spec lists `f32` and `f64`. Common mistakes: `phi` in degrees, and `phi` above `pi / 2`
/// (this function does not accept it).
///
/// # Errors
///
/// Returns `InvalidInput` for nonfinite `s`, nonfinite or nonpositive `radius`,
/// or nonfinite `phi` outside `[0, pi / 2]`, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::dome::spherical_dome_snow;
/// let [meridian, hoop] = spherical_dome_snow(2.0_f64, 5.0, 0.0).unwrap();
/// assert_eq!((meridian, hoop), (-5.0, -5.0));
/// ```
///
/// # See also
///
/// - [`spherical_dome_weight`]: a load per shell area, `phi` up to `pi`.
/// - [`conical_roof_weight`]: a cone instead of a sphere.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/dome.md#spherical_dome_snow`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn spherical_dome_snow<T: Float>(s: T, radius: T, phi: T) -> Result<[T; 2], Error> {
    check_finite("s", s)?;
    check_positive("radius", radius)?;
    check_range("phi", phi, T::ZERO, T::PI * T::HALF)?;
    finite_result([
        -(s * radius) / T::TWO,
        -(s * radius / T::TWO * (T::TWO * phi).cos()),
    ])
}

/// Membrane forces `[n_meridian, n_hoop]` of a conical roof under its weight.
///
/// `g` is the weight per unit shell area, `alpha` the half angle at the apex,
/// and `s` the distance from the apex along the generator. The forces are
/// `[-g s / (2 cos(alpha)), -g s sin²(alpha) / cos(alpha)]`, with tension positive.
/// Negative finite loads are permitted.
///
/// # Usage
///
/// Use it for a conical roof under its own weight, apex at the top. For a spherical dome use
/// [`spherical_dome_weight`]. `g` is the weight per unit shell area, `s` the distance from the
/// apex along the generator (one length unit), `alpha` the half angle in radians in
/// `[0, pi / 2)` (`spec/dome.yaml`). The spec lists `f32` and `f64`. Common mistakes:
/// `alpha` in degrees, `alpha` as the angle to the horizontal, and `alpha = pi / 2`.
///
/// # Errors
///
/// Returns `InvalidInput` for nonfinite `g`, nonfinite `alpha` outside
/// `[0, pi / 2)`, or nonfinite or negative `s`, checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::dome::conical_roof_weight;
/// let [meridian, hoop] = conical_roof_weight(2.0_f64, 0.0, 3.0).unwrap();
/// assert_eq!((meridian, hoop), (-3.0, 0.0));
/// ```
///
/// # See also
///
/// - [`spherical_dome_weight`]: the weight of a sphere instead of a cone.
/// - [`spherical_dome_snow`]: a load per horizontal area on a sphere.
/// - [`cone_pressure`](crate::cone_pressure): a cone under an inner pressure.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/dome.md#conical_roof_weight`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn conical_roof_weight<T: Float>(g: T, alpha: T, s: T) -> Result<[T; 2], Error> {
    check_finite("g", g)?;
    let half_pi = T::PI * T::HALF;
    check_range("alpha", alpha, T::ZERO, half_pi)?;
    if alpha >= half_pi {
        return Err(invalid("alpha", "must be less than pi / 2"));
    }
    check_range("s", s, T::ZERO, T::MAX)?;
    let c = alpha.cos();
    let sa = alpha.sin();
    finite_result([-(g * s / c / T::TWO), -(g * s * (sa * sa) / c)])
}

/// First-order uncertainty for [`spherical_dome_weight`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{dome::spherical_dome_weight_u, uncertain::Measured};
/// let result = spherical_dome_weight_u(Measured::exact(3.0), Measured::exact(2.0), Measured::exact(0.7)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`spherical_dome_weight_propagate`] for full gradients and correlations.
///
/// # References
///
/// - Same method as `spherical_dome_weight`; see its references.
/// - Status: complete.
pub fn spherical_dome_weight_u<T: Float>(
    g: crate::uncertain::Measured<T>,
    radius: crate::uncertain::Measured<T>,
    phi: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Weight,
        crate::Edge::Clamped,
        [g.value(), radius.value(), phi.value()],
        [g.std_dev(), radius.std_dev(), phi.std_dev()],
        None,
        false,
        || spherical_dome_weight(g.value(), radius.value(), phi.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`spherical_dome_weight`].
/// # Usage
/// Arrays are ordered `[g, radius, phi]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{dome::spherical_dome_weight_propagate, Edge};
/// let result = spherical_dome_weight_propagate([3.0, 2.0, 0.7_f64], [0.0; 3], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`spherical_dome_weight_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `spherical_dome_weight`; see its references.
/// - Status: complete.
pub fn spherical_dome_weight_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<crate::uncertain::Fields<T, 3, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Weight,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [g, radius, phi] = values;
            spherical_dome_weight(g, radius, phi)
        },
    )
}

/// First-order uncertainty for [`spherical_dome_snow`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{dome::spherical_dome_snow_u, uncertain::Measured};
/// let result = spherical_dome_snow_u(Measured::exact(2.0), Measured::exact(2.0), Measured::exact(0.7)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`spherical_dome_snow_propagate`] for full gradients and correlations.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `spherical_dome_snow`; see its references.
/// - Status: complete.
pub fn spherical_dome_snow_u<T: Float>(
    s: crate::uncertain::Measured<T>,
    radius: crate::uncertain::Measured<T>,
    phi: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Snow,
        crate::Edge::Clamped,
        [s.value(), radius.value(), phi.value()],
        [s.std_dev(), radius.std_dev(), phi.std_dev()],
        None,
        false,
        || spherical_dome_snow(s.value(), radius.value(), phi.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`spherical_dome_snow`].
/// # Usage
/// Arrays are ordered `[s, radius, phi]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{dome::spherical_dome_snow_propagate, Edge};
/// let result = spherical_dome_snow_propagate([2.0, 2.0, 0.7_f64], [0.0; 3], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`spherical_dome_snow_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `spherical_dome_snow`; see its references.
/// - Status: complete.
pub fn spherical_dome_snow_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<crate::uncertain::Fields<T, 3, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Snow,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [s, radius, phi] = values;
            spherical_dome_snow(s, radius, phi)
        },
    )
}

/// First-order uncertainty for [`conical_roof_weight`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{dome::conical_roof_weight_u, uncertain::Measured};
/// let result = conical_roof_weight_u(Measured::exact(3.0), Measured::exact(0.4), Measured::exact(2.0)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`conical_roof_weight_propagate`] for full gradients and correlations.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `conical_roof_weight`; see its references.
/// - Status: complete.
pub fn conical_roof_weight_u<T: Float>(
    g: crate::uncertain::Measured<T>,
    alpha: crate::uncertain::Measured<T>,
    s: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Roof,
        crate::Edge::Clamped,
        [g.value(), alpha.value(), s.value()],
        [g.std_dev(), alpha.std_dev(), s.std_dev()],
        None,
        false,
        || conical_roof_weight(g.value(), alpha.value(), s.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`conical_roof_weight`].
/// # Usage
/// Arrays are ordered `[g, alpha, s]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{dome::conical_roof_weight_propagate, Edge};
/// let result = conical_roof_weight_propagate([3.0, 0.4, 2.0_f64], [0.0; 3], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`conical_roof_weight_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `conical_roof_weight`; see its references.
/// - Status: complete.
pub fn conical_roof_weight_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<crate::uncertain::Fields<T, 3, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Roof,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [g, alpha, s] = values;
            conical_roof_weight(g, alpha, s)
        },
    )
}

#[rustfmt::skip]
#[path = "generated/dome.rs"]
mod forms;
pub use forms::*;
