//! The plate (or shell wall) material and thickness, and the edge condition of a plate.
//!
//! Design point D2 (`PLAN.md`). Kirchhoff thin-plate theory: a linear elastic, isotropic,
//! homogeneous plate of constant thickness `h` with small deflections. The flexural rigidity
//! is `D = E h^3 / (12 (1 - nu^2))`.

use crate::error::{Error, check_positive, invalid};
use crate::float::Float;

/// A thin isotropic plate: Young's modulus, thickness, Poisson's ratio and the flexural
/// rigidity that follows from them.
///
/// Make it with [`Plate::new`]; it checks the inputs, so every `Plate` has `e`, `h` and `d`
/// finite and greater than 0 and `nu` in `(-1, 0.5]`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Plate<T> {
    /// Young's modulus `E`, finite and > 0.
    pub e: T,
    /// The thickness `h`, finite and > 0.
    pub h: T,
    /// Poisson's ratio `nu`, in `(-1, 0.5]`.
    pub nu: T,
    /// The flexural rigidity `D = E h^3 / (12 (1 - nu^2))`, finite and > 0.
    pub d: T,
}

impl<T: Float> Plate<T> {
    /// The plate of Young's modulus `e`, thickness `h` and Poisson's ratio `nu`.
    ///
    /// `d = ((e h) h) h / (12 ((1 - nu) (1 + nu)))` in this operation order.
    ///
    /// # Usage
    ///
    /// Make a `Plate` first; every plate and shell function takes it. Give `e` (a pressure
    /// unit), `h` (a length) and the dimensionless `nu` in one consistent unit system, with
    /// `e` and `h` finite and > 0 and `nu` in `(-1, 0.5]` (`spec/plate.yaml`). The spec lists
    /// `f32` and `f64`; `h^3` can overflow or underflow `f32` for extreme units, so use
    /// `f64` then. Common mistakes: `E` in `GPa` with `h` in mm, and `nu = 0.5` read as an
    /// open bound (it is allowed).
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"e"` or `"h"` when the value is not finite and > 0; `"nu"` when `nu` is
    /// not finite or not in `(-1, 0.5]`; `"h"` when `d` is not finite and > 0 in the type.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_plates_shells::Plate;
    /// let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap();
    /// assert_eq!(p.d, 1.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`circular_uniform`](crate::circular_uniform): a use of the plate, a solid round plate.
    /// - [`navier_uniform`](crate::navier_uniform): a use of the plate, a rectangular plate.
    /// - [`cylinder_edge`](crate::cylinder_edge()): a use of the plate as a shell wall.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/plate.md#plate-new`.
    ///
    /// Computes in the caller's type (`f32` or `f64`), including intermediate arithmetic.
    /// This general algorithm uses no published floating-point coefficient table.
    ///
    /// - Source: Timoshenko, S. P. and Woinowsky-Krieger, S.,
    ///   Theory of Plates and Shells (1959), background only.
    /// - Locator: missing; read: none. No source text or locator is claimed.
    /// - Status: complete.
    pub fn new(e: T, h: T, nu: T) -> Result<Self, Error> {
        check_positive("e", e)?;
        check_positive("h", h)?;
        if !(nu.is_finite() && nu > -T::ONE && nu <= T::HALF) {
            return Err(invalid("nu", "must be finite and in (-1, 0.5]"));
        }
        let twelve = T::from_f64(12.0);
        let d = e * h * h * h / (twelve * ((T::ONE - nu) * (T::ONE + nu)));
        if !(d.is_finite() && d > T::ZERO) {
            return Err(invalid(
                "h",
                "the rigidity is not finite and > 0 in the type",
            ));
        }
        Ok(Self { e, h, nu, d })
    }
}

/// The support of a plate edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Edge {
    /// Simply supported: no deflection and no bending moment at the edge.
    SimplySupported,
    /// Clamped (built in): no deflection and no slope at the edge.
    Clamped,
}

