//! Proof that the replay helper rejects wrong results: the oracle value passes, and a value
//! moved by more than the bound, a wrong error, and a missing error each fail.

mod common;

use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use common::Case;
use ricemath_plates_shells::{Error, Float, circular_uniform};

/// The oracle value of the row (and the stated error of an error row), in a vector long
/// enough for the index.
fn oracle<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    if c.error != "-" {
        let p = c.plate::<T>()?;
        return circular_uniform(&p, c.edge(), c.arg(3), c.arg(4), c.arg(5)).map(|r| r.to_vec());
    }
    let mut v = vec![T::ZERO; c.index + 1];
    v[c.index] = T::from_f64(c.o);
    Ok(v)
}

#[test]
fn oracle_values_pass() {
    let r = common::replay::<f64, _>("circular_uniform", "ss", oracle);
    assert_eq!(r.rows, 230);
    let r = common::replay::<f32, _>("circular_uniform", "clamped", oracle);
    assert_eq!(r.rows, 230);
}

#[test]
fn moved_value_fails() {
    let res = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f64, _>("circular_uniform", "ss", |c: &Case| {
            let mut v = oracle::<f64>(c)?;
            if c.label == "u7" && c.index == 0 {
                v[0] = c.o + 1e-6 * (1.0 + c.o.abs());
            }
            Ok(v)
        })
    }));
    assert!(res.is_err());
}

#[test]
fn wrong_or_missing_error_fails() {
    let wrong = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f64, _>("circular_uniform", "clamped", |c: &Case| {
            if c.error == "-" {
                oracle::<f64>(c)
            } else {
                Err(Error::InvalidInput {
                    name: "wrong",
                    reason: "x",
                })
            }
        })
    }));
    assert!(wrong.is_err());
    let missing = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f32, _>("circular_uniform", "ss", |c: &Case| {
            let mut v = vec![0.0_f32; c.index + 1];
            v[c.index] = <f32 as Float>::from_f64(c.o);
            Ok(v)
        })
    }));
    assert!(missing.is_err());
}
