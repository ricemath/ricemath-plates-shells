//! The error type of every function, and the shared input checks.
//!
//! Design point D3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name
//! in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain.
    InvalidInput {
        /// The name of the argument (for example `"e"`, `"nu"`, `"a"`, `"r"`, `"terms"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of an argument that is not valid.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Returns the values, or an error when one is outside the finite range.
pub(crate) fn finite_result<T: Float, const N: usize>(out: [T; N]) -> Result<[T; N], Error> {
    if out.iter().all(|v| v.is_finite()) {
        Ok(out)
    } else {
        Err(invalid("result", "the result is outside the finite range"))
    }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and in `[lo, hi]`.
pub(crate) fn check_range<T: Float>(name: &'static str, v: T, lo: T, hi: T) -> Result<(), Error> {
    if v.is_finite() && v >= lo && v <= hi {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and in its stated range"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_positive, check_range};

    #[test]
    fn checks() {
        assert_eq!(check_finite("q", 1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("q", f64::NAN),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert!(check_finite("q", f32::INFINITY).is_err());
        assert_eq!(check_positive("a", 2.0_f64), Ok(()));
        assert!(check_positive("a", 0.0_f64).is_err());
        assert!(check_positive("a", f32::INFINITY).is_err());
        assert_eq!(check_range("r", 0.0_f32, 0.0, 1.0), Ok(()));
        assert_eq!(check_range("r", 1.0_f64, 0.0, 1.0), Ok(()));
        assert!(matches!(
            check_range("r", 1.5_f64, 0.0, 1.0),
            Err(Error::InvalidInput { name: "r", .. })
        ));
        assert!(check_range("r", f64::NAN, 0.0, 1.0).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "a",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input a: x");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
