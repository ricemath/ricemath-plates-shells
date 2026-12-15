//! Batch functions: each lane has the bits or the error of the scalar function.

mod common;

use common::Case;
use ricemath_plates_shells::{
    BatchError, Error, Float, batch_kernel, cylinder_pressure, cylinder_pressure_batch,
    sphere_pressure, sphere_pressure_batch,
};

fn blank<T: Float>(n: usize) -> Vec<Result<[T; 2], Error>> {
    let e = Error::InvalidInput {
        name: "",
        reason: "",
    };
    vec![Err(e); n]
}

fn same<T: Float>(a: &Result<[T; 2], Error>, b: &Result<[T; 2], Error>) -> bool {
    let bits = |r: &Result<[T; 2], Error>| (*r).map(|v| v.map(|x| x.to_f64().to_bits()));
    bits(a) == bits(b)
}

type Scalar<T> = fn(T, T) -> Result<[T; 2], Error>;
type Batch<T> = fn(&[T], &[T], &mut [Result<[T; 2], Error>]) -> Result<(), BatchError>;

fn check_lanes<T: Float>(scalar: Scalar<T>, batch: Batch<T>, p: &[T], r: &[T]) {
    let mut out = blank::<T>(p.len());
    batch(p, r, &mut out).unwrap();
    for ((o, &x), &y) in out.iter().zip(p).zip(r) {
        assert!(same(o, &scalar(x, y)));
    }
}

fn replay<T: Float>(name: &str, scalar: Scalar<T>, batch: Batch<T>) -> usize {
    common::replay::<T, _>(name, "-", |c: &Case| {
        let (p, r) = (c.arg::<T>(0), c.arg::<T>(1));
        check_lanes(scalar, batch, &[p; 9], &[r; 9]);
        Ok(scalar(p, r)?.to_vec())
    })
    .rows
}

fn fixtures<T: Float>() {
    let s = replay::<T>("sphere_pressure", sphere_pressure, sphere_pressure_batch);
    let c = replay::<T>(
        "cylinder_pressure",
        cylinder_pressure,
        cylinder_pressure_batch,
    );
    assert!(s > 0 && c > 0);
}

#[test]
fn fixture_rows_f64_and_f32() {
    fixtures::<f64>();
    fixtures::<f32>();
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
    for n in [0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        let (p, r) = lanes::<T>(n);
        check_lanes(sphere_pressure::<T>, sphere_pressure_batch::<T>, &p, &r);
        check_lanes(cylinder_pressure::<T>, cylinder_pressure_batch::<T>, &p, &r);
    }
}

#[test]
fn lane_counts() {
    counts::<f64>();
    counts::<f32>();
    assert_eq!(batch_kernel(), expected_kernel());
}

fn bad_lane<T: Float>() {
    let (mut p, mut r) = lanes::<T>(130);
    for (k, v) in [f64::NAN, f64::INFINITY].into_iter().enumerate() {
        p[3 + 40 * k] = T::from_f64(v);
        r[70 + 10 * k] = T::from_f64(-v);
    }
    check_lanes(sphere_pressure::<T>, sphere_pressure_batch::<T>, &p, &r);
    check_lanes(cylinder_pressure::<T>, cylinder_pressure_batch::<T>, &p, &r);
}

#[test]
fn invalid_input_in_one_lane() {
    bad_lane::<f64>();
    bad_lane::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let p = [1.0_f64; 3];
    for (rl, ol, found) in [(2, 3, 2), (3, 4, 4), (3, 2, 2)] {
        let r = vec![1.0_f64; rl];
        let mut out = blank::<f64>(ol);
        let before = out.clone();
        let e = BatchError::Length { expected: 3, found };
        assert_eq!(sphere_pressure_batch(&p, &r, &mut out), Err(e));
        assert_eq!(cylinder_pressure_batch(&p, &r, &mut out), Err(e));
        assert_eq!(out, before);
        assert!(e.to_string().ends_with("length 3"));
    }
}

fn expected_kernel() -> &'static str {
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if option_env!("RICEMATH_PLATES_SHELLS_FORCE_SCALAR").is_none() {
        return "neon";
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if option_env!("RICEMATH_PLATES_SHELLS_FORCE_SCALAR").is_none()
        && std::is_x86_feature_detected!("avx2")
    {
        return "avx2";
    }
    "scalar"
}

#[test]
fn dispatch_matches_processor_and_scalar_hook() {
    assert_eq!(batch_kernel(), expected_kernel());
}

fn extremes<T: Float>() {
    let cases = [
        T::ZERO,
        -T::ZERO,
        T::ONE,
        -T::ONE,
        T::MIN_POSITIVE,
        T::MIN_POSITIVE * T::EPSILON,
        T::MAX,
        T::NAN,
        T::INFINITY,
        -T::INFINITY,
    ];
    let mut p = Vec::new();
    let mut r = Vec::new();
    for x in cases {
        for y in cases {
            p.push(x);
            r.push(y);
        }
    }
    check_lanes(sphere_pressure::<T>, sphere_pressure_batch::<T>, &p, &r);
    check_lanes(cylinder_pressure::<T>, cylinder_pressure_batch::<T>, &p, &r);
}

#[test]
fn extreme_values_have_scalar_bits_and_errors() {
    extremes::<f64>();
    extremes::<f32>();
}

#[test]
fn unaligned_inputs_and_rounding_have_scalar_bits() {
    let mut state = 1_u64;
    let p: Vec<f64> = (0..259)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            f64::from_bits(state)
        })
        .collect();
    let r: Vec<f64> = p.iter().rev().map(|x| x.abs()).collect();
    check_lanes(sphere_pressure, sphere_pressure_batch, &p[1..], &r[1..]);
    check_lanes(cylinder_pressure, cylinder_pressure_batch, &p[1..], &r[1..]);
    let p: Vec<f32> = p
        .iter()
        .map(|x| {
            let [a, b, c, d, _, _, _, _] = x.to_bits().to_ne_bytes();
            f32::from_bits(u32::from_ne_bytes([a, b, c, d]))
        })
        .collect();
    let r: Vec<f32> = p.iter().rev().map(|x| x.abs()).collect();
    check_lanes(sphere_pressure, sphere_pressure_batch, &p[1..], &r[1..]);
    check_lanes(cylinder_pressure, cylinder_pressure_batch, &p[1..], &r[1..]);
}
