//! Regression checks for the Float and Levy arithmetic mutations.

mod common;

use common::Case;
use ricemath_plates_shells::{Error, Float, levy::levy_clamped};

#[test]
fn ln_ratio_retains_one_ulp_increment_at_nonunit_scale() {
    // Scaling 3 by a power of two preserves the exact relative increment
    // 2 * epsilon / 3 of its next float. At these scales, y + 2 rounds to y,
    // so the mutated upper bound rejects even this adjacent input.
    let scale_f64 = 3.0 * 2.0_f64.powi(60);
    let scale_f32 = 3.0 * 2.0_f32.powi(30);
    let next_f64 = f64::from_bits(scale_f64.to_bits() + 1);
    let next_f32 = f32::from_bits(scale_f32.to_bits() + 1);
    assert_eq!(
        next_f64.ln_ratio(scale_f64).to_bits(),
        libm::log1p(2.0 * f64::EPSILON / 3.0).to_bits()
    );
    assert_eq!(
        next_f32.ln_ratio(scale_f32).to_bits(),
        libm::log1pf(2.0 * f32::EPSILON / 3.0).to_bits()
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
fn levy_clamped_fixture_replay() {
    for report in [
        common::replay::<f64, _>("levy_clamped", "-", clamped),
        common::replay::<f32, _>("levy_clamped", "-", clamped),
    ] {
        assert_eq!((report.rows, report.error_rows), (244, 4));
    }
}
