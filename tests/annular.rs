//! Tests of the annular plate with a free inner edge: fixture replay and route P properties.

mod common;

use common::Case;
use ricemath_plates_shells::annular::{annular_inner_load, annular_uniform};
use ricemath_plates_shells::{Edge, Error, Float, Plate, circular_uniform};

/// One `annular_uniform` row: `args` = `e,h,nu,a,b,q,r`; result `[w, slope, mr, mt, qr]`.
fn uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(annular_uniform(
        &c.plate::<T>()?,
        c.edge(),
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
    )?
    .to_vec())
}

/// One `annular_inner_load` row: `args` = `e,h,nu,a,b,p,r`; result `[w, slope, mr, mt, qr]`.
fn inner_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(annular_inner_load(
        &c.plate::<T>()?,
        c.edge(),
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
    )?
    .to_vec())
}

#[test]
fn annular_uniform_rows_f64_and_f32() {
    for method in ["ss", "clamped"] {
        let a = common::replay::<f64, _>("annular_uniform", method, uniform);
        let b = common::replay::<f32, _>("annular_uniform", method, uniform);
        assert_eq!((a.rows, a.error_rows), (484, 4));
        assert_eq!((b.rows, b.error_rows), (484, 4));
    }
}

#[test]
fn annular_inner_load_rows_f64_and_f32() {
    for method in ["ss", "clamped"] {
        let a = common::replay::<f64, _>("annular_inner_load", method, inner_load);
        let b = common::replay::<f32, _>("annular_inner_load", method, inner_load);
        assert_eq!((a.rows, a.error_rows), (484, 4));
        assert_eq!((b.rows, b.error_rows), (484, 4));
    }
}

#[test]
fn free_inner_edge_and_outer_support() {
    // Plate::new(12, 1, 0.3) has D = 1 / 0.91. Inner edge free; outer edge supported.
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let (a, b, q, p) = (1.0, 0.3, 1.0, 1.0);
    let moment_tol = 1e-12 * (q.abs() + p.abs());
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let hole_pressure = annular_uniform(&plate, edge, a, b, q, b).unwrap();
        let hole_line = annular_inner_load(&plate, edge, a, b, p, b).unwrap();
        let pressure_moment = hole_pressure[2];
        let line_moment = hole_line[2];
        assert!(
            pressure_moment.abs() <= moment_tol,
            "uniform Mr(b) = {pressure_moment}"
        );
        assert!(
            line_moment.abs() <= moment_tol,
            "inner Mr(b) = {line_moment}"
        );
        let pressure_shear = hole_pressure[4];
        assert!(
            pressure_shear.abs() <= 1e-14 * q.abs(),
            "uniform Qr(b) = {pressure_shear}"
        );
        // The whole line load P is carried by the shear on the inner edge: Qr = -P / (2 pi b).
        let statics = -p / (2.0 * core::f64::consts::PI * b);
        let line_shear = hole_line[4];
        assert!(
            (line_shear - statics).abs() <= 1e-13 * statics.abs(),
            "inner Qr(b) = {line_shear}, statics {statics}"
        );

        let rim_pressure = annular_uniform(&plate, edge, a, b, q, a).unwrap();
        let rim_line = annular_inner_load(&plate, edge, a, b, p, a).unwrap();
        let pressure_defl = rim_pressure[0];
        let line_defl = rim_line[0];
        assert!(
            pressure_defl.abs() <= 1e-15,
            "uniform w(a) = {pressure_defl}"
        );
        assert!(line_defl.abs() <= 1e-15, "inner w(a) = {line_defl}");
        if edge == Edge::Clamped {
            let pressure_phi = rim_pressure[1];
            let line_phi = rim_line[1];
            assert!(
                pressure_phi.abs() <= 1e-13 * q.abs(),
                "uniform slope(a) = {pressure_phi}"
            );
            assert!(
                line_phi.abs() <= 1e-13 * p.abs(),
                "inner slope(a) = {line_phi}"
            );
        } else {
            let pressure_rim_moment = rim_pressure[2];
            let line_rim_moment = rim_line[2];
            assert!(
                pressure_rim_moment.abs() <= 1e-13 * q.abs(),
                "uniform Mr(a) = {pressure_rim_moment}"
            );
            assert!(
                line_rim_moment.abs() <= 1e-13 * p.abs(),
                "inner Mr(a) = {line_rim_moment}"
            );
        }
    }
}

#[test]
fn small_hole_approaches_the_solid_plate() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let (a, b, q, r) = (1.0, 1e-4, 1.0, 0.5);
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        let annular = annular_uniform(&plate, edge, a, b, q, r).unwrap();
        let solid = circular_uniform(&plate, edge, a, q, r).unwrap();
        let rel = (annular[0] - solid[0]).abs() / solid[0].abs();
        assert!(rel <= 1e-5, "{edge:?} relative deflection {rel}");
    }
}

#[test]
fn rejects_bad_radii_and_a_non_finite_load() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let (a, b, q, p) = (1.0, 0.3, 1.0, 1.0);
    assert!(matches!(
        annular_uniform(&plate, Edge::Clamped, 0.0, b, q, b),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        annular_uniform(&plate, Edge::Clamped, a, a, q, a),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        annular_inner_load(&plate, Edge::SimplySupported, a, a, p, a),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        annular_uniform(&plate, Edge::Clamped, a, 0.0, q, a),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        annular_uniform(&plate, Edge::SimplySupported, a, b, q, 0.2),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        annular_inner_load(&plate, Edge::Clamped, a, b, p, 0.2),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        annular_uniform(&plate, Edge::Clamped, a, b, q, a + 1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        annular_uniform(&plate, Edge::Clamped, a, b, f64::NAN, 0.5),
        Err(Error::InvalidInput { name: "q", .. })
    ));
    assert!(matches!(
        annular_inner_load(&plate, Edge::SimplySupported, a, b, f64::NAN, 0.5),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
