//! Batch functions: slices in, slices out.
//! Each lane has the bits, or the error, of the scalar function.
//! Chosen: sphere and cylinder pressure (multiply and divide). Left out: cone, ellipsoid,
//! torus (`cos`, `sin`, `hypot`) and the plate series (early stop, `exp`, `sin`, `cosh`).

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
        let Self::Length { expected, found } = self;
        write!(f, "length {found} does not match length {expected}")
    }
}

impl core::error::Error for BatchError {}

/// The name of the lane kernel in use: `"scalar"`, `"avx2"`, or `"neon"`.
///
/// # Usage
///
/// Use it for many inputs in one call; each lane has the bits of the scalar function.
///
/// # Examples
///
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_plates_shells::batch_kernel()));
/// ```
///
/// # See also
///
/// - [`sphere_pressure_batch`]: the related function.
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`.
/// - Status: complete.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Checks that the three slices have the same length.
fn check_lengths<T>(p: &[T], r: &[T], out: &[Result<[T; 2], Error>]) -> Result<(), BatchError> {
    let expected = p.len();
    match [r.len(), out.len()].into_iter().find(|&n| n != expected) {
        Some(found) => Err(BatchError::Length { expected, found }),
        None => Ok(()),
    }
}

/// [`sphere_pressure`](crate::sphere_pressure) for each lane: `out[i]` is its result for
/// `p[i]` and `radius[i]`.
///
/// # Errors
///
/// [`BatchError::Length`] when the slices differ in length; `out` is not written. A bad lane
/// gets the `Error` of the scalar function.
///
/// # Usage
///
/// Use it for many inputs in one call; each lane has the bits of the scalar function.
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
/// - [`cylinder_pressure_batch`]: the related function.
///
/// Background: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// - Same method as `sphere_pressure`; see its references.
/// - Status: complete.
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
/// [`BatchError::Length`] when the slices differ in length; `out` is not written. A bad lane
/// gets the `Error` of the scalar function.
///
/// # Usage
///
/// Use it for many inputs in one call; each lane has the bits of the scalar function.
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
/// - [`sphere_pressure_batch`]: the related function.
///
/// Background: [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # References
///
/// - Same method as `cylinder_pressure`; see its references.
/// - Status: complete.
pub fn cylinder_pressure_batch<T: Float>(
    p: &[T],
    radius: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    check_lengths(p, radius, out)?;
    kernel::cylinder(p, radius, out);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
