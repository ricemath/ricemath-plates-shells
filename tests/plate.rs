//! Tests of the plate type `Plate` (seed): the replay of every fixture row of `Plate::new`
//! with route O.

mod common;

use common::Case;
use ricemath_plates_shells::{Error, Float};

/// One `plate` row: `args` = `e,h,nu`; result `[d]`.
fn plate<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![c.plate::<T>()?.d])
}

#[test]
fn plate_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("plate", "-", plate);
    let b = common::replay::<f32, _>("plate", "-", plate);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (13, 6, 13, 6));
}

#[test]
fn rigidity_scales_with_the_cube_of_the_thickness() {
    let p1 = ricemath_plates_shells::Plate::new(70e9_f64, 0.002, 0.33).unwrap();
    let p2 = ricemath_plates_shells::Plate::new(70e9_f64, 0.004, 0.33).unwrap();
    assert!((p2.d / p1.d - 8.0).abs() < 1e-14);
}
