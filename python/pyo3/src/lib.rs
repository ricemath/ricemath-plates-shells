//! The Python module `pyrmathplatesshells._native_pyo3`: the exception classes of the package and
//! the map from a core error to the class that the ctypes layer raises for the same C status.
//!
//! The classes have the names, bases, fields and status numbers of
//! `python/pyrmathplatesshells/_errors.py`. A Python class with two bases (for example
//! `PlatesShellsError` and `ValueError`) is made from Python source, so the class body below is
//! Python text run once when the module loads.

use core::ffi::CStr;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use ricemath_plates_shells::Error;
use ricemath_plates_shells_capi::error_code;

mod functions;
mod keep;
mod series;

/// The class source. `_kind` and `_kind_name` are set on this module from Rust before use.
const CLASSES: &CStr = cr#"
from types import SimpleNamespace


class PlatesShellsError(Exception):
    """Native failure with its argument position and optional numeric details."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status, detail):
        """Copy the detail of the failed call."""
        self.status = status
        self.kind = _kind(status)
        self.kind_name = _kind_name(status)
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        self.expected = detail.expected if detail.set & (1 << 0) else None
        self.found = detail.found if detail.set & (1 << 1) else None
        self.index = detail.index if detail.set & (1 << 2) else None
        self.expected_value = detail.expected_value if detail.set & (1 << 3) else None
        self.found_value = detail.found_value if detail.set & (1 << 4) else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason} (status {status})")


class InvalidInputError(PlatesShellsError, ValueError):
    """The native core refused an input."""


class NullPointerError(PlatesShellsError, ValueError):
    """A required native pointer was null."""


class PanicError(PlatesShellsError, ArithmeticError):
    """The native library caught a panic."""


class UnknownError(PlatesShellsError, ArithmeticError):
    """The native library returned an unknown failure."""


ERRORS = {1: InvalidInputError, 2: NullPointerError, 3: PanicError, 4: UnknownError}


def detail(field, reason):
    """A detail with a field and a reason and no numeric value."""
    return SimpleNamespace(field=field.encode(), reason=reason.encode(), set=0, expected=0,
                           found=0, index=0, expected_value=0.0, found_value=0.0)


def error_for(status, field, reason):
    """The exception of a nonzero status, as the ctypes layer makes it."""
    return ERRORS.get(status & 255, UnknownError)(status, detail(field, reason))
"#;

/// The exported class names, in the order of `_errors.py`.
const NAMES: [&str; 5] = [
    "PlatesShellsError",
    "InvalidInputError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
];

/// The kind of a status (its low byte), as `rm_platesshells_error_kind` gives it.
#[pyfunction]
#[pyo3(name = "_kind")]
fn kind(status: i32) -> i32 {
    status & 255
}

/// The kind name of a status, as `rm_platesshells_error_kind_name` gives it.
#[pyfunction]
#[pyo3(name = "_kind_name")]
fn kind_name(status: i32) -> &'static str {
    let names = [
        "ok",
        "invalid_input",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    let name = usize::try_from(status & 255)
        .ok()
        .and_then(|k| names.get(k));
    name.copied().unwrap_or("unknown")
}

/// The Python exception of a core error. `params[k]` holds the core error names of parameter
/// `k`, as in the C library, so the status (and its position) is the C status.
pub(crate) fn to_pyerr(py: Python<'_>, error: &Error, params: &[&[&str]]) -> PyResult<PyErr> {
    // The field and reason of the C library (`fault_of` of the C crate).
    let (field, reason) = match error {
        Error::InvalidInput { name, reason } => (*name, *reason),
        _ => ("", "the library does not know this error"),
    };
    let code = error_code(error, params);
    let classes = py.import("pyrmathplatesshells._native_pyo3")?;
    let value = classes
        .getattr("_error_for")?
        .call1((code, field, reason))?;
    Ok(PyErr::from_value(value))
}

/// Raises the exception of a C status with a field and a reason.
#[pyfunction]
fn raise_status(py: Python<'_>, status: i32, field: &str, reason: &str) -> PyResult<()> {
    if status == 0 {
        return Err(PyTypeError::new_err("status 0 is not a failure"));
    }
    let classes = py.import("pyrmathplatesshells._native_pyo3")?;
    let value = classes
        .getattr("_error_for")?
        .call1((status, field, reason))?;
    Err(PyErr::from_value(value))
}

/// Raises the exception of the core error `InvalidInput` with a name and a reason; `params`
/// gives the core error names of each parameter.
#[pyfunction]
fn raise_invalid_input(
    py: Python<'_>,
    name: String,
    reason: String,
    params: Vec<Vec<String>>,
) -> PyResult<()> {
    let name: &'static str = Box::leak(name.into_boxed_str());
    let reason: &'static str = Box::leak(reason.into_boxed_str());
    let names: Vec<Vec<&str>> = params
        .into_iter()
        .map(|p| {
            p.into_iter()
                .map(|n| &*Box::leak(n.into_boxed_str()))
                .collect()
        })
        .collect();
    let slices: Vec<&[&str]> = names.iter().map(Vec::as_slice).collect();
    Err(to_pyerr(
        py,
        &Error::InvalidInput { name, reason },
        &slices,
    )?)
}

/// The module `pyrmathplatesshells._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let classes = PyModule::from_code(
        py,
        CLASSES,
        c"pyrmathplatesshells/_native_pyo3_errors.py",
        c"pyrmathplatesshells._native_pyo3_errors",
    )?;
    classes.add_function(wrap_pyfunction!(kind, &classes)?)?;
    classes.add_function(wrap_pyfunction!(kind_name, &classes)?)?;
    for name in NAMES {
        let class = classes.getattr(name)?;
        class.setattr("__module__", "pyrmathplatesshells._native_pyo3")?;
        m.add(name, class)?;
    }
    m.add("ERRORS", classes.getattr("ERRORS")?)?;
    m.add("_error_for", classes.getattr("error_for")?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    m.add_function(wrap_pyfunction!(raise_invalid_input, m)?)?;
    functions::register(m)?;
    series::register(m)?;
    Ok(())
}
