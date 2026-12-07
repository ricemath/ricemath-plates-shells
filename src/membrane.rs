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
