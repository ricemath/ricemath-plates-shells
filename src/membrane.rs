//! Membrane stress resultants of thin shells of revolution under an internal pressure:
//! sphere, cylinder, cone, ellipsoid of revolution and torus.
//!
//! Implemented for `f32` and `f64`; fixture replays and equilibrium properties are in
//! `tests/membrane.rs`, with the public contract in `spec/membrane.yaml`.
//!
//! Public signatures (the spec file holds the formulas, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sphere_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error>
//! pub fn cylinder_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error>
//! pub fn cone_pressure<T: Float>(p: T, alpha: T, r0: T) -> Result<[T; 2], Error>
//! pub fn ellipsoid_pressure<T: Float>(p: T, a: T, b: T, phi: T) -> Result<[T; 2], Error>
//! pub fn torus_pressure<T: Float>(p: T, a: T, r0: T, phi: T) -> Result<[T; 2], Error>
//! ```
//!
//! Membrane theory (no bending). The result is `[n_meridian, n_hoop]`, the forces per unit
//! length (tension positive) for the pressure `p` (positive outward). `phi` is the angle of
//! the shell normal from the axis of revolution. In this operation order (left to right):
//!
//! ```text
//! sphere_pressure:   [p * radius / 2, p * radius / 2]
//! cylinder_pressure: [p * radius / 2, p * radius]          (axial force of closed ends)
//! cone_pressure:     c = cos(alpha);  [p * r0 / c / 2, p * r0 / c]
//!                    (alpha: half angle at the apex; r0: radius of the parallel circle)
//! ellipsoid_pressure: (a: equator semi-axis, b: polar semi-axis)
//!     s = sin(phi);  gg = hypot(a * s, b * cos(phi));  r2 = a / gg * a
//!     [p * r2 / 2, p * r2 * (b * b - (a - b) * (a + b) * (s * s)) / (2 * b * b)]
//! torus_pressure:    (a: radius of the tube circle, r0: distance of its centre from the axis)
//!     r = r0 + a * sin(phi);  [p * a * (r + r0) / (2 * r), p * a / 2]
//! ```
//!
//! Inputs, checked in this order: `p` finite (`InvalidInput` `"p"`); `radius` finite and > 0
//! (`"radius"`); cone: `alpha` finite and in `[0, pi / 2)` (`"alpha"`), `r0` finite and > 0
//! (`"r0"`); ellipsoid: `a`, `b` finite and > 0 (`"a"`, `"b"`), `phi` finite and in `[0, pi]`
//! (`"phi"`); torus: `a` finite and > 0 (`"a"`), `r0` finite and > `a` (`"r0"`), `phi` finite
//! (`"phi"`). Use `T::PI * T::HALF` for `pi / 2`.
//!
//! Fixture rows: one function each (method `-`), `args` = `p` then the other arguments in the
//! order of the signature, `index` 0 and 1. The hard cases: the ellipsoid with
//! `a = 1.41421356 b` (the hoop force passes 0 at the equator) and `a < b`; the torus with
//! `r0` just above `a` and `phi` on the inner side (`sin(phi) < 0`).
//!
//! Write the code without slice indexing (the lint `indexing_slicing` is an error in `src/`).
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_range}` for the input checks.

use crate::error::{Error, check_finite, check_positive, check_range, finite_result, invalid};
use crate::float::Float;

/// Sphere forces `[p * radius / 2, p * radius / 2]`, meridian then hoop.
///
/// # Usage
///
/// Use it for a thin sphere under a uniform inner pressure `p`; the two forces are equal. For
/// a cylinder use [`cylinder_pressure`]. `p` is force per area, `radius` a length, the result
/// force per length (`spec/membrane.yaml`): `p` finite, `radius` > 0. The spec lists `f32`
/// and `f64`. Common mistakes: a diameter for `radius`, and a gauge versus absolute `p`.
///
/// # Errors
///
/// Returns `InvalidInput` for nonfinite `p`, then for nonfinite or nonpositive `radius`.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::membrane::sphere_pressure;
/// assert_eq!(sphere_pressure(4.0_f64, 2.0).unwrap(), [4.0, 4.0]);
/// ```
///
/// # See also
///
/// - [`cylinder_pressure`]: a closed cylinder; the hoop force is twice the axial force.
/// - [`ellipsoid_pressure`]: an ellipsoid; equal semi-axes give this result.
/// - [`spherical_dome_weight`](crate::spherical_dome_weight): a dome under weight, not pressure.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/membrane.md#sphere_pressure`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn sphere_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error> {
    check_finite("p", p)?;
    check_positive("radius", radius)?;
    let n = p * radius / T::TWO;
    finite_result([n, n])
}

