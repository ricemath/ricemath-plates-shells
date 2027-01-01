//! Convergence helpers for the series of the crate: sums of a term sequence with a stop rule.
//!
//! Two methods, each named by its abbreviation in the function name:
//! - [`series_sum_st`] (method ST, small-term stop): add the terms in order and stop when the last
//!   term is at most `rel_tol` times the magnitude of the partial sum. Its error is about the size
//!   of the tail, which is not bounded by the last term for slowly converging series.
//! - [`series_sum_aitken`] (method A2, Aitken delta-squared): extrapolate the last three partial
//!   sums and stop when two successive extrapolated values agree to `rel_tol`. It is exact for a
//!   geometric sequence of partial sums and accelerates alternating series.
//!
//! Both give the sum and the number of terms used. Units: the terms and the sum are dimensionless
//! (the caller scales them). Valid range: `rel_tol` finite and greater than 0; every term and the
//! running sum finite; `max_terms >= 1` for ST and `>= 3` for A2. When no stop rule holds within
//! `max_terms` terms, the function gives an error and no partial sum.
//!
//! Citation: the methods are standard. The Aitken delta-squared process is from A. C. Aitken,
//! "On Bernoulli's numerical solution of algebraic equations", Proc. Roy. Soc. Edinburgh 46
//! (1926). Read: none (no text of the source was read; no page is cited). The small-term stop is
//! the usual rule for a series with terms of one sign or alternating signs.
//!
//! ```
//! use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};
//! // Geometric series with ratio 1/2: the sum is 2.
//! let (s, n) = series_sum_st::<f64, _>(200, 1e-12, {
//!     let mut t = 1.0;
//!     move |_| { let v = t; t *= 0.5; v }
//! })
//! .unwrap();
//! assert!((s - 2.0).abs() < 1e-11 && n < 60);
//! ```

use crate::error::{Error, check_finite, check_positive, invalid};
use crate::float::Float;

/// Checks the relative tolerance of both methods: finite and greater than 0.
fn check_rel_tol<T: Float>(rel_tol: T) -> Result<(), Error> {
    check_finite("rel_tol", rel_tol)?;
    check_positive("rel_tol", rel_tol)
}

/// Sums the series `term(0) + term(1) + ...` with the small-term stop (method ST).
///
/// `term(k)` gives the term with index `k` (counted from 0). The sum stops after term `k` when
/// `|term(k)| <= rel_tol * |sum|`. Units: dimensionless. Valid range: `rel_tol > 0` and finite,
/// `max_terms >= 1`, every term and the sum finite. Gives the sum and the number of terms used.
/// Citation: the small-term stop is the usual rule (see the module doc); read: none.
/// Not a divergence test: a slowly divergent series such as the harmonic series can satisfy the
/// rule, so the caller must check convergence separately.
///
/// # Errors
/// [`Error::InvalidInput`] when an input is not valid, a term or the sum is not finite, or no
/// stop rule holds within `max_terms` terms.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::convergence::series_sum_st;
/// // Alternating series 1 - 1/2 + 1/4 - ... = 2/3.
/// let (s, _) = series_sum_st::<f64, _>(100, 1e-10, {
///     let mut t = 1.0;
///     move |_| { let v = t; t *= -0.5; v }
/// })
/// .unwrap();
/// assert!((s - 2.0 / 3.0).abs() < 1e-9);
/// ```
///
/// # Usage
///
/// Use it for a series whose terms shrink quickly relative to the running sum. For an extrapolated
/// sum of an alternating or geometric-like series use [`series_sum_aitken`]. The rule is not a
/// divergence test: check convergence separately.
///
/// # See also
///
/// - [`series_sum_aitken`]: method A2, Aitken delta-squared extrapolation.
///
/// Background: [convergent series](https://en.wikipedia.org/wiki/Convergent_series).
///
/// # References
///
/// - Method: `docs/methods/convergence.md#series_sum_st`.
/// - Status: complete.
pub fn series_sum_st<T: Float, F: FnMut(u32) -> T>(
    max_terms: u32,
    rel_tol: T,
    mut term: F,
) -> Result<(T, u32), Error> {
    check_rel_tol(rel_tol)?;
    if max_terms == 0 {
        return Err(invalid("max_terms", "must be at least 1"));
    }
    let mut sum = T::ZERO;
    for k in 0..max_terms {
        let t = term(k);
        check_finite("term", t)?;
        sum = sum + t;
        check_finite("sum", sum)?;
        if t.abs() <= rel_tol * sum.abs() {
            return Ok((sum, k + 1));
        }
    }
    Err(invalid(
        "max_terms",
        "no stop rule holds within max_terms terms",
    ))
}

