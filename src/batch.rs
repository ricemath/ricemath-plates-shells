//! Batch functions: slices in, slices out, for many inputs in one call.
//!
//! Each lane has the same bits, or the same error, as the scalar function for that element.
//! The functions chosen are [`sphere_pressure_batch`] and [`cylinder_pressure_batch`]: their
//! work is a fixed run of multiply and divide. The others were left out: the cone, ellipsoid
//! and torus spend their time in `cos`, `sin` and `hypot`; the plate series stop early or
//! spend their time in `exp`, `sin` and `cosh`.
//!
//! The chunks have at most 64 lanes and live on the stack, so nothing is allocated.

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The slices do not have the same length. Nothing was written.
    Length {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice that does not match.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { expected, found } => {
                write!(f, "length {found} does not match length {expected}")
            }
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the lane kernel in use: `"scalar"`.
///
/// # Usage
///
/// Call it to see which lane code runs the batch functions. Today it is always `"scalar"`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_plates_shells::batch_kernel(), "scalar");
/// ```
///
/// # See also
///
/// - [`sphere_pressure_batch`]: a batch function that uses this kernel.
#[must_use]
pub const fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Checks that the three slices have the same length.
fn check_lengths<T>(
    p: &[T],
    radius: &[T],
    out: &[Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    let expected = p.len();
    for found in [radius.len(), out.len()] {
        if found != expected {
            return Err(BatchError::Length { expected, found });
        }
    }
    Ok(())
}

/// [`sphere_pressure`](crate::sphere_pressure) for each lane: `out[i]` is its result for
/// `p[i]` and `radius[i]`.
///
/// # Errors
///
/// Returns [`BatchError::Length`] when the three slices differ in length; `out` is not
/// written. A lane with a bad input gets the `Error` of the scalar function in `out[i]`.
///
/// # Usage
///
/// Use it to run the scalar function for many inputs in one call. Give three slices of one
/// length. Each lane has the same bits as the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Error, sphere_pressure_batch};
/// let mut out = [Err(Error::InvalidInput { name: "", reason: "" }); 2];
/// sphere_pressure_batch(&[4.0_f64, 1.0], &[2.0, 2.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok([4.0, 4.0]));
/// ```
///
/// # See also
///
/// - [`cylinder_pressure_batch`]: the batch form for the other shell.
/// - [`sphere_pressure`](crate::sphere_pressure): the scalar function.
pub fn sphere_pressure_batch<T: Float>(
    p: &[T],
    radius: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    check_lengths(p, radius, out)?;
    kernel::sphere(p, radius, out);
    Ok(())
}

/// [`cylinder_pressure`](crate::cylinder_pressure) for each lane: `out[i]` is its result for
/// `p[i]` and `radius[i]`.
///
/// # Errors
///
/// Returns [`BatchError::Length`] when the three slices differ in length; `out` is not
/// written. A lane with a bad input gets the `Error` of the scalar function in `out[i]`.
///
/// # Usage
///
/// Use it to run the scalar function for many inputs in one call. Give three slices of one
/// length. Each lane has the same bits as the scalar function.
///
/// # Examples
///
/// ```
/// use ricemath_plates_shells::{Error, cylinder_pressure_batch};
/// let mut out = [Err(Error::InvalidInput { name: "", reason: "" }); 1];
/// cylinder_pressure_batch(&[4.0_f64], &[2.0], &mut out).unwrap();
/// assert_eq!(out[0], Ok([4.0, 8.0]));
/// ```
///
/// # See also
///
/// - [`sphere_pressure_batch`]: the batch form for the other shell.
/// - [`cylinder_pressure`](crate::cylinder_pressure): the scalar function.
pub fn cylinder_pressure_batch<T: Float>(
    p: &[T],
    radius: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    check_lengths(p, radius, out)?;
    kernel::cylinder(p, radius, out);
    Ok(())
}