/// Closed cylinder forces `[p * radius / 2, p * radius]`, axial then hoop.
///
/// # Usage
///
/// Use it for a thin closed cylinder under a uniform inner pressure `p`, away from the ends.
/// For a sphere use [`sphere_pressure`]; for the bending at an end use
/// [`cylinder_edge`](crate::cylinder_edge()). `p` is force per area, `radius` a length, the
/// result force per length (`spec/membrane.yaml`): `p` finite, `radius` > 0. The spec lists
/// `f32` and `f64`. Common mistakes: reading the result as `[hoop, axial]` (it is axial
/// first), and a diameter for `radius`.
///
/// # Errors
///
/// Returns `InvalidInput` for nonfinite `p`, then for nonfinite or nonpositive `radius`.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::membrane::cylinder_pressure;
/// assert_eq!(cylinder_pressure(4.0_f64, 2.0).unwrap(), [4.0, 8.0]);
/// ```
///
/// # See also
///
/// - [`sphere_pressure`]: a sphere; both forces are `p * radius / 2`.
/// - [`cone_pressure`]: a cone; `alpha = 0` gives this result.
/// - [`cylinder_edge`](crate::cylinder_edge()): bending of the cylinder wall at an edge.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/membrane.md#cylinder_pressure`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn cylinder_pressure<T: Float>(p: T, radius: T) -> Result<[T; 2], Error> {
    check_finite("p", p)?;
    check_positive("radius", radius)?;
    finite_result([p * radius / T::TWO, p * radius])
}

/// Cone forces `[p * r0 / cos(alpha) / 2, p * r0 / cos(alpha)]`.
///
/// `alpha` is the apex half angle in radians; `r0` is the parallel circle radius.
///
/// # Usage
///
/// Use it for a thin cone under a uniform inner pressure `p`, at the parallel circle of
/// radius `r0`. For a cylinder use [`cylinder_pressure`]; for a cone under its weight use
/// [`conical_roof_weight`](crate::conical_roof_weight). `p` is force per area, `r0` a length
/// (`spec/membrane.yaml`): `p` finite, `r0` > 0, `alpha` in `[0, pi / 2)` radians. The spec
/// lists `f32` and `f64`. Common mistakes: `alpha` in degrees, and `r0` as the slant length.
///
/// # Errors
///
/// Checks in order: `p` finite, `alpha` finite and in `[0, pi / 2)`, then `r0` finite
/// and positive. Returns `InvalidInput` naming the first invalid argument.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::membrane::cone_pressure;
/// assert_eq!(cone_pressure(4.0_f64, 0.0, 2.0).unwrap(), [4.0, 8.0]);
/// ```
///
/// # See also
///
/// - [`cylinder_pressure`]: the case `alpha = 0`, with the same result.
/// - [`conical_roof_weight`](crate::conical_roof_weight): a cone under weight, not pressure.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/membrane.md#cone_pressure`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn cone_pressure<T: Float>(p: T, alpha: T, r0: T) -> Result<[T; 2], Error> {
    check_finite("p", p)?;
    check_finite("alpha", alpha)?;
    if alpha < T::ZERO || alpha >= T::PI * T::HALF {
        return Err(invalid("alpha", "must be in [0, pi / 2)"));
    }
    check_positive("r0", r0)?;
    let c = alpha.cos();
    finite_result([p * r0 / c / T::TWO, p * r0 / c])
}

