//! The C series helper agrees bit for bit with the Rust helper for the same terms.
use core::ffi::c_void;
use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};
use ricemath_plates_shells_capi::*;

/// Term k of the geometric series with ratio 1/2 (the context is not used).
unsafe extern "C" fn half_pow(k: u32, _ctx: *mut c_void) -> f64 {
    0.5f64.powi(k as i32)
}

/// Term k of the Leibniz series (the context is not used).
unsafe extern "C" fn leibniz(k: u32, _ctx: *mut c_void) -> f64 {
    let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
    sign / (2.0 * f64::from(k) + 1.0)
}

#[test]
fn st_agrees_with_rust_on_geometric() {
    let mut sum = 0.0f64;
    let mut n = 0u32;
    let code = unsafe {
        rm_platesshells_series_sum_st(
            Some(half_pow),
            core::ptr::null_mut(),
            200,
            1e-12,
            &mut sum,
            &mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_PLATESSHELLS_OK);
    let (rs, rn) = series_sum_st(200, 1e-12, |k| 0.5f64.powi(k as i32)).unwrap();
    assert_eq!(sum.to_bits(), rs.to_bits());
    assert_eq!(n, rn);
    assert!((sum - 2.0).abs() < 1e-11);
}

#[test]
fn aitken_agrees_with_rust_on_leibniz() {
    let mut sum = 0.0f64;
    let mut n = 0u32;
    let code = unsafe {
        rm_platesshells_series_sum_aitken(
            Some(leibniz),
            core::ptr::null_mut(),
            400,
            1e-10,
            &mut sum,
            &mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_PLATESSHELLS_OK);
    let (rs, rn) = series_sum_aitken(400, 1e-10, |k| {
        (if k % 2 == 0 { 1.0 } else { -1.0 }) / (2.0 * f64::from(k) + 1.0)
    })
    .unwrap();
    assert_eq!(sum.to_bits(), rs.to_bits());
    assert_eq!(n, rn);
}

#[test]
fn null_term_and_bad_inputs_give_codes_and_no_output() {
    let mut sum = 7.0f64;
    let mut n = 9u32;
    let code = unsafe {
        rm_platesshells_series_sum_st(
            None,
            core::ptr::null_mut(),
            10,
            1e-6,
            &mut sum,
            &mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, RM_PLATESSHELLS_NULL_POINTER);
    assert_eq!((sum, n), (7.0, 9));
    let code = unsafe {
        rm_platesshells_series_sum_aitken(
            Some(half_pow),
            core::ptr::null_mut(),
            2,
            1e-6,
            &mut sum,
            &mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, RM_PLATESSHELLS_INVALID_INPUT);
    assert_eq!((sum, n), (7.0, 9));
    let code = unsafe {
        rm_platesshells_series_sum_st(
            Some(half_pow),
            core::ptr::null_mut(),
            10,
            0.0,
            &mut sum,
            &mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, RM_PLATESSHELLS_INVALID_INPUT);
    assert_eq!((sum, n), (7.0, 9));
}
