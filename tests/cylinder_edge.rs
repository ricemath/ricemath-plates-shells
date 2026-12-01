//! Tests of the bending of a long thin cylinder under an edge moment and an edge shear
//! force: the replay of every fixture row, and route P properties.

mod common;

use common::Case;
use ricemath_plates_shells::cylinder_edge::cylinder_edge;
use ricemath_plates_shells::{Error, Float, Plate};

/// One `cylinder_edge` row: `args` = `e,h,nu,radius,m0,q0,x`; result `[w, slope, mx, qx]`.
fn edge<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(cylinder_edge(
        &c.plate::<T>()?,
        c.arg(3),
        [c.arg(4), c.arg(5)],
        c.arg(6),
    )?
    .to_vec())
}

#[test]
fn cylinder_edge_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("cylinder_edge", "-", edge);
    let b = common::replay::<f32, _>("cylinder_edge", "-", edge);
    assert_eq!((a.rows, a.error_rows), (436, 4));
    assert_eq!((b.rows, b.error_rows), (436, 4));
}

#[test]
fn edge_moment_and_shear_at_the_loaded_edge() {
    let p = Plate::new(2.1e11_f64, 0.01, 0.3).unwrap();
    let [_, _, mx, qx] = cylinder_edge(&p, 1.0, [2.0, -3.0], 0.0).unwrap();
    assert_eq!(mx.to_bits(), 2.0_f64.to_bits());
    assert_eq!(qx.to_bits(), (-3.0_f64).to_bits());
}

#[test]
fn loads_are_linear() {
    let p = Plate::new(2.1e11_f64, 0.01, 0.3).unwrap();
    for x in [0.01_f64, 0.05, 0.1] {
        let both = cylinder_edge(&p, 1.0, [2.0, -3.0], x).unwrap();
        let moment = cylinder_edge(&p, 1.0, [2.0, 0.0], x).unwrap();
        let shear = cylinder_edge(&p, 1.0, [0.0, -3.0], x).unwrap();
        for (i, (got, part)) in both.iter().zip(moment.iter().zip(shear.iter())).enumerate() {
            let sum = part.0 + part.1;
            let scale = got.abs().max(sum.abs());
            assert!(
                (got - sum).abs() <= 1e-14 * scale,
                "component {i} at x = {x}"
            );
        }
    }
}

#[test]
fn deflection_decays_over_one_half_wave() {
    // w(x + pi / beta) = -exp(-pi) w(x) for beta^4 = 3 (1 - nu^2) / (R^2 h^2).
    let (nu, h, radius) = (0.3_f64, 0.01_f64, 1.0_f64);
    let p = Plate::new(2.1e11, h, nu).unwrap();
    let beta = (3.0 * ((1.0 - nu) * (1.0 + nu))).sqrt().sqrt() / (radius * h).sqrt();
    let x = 0.02_f64;
    let w = cylinder_edge(&p, radius, [2.0, -3.0], x).unwrap()[0];
    let shifted = cylinder_edge(&p, radius, [2.0, -3.0], x + core::f64::consts::PI / beta).unwrap()[0];
    let expect = -(-core::f64::consts::PI).exp() * w;
    assert!((shifted - expect).abs() <= 1e-12 * expect.abs());
}

#[test]
fn input_errors() {
    let p = Plate::new(2.1e11_f64, 0.01, 0.3).unwrap();
    assert!(matches!(
        cylinder_edge(&p, 0.0, [2.0, -3.0], 0.0),
        Err(Error::InvalidInput { name: "radius", .. })
    ));
    assert!(matches!(
        cylinder_edge(&p, 1.0, [2.0, -3.0], -1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        cylinder_edge(&p, 1.0, [f64::NAN, -3.0], 0.0),
        Err(Error::InvalidInput { name: "m0", .. })
    ));
}
