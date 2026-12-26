//! The measured-value types are those of ricemath-core: no conversion at the boundary.
use num_core::Fraction;
use num_core::measured::Measured as Shared;
use ricemath_plates_shells::membrane::sphere_pressure_u;
use ricemath_plates_shells::uncertain::{Measured, UncertainError};

#[test]
fn given_shared_measured_when_passed_to_u_function_then_it_builds_without_conversion() {
    let p: Shared<f64> = Shared::new(3.0, 0.1).unwrap();
    let r: Shared<f64> = Shared::exact(2.0);
    let local: Measured<f64> = p;
    assert_eq!(local.value(), 3.0);
    let out = sphere_pressure_u(p, r).unwrap();
    assert!(out.n_meridian.is_ok());
}

#[test]
fn given_a_fraction_when_from_fraction_then_std_dev_is_zero() {
    let f = Fraction::new(1, 4).unwrap();
    let m = Measured::<f64>::from_fraction(f).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
    assert!(sphere_pressure_u(m, Measured::exact(2.0)).is_ok());
}

#[test]
fn given_bad_std_dev_when_question_mark_then_text_is_as_before() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let e = make().unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(
        e.to_string(),
        "std_dev of input `` is negative, infinite or NaN"
    );
}
