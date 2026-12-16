//! The C series helper agrees bit for bit with the Rust helper for the same terms.
use core::ffi::c_void;
use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};
use ricemath_plates_shells_capi::*;

/// Term k of the geometric series with ratio 1/2 (the context is not used).
unsafe extern "C" fn half_pow(k: u32, _ctx: *mut c_void) -> f64 {
    0.5f64.powi(i32::try_from(k).unwrap_or(i32::MAX))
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
    // SAFETY: `half_pow` is a valid C-ABI term function, the context is unused, and `sum` and `n`
    // are valid for one write each; the detail pointer is null, which the entry point allows.
    let code = unsafe {
        rm_platesshells_series_sum_st(
            Some(half_pow),
            core::ptr::null_mut(),
            200,
            1e-12,
            &raw mut sum,
            &raw mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_PLATESSHELLS_OK);
    let (rs, rn) = series_sum_st(200, 1e-12, |k| {
        0.5f64.powi(i32::try_from(k).unwrap_or(i32::MAX))
    })
    .unwrap();
    assert_eq!(sum.to_bits(), rs.to_bits());
    assert_eq!(n, rn);
    assert!((sum - 2.0).abs() < 1e-11);
}

#[test]
fn aitken_agrees_with_rust_on_leibniz() {
    let mut sum = 0.0f64;
    let mut n = 0u32;
    // SAFETY: `leibniz` is a valid C-ABI term function, the context is unused, and `sum` and `n`
    // are valid for one write each; the detail pointer is null, which the entry point allows.
    let code = unsafe {
        rm_platesshells_series_sum_aitken(
            Some(leibniz),
            core::ptr::null_mut(),
            10_000,
            1e-9,
            &raw mut sum,
            &raw mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, RM_PLATESSHELLS_OK);
    let (rs, rn) = series_sum_aitken(10_000, 1e-9, |k| {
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
    // SAFETY: a null term is passed, which the entry point must reject without writing; `sum` and
    // `n` are valid for the call and the detail pointer is null.
    let code = unsafe {
        rm_platesshells_series_sum_st(
            None,
            core::ptr::null_mut(),
            10,
            1e-6,
            &raw mut sum,
            &raw mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, RM_PLATESSHELLS_NULL_POINTER);
    assert_eq!((sum, n), (7.0, 9));
    // SAFETY: `max_terms` 2 is below the Aitken minimum, so the entry point rejects the call without
    // writing; `sum` and `n` are valid for the call and the detail pointer is null.
    let code = unsafe {
        rm_platesshells_series_sum_aitken(
            Some(half_pow),
            core::ptr::null_mut(),
            2,
            1e-6,
            &raw mut sum,
            &raw mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, RM_PLATESSHELLS_INVALID_INPUT);
    assert_eq!((sum, n), (7.0, 9));
    // SAFETY: `rel_tol` 0.0 is not greater than zero, so the entry point rejects the call without
    // writing; `sum` and `n` are valid for the call and the detail pointer is null.
    let code = unsafe {
        rm_platesshells_series_sum_st(
            Some(half_pow),
            core::ptr::null_mut(),
            10,
            0.0,
            &raw mut sum,
            &raw mut n,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code & 255, RM_PLATESSHELLS_INVALID_INPUT);
    assert_eq!((sum, n), (7.0, 9));
}