/// Ellipsoid forces with equator semi-axis `a`, polar semi-axis `b`, and normal angle `phi`.
///
/// With `s = sin(phi)`, `gg = hypot(a * s, b * cos(phi))`, and `r2 = a / gg * a`,
/// returns `[p * r2 / 2, p * r2 * (b*b - (a-b)*(a+b)*s*s) / (2*b*b)]`.
///
/// # Usage
///
/// Use it for a thin ellipsoid of revolution under a uniform inner pressure `p`, at the
/// normal angle `phi` from the axis. For a sphere use [`sphere_pressure`]. `a` and `b` are
/// lengths, `p` is force per area (`spec/membrane.yaml`): `p` finite, `a`, `b` > 0, `phi` in
/// `[0, pi]` radians. The spec lists `f32` and `f64`. Common mistakes: `a` and `b` swapped,
/// and `phi` in degrees.
///
/// # Errors
///
/// Checks in order: `p` finite, `a` and `b` finite and positive, then `phi` finite and
/// in `[0, pi]`. Returns `InvalidInput` naming the first invalid argument.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::membrane::ellipsoid_pressure;
/// assert_eq!(ellipsoid_pressure(4.0_f64, 2.0, 2.0, 0.0).unwrap(), [4.0, 4.0]);
/// ```
///
/// # See also
///
/// - [`sphere_pressure`]: the case `a = b`, with the same result.
/// - [`torus_pressure`]: a ring shell instead of an ellipsoid.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/membrane.md#ellipsoid_pressure`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn ellipsoid_pressure<T: Float>(p: T, a: T, b: T, phi: T) -> Result<[T; 2], Error> {
    check_finite("p", p)?;
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_range("phi", phi, T::ZERO, T::PI)?;
    let s = phi.sin();
    let gg = (a * s).hypot(b * phi.cos());
    let r2 = a / gg * a;
    finite_result([
        p * r2 / T::TWO,
        p * r2 * (b * b - (a - b) * (a + b) * (s * s)) / (T::TWO * b * b),
    ])
}

/// Torus forces `[p * a * (r + r0) / (2 * r), p * a / 2]`, where `r = r0 + a * sin(phi)`.
///
/// `a` is the tube radius, `r0` its centre's distance from the axis, and `phi` the
/// normal angle in radians. The result order is meridian then hoop.
///
/// # Usage
///
/// Use it for a thin ring shell (torus) under a uniform inner pressure `p`. For other shells
/// of revolution use [`sphere_pressure`] or [`ellipsoid_pressure`]. `a` and `r0` are lengths,
/// `p` is force per area (`spec/membrane.yaml`): `p` finite, `a` > 0, `r0 > a`, `phi` in
/// radians. The spec lists `f32` and `f64`. Common mistakes: `r0` as the outer radius (it is
/// to the tube centre), and `r0 <= a`.
///
/// # Errors
///
/// Checks in order: `p` finite, `a` finite and positive, `r0` finite and greater than
/// `a`, then `phi` finite. Returns `InvalidInput` naming the first invalid argument.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::membrane::torus_pressure;
/// assert_eq!(torus_pressure(4.0_f64, 1.0, 3.0, 0.0).unwrap(), [4.0, 2.0]);
/// ```
///
/// # See also
///
/// - [`sphere_pressure`]: a sphere; both forces are `p * radius / 2`.
/// - [`ellipsoid_pressure`]: an ellipsoid of revolution.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Method: `docs/methods/membrane.md#torus_pressure`.
///
/// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
/// This general algorithm uses no published floating-point coefficient table.
///
/// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
///   Theory of Plates and Shells (1959), background only.
/// - Locator: missing; read: none. No source text or locator is claimed.
/// - Status: complete.
pub fn torus_pressure<T: Float>(p: T, a: T, r0: T, phi: T) -> Result<[T; 2], Error> {
    check_finite("p", p)?;
    check_positive("a", a)?;
    check_finite("r0", r0)?;
    if r0 <= a {
        return Err(invalid("r0", "must be greater than a"));
    }
    check_finite("phi", phi)?;
    let r = r0 + a * phi.sin();
    finite_result([p * a * (r + r0) / (T::TWO * r), p * a / T::TWO])
}

