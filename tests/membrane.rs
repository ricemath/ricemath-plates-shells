//! Membrane pressure fixture replays and independent equilibrium properties.

mod common;

use common::Case;
use ricemath_plates_shells::membrane::{
    cone_pressure, cylinder_pressure, ellipsoid_pressure, sphere_pressure, torus_pressure,
};
use ricemath_plates_shells::{Error, Float};

fn sphere<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(sphere_pressure(c.arg(0), c.arg(1))?.to_vec())
}

fn cylinder<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(cylinder_pressure(c.arg(0), c.arg(1))?.to_vec())
}

fn cone<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(cone_pressure(c.arg(0), c.arg(1), c.arg(2))?.to_vec())
}

fn ellipsoid<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(ellipsoid_pressure(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?.to_vec())
}

fn torus<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(torus_pressure(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?.to_vec())
}

#[test]
fn pressure_rows_f64_and_f32() {
    macro_rules! replay {
        ($name:literal, $function:ident, $rows:literal, $errors:literal) => {
            let a = common::replay::<f64, _>($name, "-", $function);
            let b = common::replay::<f32, _>($name, "-", $function);
            assert_eq!((a.rows, a.error_rows), ($rows, $errors));
            assert_eq!((b.rows, b.error_rows), ($rows, $errors));
        };
    }
    replay!("sphere_pressure", sphere, 15, 3);
    replay!("cylinder_pressure", cylinder, 14, 2);
    replay!("cone_pressure", cone, 20, 4);
    replay!("ellipsoid_pressure", ellipsoid, 100, 4);
    replay!("torus_pressure", torus, 45, 5);
}

#[test]
fn sphere_and_cylinder_limits() {
    for p in [-7.0_f64, 0.0, 5.0] {
        for phi in [0.0, 0.7, 1.5] {
            let e = ellipsoid_pressure(p, 2.0, 2.0, phi).unwrap();
            let s = sphere_pressure(p, 2.0).unwrap();
            for (actual, expected) in e.into_iter().zip(s) {
                assert!((actual - expected).abs() <= 4.0 * f64::EPSILON * expected.abs());
            }
        }
        assert_eq!(
            cone_pressure(p, 0.0, 2.0).unwrap(),
            cylinder_pressure(p, 2.0).unwrap()
        );
    }
}

#[test]
fn ellipsoid_laplace_equilibrium() {
    for p in [-7.0_f64, 5.0] {
        for (a, b) in [(2.0, 1.0), (1.0, 2.0)] {
            for phi in [0.3_f64, 1.0, 1.5] {
                let gg = (a * phi.sin()).hypot(b * phi.cos());
                let r1 = a * a * b * b / (gg * gg * gg);
                let r2 = a * a / gg;
                let [n0, n1] = ellipsoid_pressure(p, a, b, phi).unwrap();
                assert!((n0 / r1 + n1 / r2 - p).abs() <= 1e-13 * p.abs());
            }
        }
    }
}

#[test]
fn torus_hoop_force_is_constant() {
    for p in [-7.0_f64, 0.0, 5.0] {
        for phi in [-1.0, 0.0, 2.0] {
            let [_, hoop] = torus_pressure(p, 1.0, 3.0, phi).unwrap();
            assert_eq!(hoop, p / 2.0);
        }
    }
}

#[test]
fn invalid_inputs_and_check_order() {
    let cases = [
        (sphere_pressure(1.0_f64, 0.0), "radius"),
        (cylinder_pressure(1.0, 0.0), "radius"),
        (
            cone_pressure(1.0, core::f64::consts::FRAC_PI_2, 1.0),
            "alpha",
        ),
        (torus_pressure(1.0, 1.0, 1.0, 0.0), "r0"),
        (torus_pressure(1.0, 1.0, 0.5, 0.0), "r0"),
        (sphere_pressure(f64::NAN, 0.0), "p"),
        (cylinder_pressure(f64::INFINITY, 0.0), "p"),
        (cone_pressure(f64::NAN, -1.0, 0.0), "p"),
        (cone_pressure(1.0, -1.0, 0.0), "alpha"),
        (cone_pressure(1.0, 0.0, 0.0), "r0"),
        (ellipsoid_pressure(f64::NAN, 0.0, 0.0, -1.0), "p"),
        (ellipsoid_pressure(1.0, 0.0, 0.0, -1.0), "a"),
        (ellipsoid_pressure(1.0, 1.0, 0.0, -1.0), "b"),
        (ellipsoid_pressure(1.0, 1.0, 1.0, -1.0), "phi"),
        (
            ellipsoid_pressure(1.0, 1.0, 1.0, core::f64::consts::PI + 0.1),
            "phi",
        ),
        (torus_pressure(f64::NAN, 0.0, 0.0, f64::NAN), "p"),
        (torus_pressure(1.0, 0.0, 0.0, f64::NAN), "a"),
        (torus_pressure(1.0, 1.0, 1.0, f64::NAN), "r0"),
        (torus_pressure(1.0, 1.0, 2.0, f64::NAN), "phi"),
    ];
    for (result, expected) in cases {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}
