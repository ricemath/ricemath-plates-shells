//! Bit-level conversion regressions and Levy fixture replay for mutation coverage.

mod common;

use common::Case;
use ricemath_plates_shells::{Error, Float, levy_clamped};

#[test]
fn conversion_preserves_nan_sign_and_leading_payload_and_quiets_nan() {
    // Given binary64 special values with explicit payload bits, when narrowed,
    // then binary32 keeps the sign and leading payload and sets the quiet bit.
    // These are representation identities, not computed fixture values.
    for (input, expected) in [
        (0x7ff0_0000_0000_0000, 0x7f80_0000), // positive infinity
        (0xfff0_0000_0000_0000, 0xff80_0000), // negative infinity
        (0x7ff0_0000_0000_0001, 0x7fc0_0000), // payload below binary32 precision
        (0x7ff0_0000_2000_0000, 0x7fc0_0001), // first retained payload bit
        (0xfff0_0000_2000_0000, 0xffc0_0001), // negative signaling NaN
        (0x7ffc_0000_0000_0000, 0x7fe0_0000), // quiet NaN with another payload bit
        (0xffff_ffff_ffff_ffff, 0xffff_ffff), // all payload bits set
    ] {
        assert_eq!(
            <f32 as Float>::from_f64(f64::from_bits(input)).to_bits(),
            expected,
            "binary64 bits {input:016x}"
        );
    }
}

#[test]
fn conversion_overflows_at_and_above_two_to_the_128() {
    // Given finite binary64 values at and above 2^128 (biased exponent 1151),
    // when narrowed, then they become signed infinity rather than signed zero.
    for input in [
        0x47f0_0000_0000_0000,
        0x47f0_0000_0000_0001,
        f64::MAX.to_bits(),
    ] {
        let value = f64::from_bits(input);
        assert_eq!(
            <f32 as Float>::from_f64(value).to_bits(),
            f32::INFINITY.to_bits()
        );
        assert_eq!(
            <f32 as Float>::from_f64(-value).to_bits(),
            f32::NEG_INFINITY.to_bits()
        );
    }
    // The immediately preceding binary32 value remains finite.
    assert_eq!(
        <f32 as Float>::from_f64(f64::from(f32::MAX)).to_bits(),
        f32::MAX.to_bits()
    );
}

fn clamped<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(levy_clamped(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

#[test]
fn levy_clamped_replays_independent_references() {
    for report in [
        common::replay::<f64, _>("levy_clamped", "-", clamped),
        common::replay::<f32, _>("levy_clamped", "-", clamped),
    ] {
        assert_eq!((report.rows, report.error_rows), (244, 4));
    }
}
