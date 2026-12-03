//! Tests of the solid circular plate under a central point load and a central patch load:
//! the replay of every fixture row, and the route P properties.

mod common;

use common::Case;
use ricemath_plates_shells::circular_load::{circular_patch, circular_point};
use ricemath_plates_shells::{Edge, Error, Float, Plate, circular_uniform};

/// One `circular_point` row: `args` = `e,h,nu,a,p,r`; result `[w, slope, mr, mt, qr]`.
fn point<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(circular_point(&c.plate::<T>()?, c.edge(), c.arg(3), c.arg(4), c.arg(5))?.to_vec())
}

/// One `circular_patch` row: `args` = `e,h,nu,a,q,c,r`; result `[w, slope, mr, mt, qr]`.
fn patch<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(circular_patch(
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
fn circular_point_rows_f64_and_f32() {
    for method in ["ss", "clamped"] {
        let a = common::replay::<f64, _>("circular_point", method, point);
        let b = common::replay::<f32, _>("circular_point", method, point);
        assert_eq!((a.rows, a.error_rows), (154, 4));
        assert_eq!((b.rows, b.error_rows), (154, 4));
    }
}

#[test]
fn circular_patch_rows_f64_and_f32() {
    for method in ["ss", "clamped"] {
        let a = common::replay::<f64, _>("circular_patch", method, patch);
        let b = common::replay::<f32, _>("circular_patch", method, patch);
        assert_eq!((a.rows, a.error_rows), (544, 4));
        assert_eq!((b.rows, b.error_rows), (544, 4));
    }
}

#[test]
fn patch_covering_the_plate_matches_uniform() {
    // D = 1 / 0.91. A disk of radius a is the uniform load.
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let a = 1.0_f64;
    let q = 2.5_f64;
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        for r in [0.0_f64, 0.3, 0.9] {
            let got = circular_patch(&plate, edge, a, q, a, r).unwrap();
            let want = circular_uniform(&plate, edge, a, q, r).unwrap();
            for (left, right) in got.into_iter().zip(want) {
                assert!(
                    (left - right).abs() <= 1e-13,
                    "{edge:?} r={r}: {left} vs {right}"
                );
            }
        }
    }
}

#[test]
fn shear_matches_statics() {
    // Outside the loaded disk the rim shear carries the whole load:
    // 2 pi r qr = -p for a point force, and -q pi c^2 for a patch.
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let a = 1.0_f64;
    let p = 4.0_f64;
    let q = 6.0_f64;
    let c = 0.4_f64;
    let pi = core::f64::consts::PI;
    for edge in [Edge::SimplySupported, Edge::Clamped] {
        for r in [0.5_f64, 0.8] {
            let point = circular_point(&plate, edge, a, p, r).unwrap();
            let carried = 2.0 * pi * r * point[4];
            assert!(
                (carried + p).abs() <= 1e-12 * p.abs(),
                "{edge:?} point r={r}: {carried}"
            );
            let disk = circular_patch(&plate, edge, a, q, c, r).unwrap();
            let carried = 2.0 * pi * r * disk[4];
            let load = q * pi * c * c;
            assert!(
                (carried + load).abs() <= 1e-12 * load.abs(),
                "{edge:?} patch r={r}: {carried}"
            );
        }
    }
}

#[test]
fn point_load_edge_conditions() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let p = 3.0_f64;
    let a = 1.0_f64;
    let ss = circular_point(&plate, Edge::SimplySupported, a, p, a).unwrap();
    assert!(ss[2].abs() <= 1e-14 * p);
    let clamped = circular_point(&plate, Edge::Clamped, a, p, a).unwrap();
    assert!(clamped[1].abs() <= 1e-14 * p);
}

#[test]
fn rejected_inputs() {
    let plate = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    assert!(matches!(
        circular_point(&plate, Edge::Clamped, 1.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        circular_patch(&plate, Edge::SimplySupported, 1.0, 1.0, 0.0, 0.5),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        circular_patch(&plate, Edge::Clamped, 1.0, 1.0, 1.1, 0.5),
        Err(Error::InvalidInput { name: "c", .. })
    ));
}
