//! Checked conversion of fixed-size exact inputs at the C boundary.
use super::{Fault, RM_PLATESSHELLS_INVALID_INPUT, code_at};
use ricemath_plates_shells::{ExactNumber, Fraction};

/// An exact signed ratio; a zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Signed numerator.
    pub num: i64,
    /// Signed denominator, which must not be zero.
    pub den: i64,
}

pub(super) trait Input: Copy {
    fn real(self) -> Option<f64>;
}

impl Input for i64 {
    fn real(self) -> Option<f64> {
        self.to_f64()
    }
}

impl Input for RmRatio {
    fn real(self) -> Option<f64> {
        let value = Fraction::new(i128::from(self.num), i128::from(self.den))?;
        let size = value.numer().unsigned_abs();
        if value.denom() == 1 && 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return None;
        }
        value.to_float()
    }
}

pub(super) fn real<T: Input>(value: T, position: usize, field: &'static str) -> Result<f64, Fault> {
    value.real().ok_or(Fault {
        code: code_at(RM_PLATESSHELLS_INVALID_INPUT, Some(position)),
        field,
        reason: "zero denominator or integer not representable in double",
    })
}

pub(super) fn array<T: Input, const N: usize>(
    values: [T; N],
    position: usize,
    field: &'static str,
) -> Result<[f64; N], Fault> {
    let mut out = [0.0; N];
    for (to, from) in out.iter_mut().zip(values) {
        *to = real(from, position, field)?;
    }
    Ok(out)
}
