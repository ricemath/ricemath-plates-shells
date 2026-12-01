//! Navier partial sums: fixture routes O and X and mechanics properties (route P).

mod common;

use common::Case;
use ricemath_plates_shells::navier::{navier_patch, navier_point, navier_uniform};
use ricemath_plates_shells::{Error, Float, Plate};

fn uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(navier_uniform(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

fn patch<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(navier_patch(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7), c.arg(8), c.arg(9)],
        [c.arg(10), c.arg(11)],
        c.count(12),
    )?
    .to_vec())
}

fn point<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(navier_point(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        [c.arg(8), c.arg(9)],
        c.count(10),
    )?
    .to_vec())
}

#[test]
fn uniform_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("navier_uniform", "-", uniform);
    let b = common::replay::<f32, _>("navier_uniform", "-", uniform);
    assert_eq!((a.rows, a.error_rows), (100, 4));
    assert_eq!((b.rows, b.error_rows), (100, 4));
    assert_eq!((a.x_rows, b.x_rows), (96, 96));
}

#[test]
fn patch_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("navier_patch", "-", patch);
    let b = common::replay::<f32, _>("navier_patch", "-", patch);
    assert_eq!((a.rows, a.error_rows), (197, 5));
    assert_eq!((b.rows, b.error_rows), (197, 5));
    assert_eq!((a.x_rows, b.x_rows), (192, 192));
}

#[test]
fn point_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("navier_point", "-", point);
    let b = common::replay::<f32, _>("navier_point", "-", point);
    assert_eq!((a.rows, a.error_rows), (197, 5));
    assert_eq!((b.rows, b.error_rows), (197, 5));
    assert_eq!((a.x_rows, b.x_rows), (192, 192));
}

#[test]
fn square_symmetry_and_supported_edge() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let [w, mx, _, _] = navier_uniform(&p, [1.0, 1.0], 1.0, [0.2, 0.7], 25).unwrap();
    let [wt, _, myt, _] = navier_uniform(&p, [1.0, 1.0], 1.0, [0.7, 0.2], 25).unwrap();
    assert!((w - wt).abs() < 1e-15);
    assert!((mx - myt).abs() < 1e-14);
    let [we, mxe, _, _] = navier_uniform(&p, [1.0, 1.0], 1.0, [0.0, 0.7], 25).unwrap();
    assert!(we.abs() < 1e-300 && mxe.abs() < 1e-300);
}

#[test]
fn whole_plate_patch_equals_uniform() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    for at in [[0.4, 2.1], [1.0, 1.5], [0.0, 0.9]] {
        let u = navier_uniform(&p, [2.0, 3.0], 1.0, at, 11).unwrap();
        let v = navier_patch(&p, [2.0, 3.0], 1.0, [1.0, 1.5, 2.0, 3.0], at, 11).unwrap();
        for (a, b) in u.into_iter().zip(v) {
            assert!((a - b).abs() <= 1e-13 * a.abs());
        }
    }
}

#[test]
fn input_errors_and_validation_order() {
    let p = Plate::new(12.0_f64, 1.0, 0.3).unwrap();
    let size = [1.0, 1.0];
    let at = [0.2, 0.7];
    let valid_patch = [0.5, 0.5, 1.0, 1.0];
    for (result, name) in [
        (navier_uniform(&p, size, 1.0, at, 0), "terms"),
        (navier_patch(&p, size, 1.0, valid_patch, at, 0), "terms"),
        (navier_point(&p, size, 1.0, at, at, 0), "terms"),
        (
            navier_patch(&p, size, 1.0, [0.0, 0.5, 1.0, 1.0], at, 1),
            "patch",
        ),
        (navier_point(&p, size, 1.0, [1.1, 0.5], at, 1), "load"),
        (navier_uniform(&p, size, 1.0, [0.5, 1.1], 1), "at"),
        (navier_uniform(&p, [0.0, 1.0], f64::NAN, at, 0), "size"),
        (navier_patch(&p, size, f64::NAN, [f64::NAN; 4], at, 0), "q"),
        (navier_point(&p, size, f64::NAN, [f64::NAN; 2], at, 0), "p"),
        (
            navier_patch(&p, size, 1.0, [f64::NAN; 4], [f64::NAN; 2], 0),
            "patch",
        ),
        (
            navier_point(&p, size, 1.0, [f64::INFINITY; 2], [f64::NAN; 2], 0),
            "load",
        ),
        (navier_uniform(&p, size, 1.0, [f64::NAN; 2], 0), "at"),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
}
