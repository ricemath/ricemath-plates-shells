//! The series convergence helper (methods ST and A2) for the pyo3 module. `term(k)` is a Python
//! callable; a Python exception in it is raised after the core returns, as in the ctypes layer.

use pyo3::prelude::*;
use ricemath_plates_shells::convergence;

use crate::to_pyerr;

/// Runs a core series method with `term` as the Python callable.
fn run<F>(py: Python<'_>, term: &Bound<'_, PyAny>, method: F) -> PyResult<(f64, u32)>
where
    F: FnOnce(&mut dyn FnMut(u32) -> f64) -> Result<(f64, u32), ricemath_plates_shells::Error>,
{
    let mut failure: Option<PyErr> = None;
    let outcome = {
        let mut call = |k: u32| -> f64 {
            match term.call1((k,)).and_then(|value| value.extract::<f64>()) {
                Ok(value) => value,
                Err(error) => {
                    failure.get_or_insert(error);
                    f64::NAN
                }
            }
        };
        method(&mut call)
    };
    if let Some(error) = failure {
        return Err(error);
    }
    match outcome {
        Ok(result) => Ok(result),
        Err(error) => Err(to_pyerr(
            py,
            &error,
            &[&["term"], &["max_terms"], &["rel_tol"]],
        )?),
    }
}

/// Method ST: the sum of `term(k)` from k = 0; returns `(sum, terms used)`.
#[pyfunction]
pub(crate) fn series_sum_st(
    py: Python<'_>,
    term: &Bound<'_, PyAny>,
    max_terms: u32,
    rel_tol: f64,
) -> PyResult<(f64, u32)> {
    run(py, term, |call| {
        convergence::series_sum_st(max_terms, rel_tol, call)
    })
}

/// Method A2: the Aitken delta-squared sum of `term(k)`; returns `(sum, terms used)`.
#[pyfunction]
pub(crate) fn series_sum_aitken(
    py: Python<'_>,
    term: &Bound<'_, PyAny>,
    max_terms: u32,
    rel_tol: f64,
) -> PyResult<(f64, u32)> {
    run(py, term, |call| {
        convergence::series_sum_aitken(max_terms, rel_tol, call)
    })
}

/// Adds the series functions to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(series_sum_st, m)?)?;
    m.add_function(wrap_pyfunction!(series_sum_aitken, m)?)?;
    Ok(())
}
