//! The float trait of the crate: the operations that the functions need, for `f32` and `f64`.
//!
//! Design point D1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The number pi.
    const PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, accurate for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `sqrt(self^2 + y^2)` without overflow or underflow of the squares (libm).
    #[must_use]
    fn hypot(self, y: Self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `e^self - 1`, accurate for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The sine (libm).
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    fn cos(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;

    /// `ln(self / y)` for `self, y > 0`: `ln_1p((self - y) / y)` when `y / 2 <= self <= 2 y`
    /// (the difference is exact there, so a ratio near 1 keeps its relative accuracy), else
    /// `ln(self / y)`.
    #[must_use]
    fn ln_ratio(self, y: Self) -> Self {
        if Self::HALF * y <= self && self <= Self::TWO * y {
            ((self - y) / y).ln_1p()
        } else {
            (self / y).ln()
        }
    }
}

fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    // Binary64 uses bias 1023; binary32 normal exponents run from -126 to 127.
    let magnitude = match exponent {
        // Preserve the sign and the leading payload bits, and quiet a NaN.
        2047 => 0x7f80_0000 | (fraction >> 29) | if fraction == 0 { 0 } else { 0x0040_0000 },
        1151.. => 0x7f80_0000,
        // Normal binary32: rebias the exponent and round 52 fraction bits to 23.
        897..=1150 => ((exponent - 896) << 23) + round_shift_even(fraction, 29),
        // Subnormal binary32: include the implicit leading bit before rounding.
        873..=896 => round_shift_even(fraction | (1 << 52), 926 - exponent),
        _ => 0,
    };
    // The constructed representation occupies exactly the low four bytes.
    let [_, _, _, _, a, b, c, d] = (sign | magnitude).to_be_bytes();
    f32::from_bits(u32::from_be_bytes([a, b, c, d]))
}

// The conversion calls this only with 29 <= shift <= 53.
fn round_shift_even(value: u64, shift: u64) -> u64 {
    let retained = value >> shift;
    let remainder = value & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    retained + u64::from(remainder > halfway || (remainder == halfway && retained & 1 != 0))
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from:path, $to:path, $sqrt:path, $ln:path, $ln1p:path, $exp:path, $expm1:path, $sin:path, $cos:path, $hypot:path, $pi:expr) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const NAN: Self = <$t>::NAN;
            const INFINITY: Self = <$t>::INFINITY;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from(f64::from(v))
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn hypot(self, y: Self) -> Self {
                $hypot(self, y)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f64_to_f32,
    f64::from,
    libm::sqrtf,
    libm::logf,
    libm::log1pf,
    libm::expf,
    libm::expm1f,
    libm::sinf,
    libm::cosf,
    libm::hypotf,
    core::f32::consts::PI
);
impl_float!(
    f64,
    u64,
    f64_to_f64,
    f64_to_f64,
    libm::sqrt,
    libm::log,
    libm::log1p,
    libm::exp,
    libm::expm1,
    libm::sin,
    libm::cos,
    libm::hypot,
    core::f64::consts::PI
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64).to_bits(), 2.0_f64.to_bits());
        assert_eq!(Float::sqrt(9.0_f32).to_bits(), 3.0_f32.to_bits());
        assert_eq!(Float::ln(1.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::hypot(3.0_f32, 4.0).to_bits(), 5.0_f32.to_bits());
        assert_eq!(Float::ln_1p(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::exp_m1(0.0_f32).to_bits(), 0.0_f32.to_bits());
        assert_eq!(Float::ln_1p(1e-30_f64).to_bits(), 1e-30_f64.to_bits());
        assert_eq!(
            <f32 as Float>::PI.to_bits(),
            core::f32::consts::PI.to_bits()
        );
        assert_eq!(Float::exp(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::sin(0.0_f64).to_bits(), 0.0_f64.to_bits());
        assert_eq!(Float::cos(0.0_f32).to_bits(), 1.0_f32.to_bits());
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32).to_bits(), 2.5_f32.to_bits());
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1).to_bits(), 0.1_f32.to_bits());
        let smallest = f64::from(f32::from_bits(1));
        let half_ulp = f64::from(f32::EPSILON) * 0.5;
        let largest = f64::from(f32::MAX);
        let overflow_half_ulp = (largest - f64::from(f32::from_bits(0x7f7f_fffe))) * 0.5;
        for (input, expected) in [
            (0.0, 0.0_f32),
            (-0.0, -0.0),
            (f64::INFINITY, f32::INFINITY),
            (f64::NEG_INFINITY, f32::NEG_INFINITY),
            (smallest * 0.5, 0.0),
            (-smallest * 0.5, -0.0),
            (smallest * 1.5, f32::from_bits(2)),
            (
                f64::from(f32::MIN_POSITIVE) - smallest * 0.5,
                f32::MIN_POSITIVE,
            ),
            (1.0 + half_ulp, 1.0),
            (1.0 + 3.0 * half_ulp, f32::from_bits(1.0_f32.to_bits() + 2)),
            (largest, f32::MAX),
            (largest + overflow_half_ulp, f32::INFINITY),
        ] {
            assert_eq!(
                <f32 as Float>::from_f64(input).to_bits(),
                expected.to_bits()
            );
        }
        assert!(Float::is_nan(<f32 as Float>::from_f64(f64::NAN)));
        assert_eq!(
            <f32 as Float>::from_u32(16_777_217).to_bits(),
            16_777_216.0_f32.to_bits()
        );
        assert_eq!(Float::to_f64(0.5_f32).to_bits(), 0.5_f64.to_bits());
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f64 as Float>::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(Float::min(1.0_f64, 2.0).to_bits(), 1.0_f64.to_bits());
        assert_eq!(Float::max(1.0_f32, 2.0).to_bits(), 2.0_f32.to_bits());
        assert_eq!(<f64 as Float>::ZERO.to_bits(), 0);
        assert_eq!(<f32 as Float>::ONE.to_bits(), 1.0_f32.to_bits());
    }

    #[test]
    fn ln_ratio_keeps_ratios_near_one() {
        // (1 + 2^-40) / 1: the quotient is exact here, ln_1p gives the full accuracy.
        let tiny = 1.0 / 1_099_511_627_776.0_f64;
        let x = 1.0_f64 + tiny;
        assert_eq!(
            Float::ln_ratio(x, 1.0).to_bits(),
            libm::log1p(tiny).to_bits()
        );
        assert_eq!(
            Float::ln_ratio(8.0_f64, 1.0).to_bits(),
            libm::log(8.0).to_bits()
        );
        assert_eq!(
            Float::ln_ratio(0.25_f32, 1.0).to_bits(),
            libm::logf(0.25).to_bits()
        );
        assert_eq!(Float::ln_ratio(3.0_f32, 3.0).to_bits(), 0.0_f32.to_bits());
    }
}
