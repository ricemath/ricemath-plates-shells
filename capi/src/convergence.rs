//! C functions for the series convergence helper. A term is a C callback `double f(uint32_t k, void *ctx)`
//! with `k` counted from 0, as the core takes it. The callback gets the caller's `ctx` unchanged.
use super::{Fault, RmPlatesshellsErrorDetail, fault_of, finish, null_fault, put, run};
use core::ffi::c_void;
use ricemath_plates_shells::convergence::{series_sum_aitken, series_sum_st};

/// The term callback: the `k`-th term (from 0) of the series, with the caller context.
pub type RmPlatesshellsTermFn = unsafe extern "C" fn(k: u32, ctx: *mut c_void) -> f64;

/// Wraps the C callback as a Rust closure over the term index.
fn term_at(f: RmPlatesshellsTermFn, ctx: *mut c_void) -> impl FnMut(u32) -> f64 {
    move |k| {
        // SAFETY: the caller of the C entry point promised that `f` is a valid function and that
        // `ctx` is valid for the callback; both are passed through unchanged.
        unsafe { f(k, ctx) }
    }
}

/// Writes the sum and the term count to the caller's pointers, which the entry point checked for null.
fn write_out(sum: f64, n: u32, out_sum: *mut f64, out_terms: *mut u32) {
    // SAFETY: `out_sum` was checked for null by the caller and is valid for one write.
    unsafe { put(out_sum, sum) };
    // SAFETY: `out_terms` was checked for null by the caller and is valid for one write.
    unsafe { put(out_terms, n) };
}

/// Method ST: sums terms until a term is at most `rel_tol` times the partial sum. Writes the sum and
/// the number of terms used. Not a divergence test.
///
/// # Safety
/// `term` is a valid function, `ctx` is passed through unchanged, `out_sum` and `out_terms` are
/// null or valid for one write. `detail` is null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_platesshells_series_sum_st(
    term: Option<RmPlatesshellsTermFn>,
    ctx: *mut c_void,
    max_terms: u32,
    rel_tol: f64,
    out_sum: *mut f64,
    out_terms: *mut u32,
    detail: *mut RmPlatesshellsErrorDetail,
) -> i32 {
    let result = run(|| {
        let f = term.ok_or_else(|| null_fault(0, "term"))?;
        if out_sum.is_null() {
            return Err(null_fault(4, "out_sum"));
        }
        if out_terms.is_null() {
            return Err(null_fault(5, "out_terms"));
        }
        series_sum_st(max_terms, rel_tol, term_at(f, ctx)).map_err(|e| fault_of(&e, &[]))
    });
    match result {
        Ok((sum, n)) => {
            write_out(sum, n, out_sum, out_terms);
            // SAFETY: `detail` is null or valid for one write, as the caller promised.
            unsafe { finish(Ok(()), detail) }
        }
        // SAFETY: `detail` is null or valid for one write, as the caller promised.
        Err(fault) => unsafe { finish(Err::<(), Fault>(fault), detail) },
    }
}

/// Method A2: Aitken delta-squared on the partial sums; stops when two successive estimates agree to
/// `rel_tol`. Needs `max_terms >= 3`. Writes the sum and the number of terms used.
///
/// # Safety
/// As [`rm_platesshells_series_sum_st`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_platesshells_series_sum_aitken(
    term: Option<RmPlatesshellsTermFn>,
    ctx: *mut c_void,
    max_terms: u32,
    rel_tol: f64,
    out_sum: *mut f64,
    out_terms: *mut u32,
    detail: *mut RmPlatesshellsErrorDetail,
) -> i32 {
    let result = run(|| {
        let f = term.ok_or_else(|| null_fault(0, "term"))?;
        if out_sum.is_null() {
            return Err(null_fault(4, "out_sum"));
        }
        if out_terms.is_null() {
            return Err(null_fault(5, "out_terms"));
        }
        series_sum_aitken(max_terms, rel_tol, term_at(f, ctx)).map_err(|e| fault_of(&e, &[]))
    });
    match result {
        Ok((sum, n)) => {
            write_out(sum, n, out_sum, out_terms);
            // SAFETY: `detail` is null or valid for one write, as the caller promised.
            unsafe { finish(Ok(()), detail) }
        }
        // SAFETY: `detail` is null or valid for one write, as the caller promised.
        Err(fault) => unsafe { finish(Err::<(), Fault>(fault), detail) },
    }
}
