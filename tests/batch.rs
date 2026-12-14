//! Batch functions: each lane has the bits or the error of the scalar function.

mod common;

use common::Case;
use ricemath_plates_shells::{
    BatchError, Error, Float, batch_kernel, cylinder_pressure, cylinder_pressure_batch,
    sphere_pressure, sphere_pressure_batch,
};

type Out<T> = Vec<Result<[T; 2], Error>>;

fn blank<T: Float>(n: usize) -> Out<T> {
    vec![
        Err(Error::InvalidInput {
            name: "",
            reason: ""
        });
        n
    ]
}

fn same<T: Float>(a: &Result<[T; 2], Error>, b: &Result<[T; 2], Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x
            .iter()
            .zip(y)
            .all(|(u, v)| u.to_f64().to_bits() == v.to_f64().to_bits()),
        (Err(x), Err(y)) => x == y,
        _ => false,
    }
}

type Scalar<T> = fn(T, T) -> Result<[T; 2], Error>;
type Batch<T> = fn(&[T], &[T], &mut [Result<[T; 2], Error>]) -> Result<(), BatchError>;

fn check_lanes<T: Float>(scalar: Scalar<T>, batch: Batch<T>, p: &[T], r: &[T]) {
    let mut out = blank::<T>(p.len());
    batch(p, r, &mut out).unwrap();
    assert_eq!(out.len(), p.len());
    for ((o, &x), &y) in out.iter().zip(p).zip(r) {
        assert!(same(o, &scalar(x, y)));
    }
}

fn sphere<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let (p, r) = (c.arg::<T>(0), c.arg::<T>(1));
    check_lanes(sphere_pressure::<T>, sphere_pressure_batch::<T>, &[p], &[r]);
    Ok(sphere_pressure(p, r)?.to_vec())
}

fn cylinder<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    let (p, r) = (c.arg::<T>(0), c.arg::<T>(1));
    check_lanes(
        cylinder_pressure::<T>,
        cylinder_pressure_batch::<T>,
        &[p],
        &[r],
    );
    Ok(cylinder_pressure(p, r)?.to_vec())
}

#[test]
fn fixture_rows_f64_and_f32() {
    assert!(common::replay::<f64, _>("sphere_pressure", "-", sphere::<f64>).rows > 0);
    assert!(common::replay::<f32, _>("sphere_pressure", "-", sphere::<f32>).rows > 0);
    assert!(common::replay::<f64, _>("cylinder_pressure", "-", cylinder::<f64>).rows > 0);
    assert!(common::replay::<f32, _>("cylinder_pressure", "-", cylinder::<f32>).rows > 0);
}

fn lanes<T: Float>(n: usize) -> (Vec<T>, Vec<T>) {
    let n = u32::try_from(n).unwrap();
    let p = (0..n)
        .map(|i| T::from_f64(1.0e3 + 7.0 * f64::from(i)))
        .collect();
    let r = (0..n)
        .map(|i| T::from_f64(0.25 + 0.013 * f64::from(i)))
        .collect();
    (p, r)
}

fn counts<T: Float>() {
    for n in [0, 1, 63, 64, 65, 200] {
        let (p, r) = lanes::<T>(n);
        check_lanes(sphere_pressure::<T>, sphere_pressure_batch::<T>, &p, &r);
        check_lanes(cylinder_pressure::<T>, cylinder_pressure_batch::<T>, &p, &r);
    }
}

#[test]
fn lane_counts() {
    counts::<f64>();
    counts::<f32>();
}

fn bad_lane<T: Float>() {
    let (mut p, mut r) = lanes::<T>(130);
    let bad = [f64::NAN, f64::INFINITY, -1.0, 0.0];
    for (k, v) in bad.into_iter().enumerate() {
        let (pi, ri) = (p.get_mut(3 + 40 * k), r.get_mut(70 + 10 * k));
        if let (Some(a), Some(b)) = (pi, ri) {
            *a = T::from_f64(if k < 2 { v } else { 1.0 });
            *b = T::from_f64(if k < 2 { 1.0 } else { v });
        }
    }
    check_lanes(sphere_pressure::<T>, sphere_pressure_batch::<T>, &p, &r);
    check_lanes(cylinder_pressure::<T>, cylinder_pressure_batch::<T>, &p, &r);
    let mut out = blank::<T>(130);
    sphere_pressure_batch(&p, &r, &mut out).unwrap();
    assert_eq!(out.iter().filter(|o| o.is_err()).count(), 4);
}

#[test]
fn invalid_input_in_one_lane() {
    bad_lane::<f64>();
    bad_lane::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let p = [1.0_f64; 3];
    let cases: [(usize, usize); 3] = [(2, 3), (3, 4), (3, 2)];
    for (rl, ol) in cases {
        let r = vec![1.0_f64; rl];
        let mut out = blank::<f64>(ol);
        let before = out.clone();
        let e = BatchError::Length {
            expected: 3,
            found: if rl == 3 { ol } else { rl },
        };
        assert_eq!(sphere_pressure_batch(&p, &r, &mut out), Err(e));
        assert_eq!(cylinder_pressure_batch(&p, &r, &mut out), Err(e));
        assert_eq!(out, before);
        assert_eq!(
            e.to_string(),
            "length 3 does not match length 3".replace(
                "3 does not match length 3",
                &format!("{} does not match length 3", if rl == 3 { ol } else { rl })
            )
        );
    }
}

#[test]
fn kernel_name() {
    assert_eq!(batch_kernel(), "scalar");
}