impl<T: Float> Plate<T> {
    /// Construct measured material inputs, with checked nominal rigidity.
    /// # Usage
    /// Pass the result by reference to uncertain plate functions.
    /// # Errors
    /// Invalid material or unavailable rigidity uncertainty.
    /// # Examples
    /// ```
    /// use ricemath_plates_shells::{Plate, uncertain::Measured};
    /// let p = Plate::new_u(Measured::exact(12.0_f64), Measured::exact(1.0), Measured::exact(0.0)).unwrap();
    /// assert_eq!(p.rigidity.std_dev, 0.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    ///
    /// # References
    ///
    /// - Same method as `Plate::new`; see its references.
    /// - Status: complete.
    pub fn new_u(
        e: crate::uncertain::Measured<T>,
        h: crate::uncertain::Measured<T>,
        nu: crate::uncertain::Measured<T>,
    ) -> Result<crate::uncertain::MeasuredPlate<T>, crate::uncertain::UncertainError> {
        let result = crate::uncertain::run(
            crate::uncertain_math::Kind::Plate,
            Edge::Clamped,
            [e.value(), h.value(), nu.value()],
            [e.std_dev(), h.std_dev(), nu.std_dev()],
            None,
            false,
            || Self::new(e.value(), h.value(), nu.value()).map(|p| [p.d]),
        )?;
        let [rigidity] = result.fields;
        let rigidity = rigidity
            .map_err(crate::uncertain::UncertainError::Unavailable)?
            .output;
        Ok(crate::uncertain::MeasuredPlate {
            e,
            h,
            nu,
            plain: Self::new(e.value(), h.value(), nu.value())?,
            rigidity,
        })
    }
    /// Propagate material uncertainty into rigidity with its full gradient.
    /// # Usage
    /// Input order is `[e,h,nu]`; the scalar output is flexural rigidity.
    /// # Errors
    /// Invalid material, deviations, correlation or unavailable output.
    /// # Examples
    /// ```
    /// use ricemath_plates_shells::Plate;
    /// let d = Plate::new_propagate([12.0_f64,1.0,0.0], [0.0;3], None).unwrap();
    /// assert_eq!(d.output.value, 1.0);
    /// ```
    /// # See also
    /// [`Self::new_u`].
    ///
    /// # References
    ///
    /// - Same method as `Plate::new`; see its references.
    /// - Status: complete.
    pub fn new_propagate(
        values: [T; 3],
        std_devs: [T; 3],
        correlation: Option<[[T; 3]; 3]>,
    ) -> Result<crate::uncertain::Propagated<T, 3>, crate::uncertain::UncertainError> {
        let [e, h, nu] = values;
        let result = crate::uncertain::run(
            crate::uncertain_math::Kind::Plate,
            Edge::Clamped,
            values,
            std_devs,
            correlation,
            true,
            || Self::new(e, h, nu).map(|p| [p.d]),
        )?;
        let [d] = result.fields;
        d.map_err(crate::uncertain::UncertainError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::Plate;
    use crate::error::Error;

    #[test]
    fn rigidity_and_checks() {
        let p = Plate::new(12.0_f64, 1.0, 0.0).unwrap();
        assert_eq!(p.d.to_bits(), 1.0_f64.to_bits());
        let q = Plate::new(16.0_f32, 1.0, 0.5).unwrap();
        assert!((q.d - 16.0 / 9.0).abs() < 1e-6);
        assert!(matches!(
            Plate::new(0.0_f64, 1.0, 0.3),
            Err(Error::InvalidInput { name: "e", .. })
        ));
        assert!(matches!(
            Plate::new(1.0_f64, f64::NAN, 0.3),
            Err(Error::InvalidInput { name: "h", .. })
        ));
        assert!(matches!(
            Plate::new(1.0_f32, 1.0, -1.0),
            Err(Error::InvalidInput { name: "nu", .. })
        ));
        assert!(Plate::new(1.0_f64, 1.0, 0.500_001).is_err());
        assert!(matches!(
            Plate::new(1e30_f32, 1e4, 0.3),
            Err(Error::InvalidInput { name: "h", .. })
        ));
    }
}
