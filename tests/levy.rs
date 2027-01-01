//! Levy fixture replays and independent boundary, symmetry, strip-limit and input checks.

mod common;

use common::Case;
use ricemath_plates_shells::levy::{levy_clamped, levy_simply_supported};
use ricemath_plates_shells::{Error, Float, Plate};

fn supported<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(levy_simply_supported(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

fn clamped<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(levy_clamped(
        &c.plate::<T>()?,
        [c.arg(3), c.arg(4)],
        c.arg(5),
        [c.arg(6), c.arg(7)],
        c.count(8),
    )?
    .to_vec())
}

#[test]
fn replay_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("levy_simply_supported", "-", supported);
    let b = common::replay::<f32, _>("levy_simply_supported", "-", supported);
    let c = common::replay::<f64, _>("levy_clamped", "-", clamped);
    let d = common::replay::<f32, _>("levy_clamped", "-", clamped);
    for report in [a, b, c, d] {
        assert_eq!((report.rows, report.error_rows), (244, 4));
    }
}

type Solver = fn(&Plate<f64>, [f64; 2], f64, [f64; 2], u32) -> Result<[f64; 4], Error>;
const SOLVERS: [Solver; 2] = [levy_simply_supported, levy_clamped];

#[test]
fn deflection_vanishes_at_both_edges() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for solve in SOLVERS {
        for x in [0.0, 0.6, 1.0, 2.0] {
            for y in [-1.5, 1.5] {
                let [w, _, _, _] = solve(&p, [2.0, 3.0], 1.0, [x, y], 41).unwrap();
                assert!(w.abs() <= 1e-12 * 16.0 / p.d);
            }
        }
    }
}

#[test]
fn reflection_preserves_deflection_and_bending_and_reverses_twist() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for solve in SOLVERS {
        let [w, mx, my, mxy] = solve(&p, [2.0, 3.0], 1.0, [0.6, 0.4], 41).unwrap();
        let [wr, mxr, myr, reflected_twist] = solve(&p, [2.0, 3.0], 1.0, [0.6, -0.4], 41).unwrap();
        assert_eq!([w, mx, my, mxy], [wr, mxr, myr, -reflected_twist]);
    }
}

#[test]
fn long_plate_centre_approaches_strip_deflection() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    let strip = 5.0 / (384.0 * p.d);
    for solve in SOLVERS {
        let [w, _, _, _] = solve(&p, [1.0, 20.0], 1.0, [0.5, 0.0], 201).unwrap();
        // The finite-length and series-tail bound is specified in spec/levy.yaml.
        assert!((w / strip - 1.0).abs() <= 1e-6);
    }
}

#[test]
fn invalid_inputs_and_check_order() {
    let p = Plate::new(12.0, 1.0, 0.3).unwrap();
    for solve in SOLVERS {
        for (size, q, at, terms, expected) in [
            ([2.0, 3.0], 1.0, [0.6, 0.4], 0, "terms"),
            ([2.0, 3.0], 1.0, [0.6, 1.6], 41, "at"),
            ([0.0, 3.0], 1.0, [0.0, 0.0], 41, "size"),
            ([2.0, 0.0], 1.0, [0.0, 0.0], 41, "size"),
            ([f64::NAN, 3.0], f64::NAN, [f64::NAN, 0.0], 0, "size"),
            ([2.0, f64::INFINITY], 1.0, [0.0, 0.0], 41, "size"),
            ([2.0, 3.0], f64::NAN, [f64::NAN, 0.0], 0, "q"),
            ([2.0, 3.0], f64::INFINITY, [0.0, 0.0], 41, "q"),
            ([2.0, 3.0], 1.0, [f64::NAN, 0.0], 0, "at"),
            ([2.0, 3.0], 1.0, [0.0, f64::NAN], 41, "at"),
            ([2.0, 3.0], 1.0, [-0.1, 0.0], 41, "at"),
            ([2.0, 3.0], 1.0, [2.1, 0.0], 41, "at"),
            ([2.0, 3.0], 1.0, [0.0, -1.6], 41, "at"),
        ] {
            assert!(matches!(solve(&p, size, q, at, terms),
                Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
}
