//! Tests of the series convergence helpers (`src/convergence.rs`) against closed-form values.
//!
//! Reference values, each with its source (read: none; the identities are standard):
//! - geometric series: sum of r^k = 1/(1 - r) for |r| < 1 (elementary identity; r = 1/2 gives 2);
//! - Basel series: sum of 1/j^2 = pi^2/6 (Euler, 1734); the tail after n terms is below 1/n;
//! - Leibniz series: sum of (-1)^k/(2k+1) = pi/4 (Gregory-Leibniz); an alternating series is
//!   bounded by its first omitted term, here 1/(2n+1).
use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};

use core::f64::consts::FRAC_PI_4;

fn geometric(r: f64) -> impl FnMut(u32) -> f64 {
    let mut t = 1.0;
    move |_| {
        let v = t;
        t *= r;
        v
    }
}

fn basel(k: u32) -> f64 {
    let j = f64::from(k) + 1.0;
    1.0 / (j * j)
}

fn leibniz(k: u32) -> f64 {
    let d = 2.0 * f64::from(k) + 1.0;
    if k % 2 == 0 { 1.0 / d } else { -1.0 / d }
}

#[test]
fn st_geometric_matches_closed_form() {
    let (s, n) = series_sum_st(500, 1e-12, geometric(0.5)).unwrap();
    assert!((s - 2.0).abs() <= 1e-11, "sum {s}");
    assert!(n < 60, "terms {n}");
}

#[test]
fn st_basel_error_is_below_tail_bound() {
    let (s, n) = series_sum_st(2_000_000, 1e-6, basel).unwrap();
    let exact = core::f64::consts::PI * core::f64::consts::PI / 6.0;
    let err = (s - exact).abs();
    assert!(err < 1.0 / f64::from(n), "err {err} terms {n}");
}

#[test]
fn st_leibniz_error_is_below_first_omitted_term() {
    let (s, n) = series_sum_st(10_000, 1e-3, leibniz).unwrap();
    let err = (s - FRAC_PI_4).abs();
    assert!(
        err <= 1.0 / (2.0 * f64::from(n) + 1.0),
        "err {err} terms {n}"
    );
}

#[test]
fn st_zero_terms_stop_at_once() {
    let (s, n) = series_sum_st::<f64, _>(5, 1e-9, |_| 0.0).unwrap();
    assert_eq!((s, n), (0.0, 1));
}

#[test]
fn aitken_geometric_is_exact_after_four_terms() {
    let (s, n) = series_sum_aitken(100, 1e-12, geometric(0.5)).unwrap();
    assert!((s - 2.0).abs() <= 1e-11, "sum {s}");
    assert_eq!(n, 4);
}

#[test]
fn aitken_leibniz_matches_pi_over_four() {
    let (s, n) = series_sum_aitken(10_000, 1e-9, leibniz).unwrap();
    assert!((s - FRAC_PI_4).abs() <= 1e-7, "sum {s} terms {n}");
    assert!(n < 10_000);
}

#[test]
fn aitken_f32_geometric() {
    let mut t = 1.0_f32;
    let (s, _) = series_sum_aitken::<f32, _>(100, 1e-5, move |_| {
        let v = t;
        t *= 0.5;
        v
    })
    .unwrap();
    assert!((s - 2.0).abs() <= 1e-4, "sum {s}");
}

#[test]
fn invalid_inputs_give_errors() {
    assert!(series_sum_st(10, 0.0, basel).is_err());
    assert!(series_sum_st(10, f64::NAN, basel).is_err());
    assert!(series_sum_st(10, -1e-6, basel).is_err());
    assert!(series_sum_st(0, 1e-6, basel).is_err());
    assert!(series_sum_aitken(2, 1e-6, basel).is_err());
    assert!(series_sum_aitken(10, f64::INFINITY, basel).is_err());
}

#[test]
fn non_finite_term_is_an_error() {
    assert!(series_sum_st(10, 1e-6, |k| if k == 3 { f64::NAN } else { 1.0 }).is_err());
    assert!(series_sum_aitken(10, 1e-6, |_| f64::INFINITY).is_err());
}

#[test]
fn no_convergence_within_max_terms_is_an_error() {
    // Terms (-2)^k: the partial sums oscillate and grow, so the small-term rule never holds.
    let mut t = 1.0;
    let growing = move |_| {
        let v = t;
        t *= -2.0;
        v
    };
    assert!(series_sum_st(500, 1e-3, growing).is_err());
    // The harmonic series diverges slowly; the Aitken values do not settle within 1000 terms.
    let harmonic = |k: u32| 1.0 / (f64::from(k) + 1.0);
    assert!(series_sum_aitken(1000, 1e-12, harmonic).is_err());
}

#[test]
fn st_is_not_a_divergence_test() {
    // The small-term rule stops on the harmonic series, because its terms shrink relative to the
    // running sum. The caller must check convergence separately.
    let harmonic = |k: u32| 1.0 / (f64::from(k) + 1.0);
    let (s, n) = series_sum_st(1000, 1e-3, harmonic).unwrap();
    assert!(s > 4.0 && n < 1000, "sum {s} terms {n}");
}
