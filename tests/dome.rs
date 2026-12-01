//! Dome fixture replays and independent membrane equilibrium properties.

mod common;

use common::Case;
use ricemath_plates_shells::dome::{
    conical_roof_weight, spherical_dome_snow, spherical_dome_weight,
};
use ricemath_plates_shells::{Error, Float};

fn weight<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(spherical_dome_weight(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn snow<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(spherical_dome_snow(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn cone<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(conical_roof_weight(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

#[test]
fn spherical_dome_weight_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("spherical_dome_weight", "-", weight);
    let b = common::replay::<f32, _>("spherical_dome_weight", "-", weight);
    assert_eq!((a.rows, a.error_rows), (52, 4));
    assert_eq!((b.rows, b.error_rows), (52, 4));
}

#[test]
fn spherical_dome_snow_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("spherical_dome_snow", "-", snow);
    let b = common::replay::<f32, _>("spherical_dome_snow", "-", snow);
    assert_eq!((a.rows, a.error_rows), (44, 4));
    assert_eq!((b.rows, b.error_rows), (44, 4));
}

#[test]
fn conical_roof_weight_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("conical_roof_weight", "-", cone);
    let b = common::replay::<f32, _>("conical_roof_weight", "-", cone);
    assert_eq!((a.rows, a.error_rows), (52, 4));
    assert_eq!((b.rows, b.error_rows), (52, 4));
}

#[test]
fn weight_cap_vertical_equilibrium() {
    let (g, radius) = (2.0, 5.0);
    for phi in [0.2_f64, 1.0, 2.0] {
        let [meridian, _] = spherical_dome_weight(g, radius, phi).unwrap();
        let rim = -2.0 * core::f64::consts::PI * radius * phi.sin().powi(2) * meridian;
        let load = 2.0 * core::f64::consts::PI * radius.powi(2) * (1.0 - phi.cos()) * g;
        assert!((rim - load).abs() <= 1e-13 * load.abs());
    }
}

#[test]
fn snow_normal_equilibrium() {
    let (s, radius) = (2.0, 5.0);
    for phi in [0.0_f64, 0.5, 1.2] {
        let [meridian, hoop] = spherical_dome_snow(s, radius, phi).unwrap();
        assert!(((meridian + hoop) / radius + s * phi.cos().powi(2)).abs() <= 1e-13 * s);
    }
}

#[test]
fn weight_hoop_changes_from_compression_to_tension() {
    let [_, compression] = spherical_dome_weight(2.0_f64, 5.0, 0.85).unwrap();
    let [_, tension] = spherical_dome_weight(2.0_f64, 5.0, 0.95).unwrap();
    assert!(compression < 0.0);
    assert!(tension > 0.0);
}

#[test]
fn cone_apex_has_zero_forces() {
    for alpha in [0.0_f64, 0.5, 1.2] {
        let forces = conical_roof_weight(2.0, alpha, 0.0).unwrap();
        assert!(forces.iter().all(|force| force.abs() < f64::MIN_POSITIVE));
    }
}

fn assert_invalid(result: Result<[f64; 2], Error>, expected: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
}

#[test]
fn excluded_endpoints_and_negative_distance() {
    assert_invalid(
        spherical_dome_weight(2.0, 5.0, core::f64::consts::PI),
        "phi",
    );
    assert_invalid(spherical_dome_snow(2.0, 5.0, 1.6), "phi");
    assert_invalid(
        conical_roof_weight(2.0, core::f64::consts::FRAC_PI_2, 1.0),
        "alpha",
    );
    assert_invalid(conical_roof_weight(2.0, 0.5, -1.0), "s");
}

#[test]
fn nonfinite_inputs_and_validation_order() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_invalid(spherical_dome_weight(bad, 0.0, -1.0), "g");
        assert_invalid(spherical_dome_snow(bad, 0.0, -1.0), "s");
        assert_invalid(conical_roof_weight(bad, -1.0, -1.0), "g");
        assert_invalid(spherical_dome_weight(2.0, bad, -1.0), "radius");
        assert_invalid(spherical_dome_snow(2.0, bad, -1.0), "radius");
        assert_invalid(spherical_dome_weight(2.0, 5.0, bad), "phi");
        assert_invalid(spherical_dome_snow(2.0, 5.0, bad), "phi");
        assert_invalid(conical_roof_weight(2.0, bad, -1.0), "alpha");
        assert_invalid(conical_roof_weight(2.0, 0.5, bad), "s");
    }
    for radius in [0.0, -1.0] {
        assert_invalid(spherical_dome_weight(2.0, radius, -1.0), "radius");
        assert_invalid(spherical_dome_snow(2.0, radius, -1.0), "radius");
    }
    assert_invalid(spherical_dome_weight(2.0, 5.0, -0.1), "phi");
    assert_invalid(spherical_dome_snow(2.0, 5.0, -0.1), "phi");
    assert_invalid(conical_roof_weight(2.0, -0.1, -1.0), "alpha");
}

#[test]
fn snow_equator_and_cone_axis_are_included() {
    let [meridian, hoop] = spherical_dome_snow(2.0_f64, 5.0, core::f64::consts::FRAC_PI_2).unwrap();
    assert!((meridian + hoop).abs() < 1e-13);
    let [meridian, hoop] = conical_roof_weight(2.0_f64, 0.0, 3.0).unwrap();
    assert!((meridian + 3.0).abs() < 1e-13);
    assert!(hoop.abs() < f64::MIN_POSITIVE);
}