/// First-order uncertainty for [`sphere_pressure`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::sphere_pressure_u, uncertain::Measured};
/// let result = sphere_pressure_u(Measured::exact(3.0), Measured::exact(2.0)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`sphere_pressure_propagate`] for full gradients and correlations.
///
/// # References
///
/// - Same method as `sphere_pressure`; see its references.
/// - Status: complete.
pub fn sphere_pressure_u<T: Float>(
    p: crate::uncertain::Measured<T>,
    radius: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Sphere,
        crate::Edge::Clamped,
        [p.value(), radius.value()],
        [p.std_dev(), radius.std_dev()],
        None,
        false,
        || sphere_pressure(p.value(), radius.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`sphere_pressure`].
/// # Usage
/// Arrays are ordered `[p, radius]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::sphere_pressure_propagate, Edge};
/// let result = sphere_pressure_propagate([3.0, 2.0_f64], [0.0; 2], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`sphere_pressure_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `sphere_pressure`; see its references.
/// - Status: complete.
pub fn sphere_pressure_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<crate::uncertain::Fields<T, 2, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Sphere,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [p, radius] = values;
            sphere_pressure(p, radius)
        },
    )
}

/// First-order uncertainty for [`cylinder_pressure`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::cylinder_pressure_u, uncertain::Measured};
/// let result = cylinder_pressure_u(Measured::exact(3.0), Measured::exact(2.0)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`cylinder_pressure_propagate`] for full gradients and correlations.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `cylinder_pressure`; see its references.
/// - Status: complete.
pub fn cylinder_pressure_u<T: Float>(
    p: crate::uncertain::Measured<T>,
    radius: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Cylinder,
        crate::Edge::Clamped,
        [p.value(), radius.value()],
        [p.std_dev(), radius.std_dev()],
        None,
        false,
        || cylinder_pressure(p.value(), radius.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`cylinder_pressure`].
/// # Usage
/// Arrays are ordered `[p, radius]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::cylinder_pressure_propagate, Edge};
/// let result = cylinder_pressure_propagate([3.0, 2.0_f64], [0.0; 2], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`cylinder_pressure_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `cylinder_pressure`; see its references.
/// - Status: complete.
pub fn cylinder_pressure_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<crate::uncertain::Fields<T, 2, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Cylinder,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [p, radius] = values;
            cylinder_pressure(p, radius)
        },
    )
}

/// First-order uncertainty for [`cone_pressure`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::cone_pressure_u, uncertain::Measured};
/// let result = cone_pressure_u(Measured::exact(3.0), Measured::exact(0.4), Measured::exact(3.0)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`cone_pressure_propagate`] for full gradients and correlations.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `cone_pressure`; see its references.
/// - Status: complete.
pub fn cone_pressure_u<T: Float>(
    p: crate::uncertain::Measured<T>,
    alpha: crate::uncertain::Measured<T>,
    r0: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Cone,
        crate::Edge::Clamped,
        [p.value(), alpha.value(), r0.value()],
        [p.std_dev(), alpha.std_dev(), r0.std_dev()],
        None,
        false,
        || cone_pressure(p.value(), alpha.value(), r0.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`cone_pressure`].
/// # Usage
/// Arrays are ordered `[p, alpha, r0]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::cone_pressure_propagate, Edge};
/// let result = cone_pressure_propagate([3.0, 0.4, 3.0_f64], [0.0; 3], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`cone_pressure_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `cone_pressure`; see its references.
/// - Status: complete.
pub fn cone_pressure_propagate<T: Float>(
    values: [T; 3],
    std_devs: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<crate::uncertain::Fields<T, 3, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Cone,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [p, alpha, r0] = values;
            cone_pressure(p, alpha, r0)
        },
    )
}

