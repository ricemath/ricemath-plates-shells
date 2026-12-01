//! Tests of the solid circular plate under a uniform load (seed): the replay of every fixture
//! row with route O, and route P properties.

mod common;

use common::Case;
use ricemath_plates_shells::{Edge, Error, Float, Plate, circular_uniform};

/// One `circular_uniform` row: `args` = `e,h,nu,a,q,r`; result `[w, slope, mr, mt, qr]`.
fn uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let p = c.plate::<T>()?;
    Ok(circular_uniform(&p, c.edge(), c.arg(3), c.arg(4), c.arg(5))?.to_vec())
}

#[test]
fn circular_uniform_rows_f64_and_f32() {
    for method in ["ss", "clamped"] {
        let a = common::replay::<f64, _>("circular_uniform", method, uniform);
        let b = common::replay::<f32, _>("circular_uniform", method, uniform);
        assert_eq!((a.rows, a.error_rows), (230, 5));
        assert_eq!((b.rows, b.error_rows), (230, 5));
    }
}

#[test]
fn centre_deflection_ratio_and_edge_conditions() {
    for nu in [0.0, 0.3, 0.49] {
        let p = Plate::new(2.0e11_f64, 0.01, nu).unwrap();
        let s = circular_uniform(&p, Edge::SimplySupported, 0.4, 5e3, 0.0).unwrap();
        let c = circular_uniform(&p, Edge::Clamped, 0.4, 5e3, 0.0).unwrap();
        assert!((s[0] / c[0] - (5.0 + nu) / (1.0 + nu)).abs() < 1e-14);
        let se = circular_uniform(&p, Edge::SimplySupported, 0.4, 5e3, 0.4).unwrap();
        let ce = circular_uniform(&p, Edge::Clamped, 0.4, 5e3, 0.4).unwrap();
        assert!(
            [se[0], se[2], ce[0], ce[1]]
                .iter()
                .all(|v| v.abs() < 1e-300)
        );
    }
}

#[test]
fn shear_from_statics() {
    // The load on the disk of radius r is carried by the shear on its rim:
    // 2 pi r qr = -q pi r^2.
    let p = Plate::new(70e9_f32, 0.003, 0.33).unwrap();
    for r in [0.05_f32, 0.2, 0.3] {
        let v = circular_uniform(&p, Edge::Clamped, 0.3, 1200.0, r).unwrap();
        let total = 2.0 * core::f32::consts::PI * r * v[4];
        assert!((total + 1200.0 * core::f32::consts::PI * r * r).abs() < 1e-3);
    }
}