/// Sums the series `term(0) + term(1) + ...` with Aitken delta-squared extrapolation (method A2).
///
/// After each term from the third on, the extrapolated value of the last three partial sums
/// `p(n-2), p(n-1), p(n)` is `p(n) - (p(n) - p(n-1))^2 / (p(n) - 2 p(n-1) + p(n-2))`; when the
/// denominator is 0 the partial sum itself is used. The sum stops when two successive extrapolated
/// values differ by at most `rel_tol` times the newer one. Units: dimensionless. Valid range:
/// `rel_tol > 0` and finite, `max_terms >= 3`, every term and the sum finite. Gives the
/// extrapolated sum and the number of terms used. Citation: Aitken (1926), see the module doc; read:
/// none.
///
/// # Errors
/// [`Error::InvalidInput`] when an input is not valid, a term or the sum is not finite, or the
/// extrapolated values do not agree within `max_terms` terms.
///
/// # Examples
/// ```
/// use ricemath_plates_shells::convergence::series_sum_aitken;
/// // Leibniz series: 1 - 1/3 + 1/5 - ... = pi/4.
/// let (s, _) = series_sum_aitken::<f64, _>(10_000, 1e-9, |k| {
///     let d = 2.0 * f64::from(k) + 1.0;
///     if k % 2 == 0 { 1.0 / d } else { -1.0 / d }
/// })
/// .unwrap();
/// assert!((s - core::f64::consts::FRAC_PI_4).abs() < 1e-9);
/// ```
///
/// # Usage
///
/// Use it for an alternating series or a series whose partial sums converge geometrically. It is
/// exact after four terms for a geometric sequence of partial sums. For a plain stop on the last
/// term use [`series_sum_st`]. The rule is not a divergence test: check convergence separately.
///
/// # See also
///
/// - [`series_sum_st`]: method ST, small-term stop.
///
/// Background: [Aitken's delta-squared process](https://en.wikipedia.org/wiki/Aitken%27s_delta-squared_process).
///
/// # References
///
/// - Method: `docs/methods/convergence.md#series_sum_aitken`.
/// - Source: Aitken, A. C., On Bernoulli's numerical solution of algebraic equations (1926).
///   Locator: missing; read: none; see-also; not read; background only.
/// - Status: complete.
pub fn series_sum_aitken<T: Float, F: FnMut(u32) -> T>(
    max_terms: u32,
    rel_tol: T,
    mut term: F,
) -> Result<(T, u32), Error> {
    check_rel_tol(rel_tol)?;
    if max_terms < 3 {
        return Err(invalid("max_terms", "Aitken needs at least 3 terms"));
    }
    let mut sum = T::ZERO;
    let mut prev1 = T::ZERO; // p(n-1)
    let mut prev2 = T::ZERO; // p(n-2)
    let mut last: Option<T> = None;
    for k in 0..max_terms {
        let t = term(k);
        check_finite("term", t)?;
        sum = sum + t;
        check_finite("sum", sum)?;
        if k >= 2 {
            let d1 = sum - prev1;
            let dd = sum - (T::TWO * prev1) + prev2;
            let est = if dd == T::ZERO {
                sum
            } else {
                sum - (d1 * d1) / dd
            };
            check_finite("extrapolated sum", est)?;
            if let Some(old) = last {
                if (est - old).abs() <= rel_tol * est.abs() {
                    return Ok((est, k + 1));
                }
            }
            last = Some(est);
        }
        prev2 = prev1;
        prev1 = sum;
    }
    Err(invalid(
        "max_terms",
        "extrapolated sums do not agree within max_terms terms",
    ))
}

#[rustfmt::skip]
#[path = "generated/convergence.rs"]
mod forms;
pub use forms::*;