/// First-order uncertainty for [`ellipsoid_pressure`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::ellipsoid_pressure_u, uncertain::Measured};
/// let result = ellipsoid_pressure_u(Measured::exact(3.0), Measured::exact(2.0), Measured::exact(0.4), Measured::exact(0.7)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`ellipsoid_pressure_propagate`] for full gradients and correlations.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `ellipsoid_pressure`; see its references.
/// - Status: complete.
pub fn ellipsoid_pressure_u<T: Float>(
    p: crate::uncertain::Measured<T>,
    a: crate::uncertain::Measured<T>,
    b: crate::uncertain::Measured<T>,
    phi: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Ellipsoid,
        crate::Edge::Clamped,
        [p.value(), a.value(), b.value(), phi.value()],
        [p.std_dev(), a.std_dev(), b.std_dev(), phi.std_dev()],
        None,
        false,
        || ellipsoid_pressure(p.value(), a.value(), b.value(), phi.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`ellipsoid_pressure`].
/// # Usage
/// Arrays are ordered `[p, a, b, phi]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::ellipsoid_pressure_propagate, Edge};
/// let result = ellipsoid_pressure_propagate([3.0, 2.0, 0.4, 0.7_f64], [0.0; 4], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`ellipsoid_pressure_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `ellipsoid_pressure`; see its references.
/// - Status: complete.
pub fn ellipsoid_pressure_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<crate::uncertain::Fields<T, 4, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Ellipsoid,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [p, a, b, phi] = values;
            ellipsoid_pressure(p, a, b, phi)
        },
    )
}

/// First-order uncertainty for [`torus_pressure`].
///
/// # Usage
/// Measured inputs use plain argument order and units. The nominal bits are
/// unchanged; deviations use f64 and round once. Two-sigma limits and corners warn.
/// # Errors
/// Plain input errors, invalid deviations, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::torus_pressure_u, uncertain::Measured};
/// let result = torus_pressure_u(Measured::exact(3.0), Measured::exact(2.0), Measured::exact(3.0), Measured::exact(0.7)).unwrap();
/// assert!(result.n_meridian.is_ok());
/// ```
/// # See also
/// [`torus_pressure_propagate`] for full gradients and correlations.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `torus_pressure`; see its references.
/// - Status: complete.
pub fn torus_pressure_u<T: Float>(
    p: crate::uncertain::Measured<T>,
    a: crate::uncertain::Measured<T>,
    r0: crate::uncertain::Measured<T>,
    phi: crate::uncertain::Measured<T>,
) -> Result<crate::uncertain::Membrane<T>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Torus,
        crate::Edge::Clamped,
        [p.value(), a.value(), r0.value(), phi.value()],
        [p.std_dev(), a.std_dev(), r0.std_dev(), phi.std_dev()],
        None,
        false,
        || torus_pressure(p.value(), a.value(), r0.value(), phi.value()),
    )
    .map(crate::uncertain::membrane)
}

/// Full exact gradient and correlated uncertainty for [`torus_pressure`].
/// # Usage
/// Arrays are ordered `[p, a, r0, phi]`; outputs keep the plain order.
/// `None` means independent inputs. A matrix must be finite, symmetric,
/// positive semidefinite and have unit diagonal, including exact inputs.
/// # Errors
/// Plain errors, invalid deviations or correlation, or no available output.
/// # Examples
/// ```
/// use ricemath_plates_shells::{membrane::torus_pressure_propagate, Edge};
/// let result = torus_pressure_propagate([3.0, 2.0, 3.0, 0.7_f64], [0.0; 4], None).unwrap();
/// assert!(result.fields.iter().all(Result::is_ok));
/// ```
/// # See also
/// [`torus_pressure_u`] for measured arguments.
///
/// Background: [membrane stress](https://en.wikipedia.org/wiki/Membrane_stress).
///
/// # References
///
/// - Same method as `torus_pressure`; see its references.
/// - Status: complete.
pub fn torus_pressure_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<crate::uncertain::Fields<T, 4, 2>, crate::uncertain::UncertainError> {
    crate::uncertain::run(
        crate::uncertain_math::Kind::Torus,
        crate::Edge::Clamped,
        values,
        std_devs,
        correlation,
        true,
        || {
            let [p, a, r0, phi] = values;
            torus_pressure(p, a, r0, phi)
        },
    )
}

#[rustfmt::skip]
#[path = "generated/membrane.rs"]
mod forms;
pub use forms::*;
