//! Uncertainty contracts, reference derivatives, and independent sampling.
mod common;
use ricemath_plates_shells::uncertain::{Measured, UncertainError};

#[test]
fn given_bad_standard_deviation_when_constructed_then_error_is_explicit() {
    for s in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            Measured::new(1.0, s),
            Err(UncertainError::BadStdDev { input: "" })
        ));
    }
    assert_eq!(Measured::exact(2.0).std_dev(), 0.0);
}

#[test]
fn existing_plain_reference_routes_remain_valid() {
    common::replay::<f64, _>("sphere_pressure", "-", |c| {
        ricemath_plates_shells::sphere_pressure(c.arg(0), c.arg(1)).map(Vec::from)
    });
}
