//! The public functions of the package, with the names, parameter names and `f64` and `f32`
//! forms of the ctypes layer (`python/pyrmplatesshells/_native.py`, `CALLS`).
//!
//! Each function reads its Python arguments with the GIL, runs the core without the GIL, and
//! gives the result dataclass of the ctypes layer. A core error gives the exception and the C
//! status of the C library. A slice input (`loads`, `size`, `at`, `load`, `patch`) is a tuple, a
//! list or a C-contiguous buffer (buffer protocol); a buffer that is not contiguous gives a
//! `TypeError`, as in the ctypes layer.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};
use ricemath_plates_shells::{Edge, Error, Plate};

use crate::to_pyerr;

/// A float of a function form: `f64` or `f32`.
trait Scalar: Element + Copy + Send {
    /// Reads one Python number.
    fn from_any(obj: &Bound<'_, PyAny>) -> PyResult<Self>;
}

impl Scalar for f64 {
    fn from_any(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
}

impl Scalar for f32 {
    fn from_any(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        obj.extract()
    }
}

/// Reads `N` numbers from a tuple, a list or a C-contiguous buffer.
fn vector<T: Scalar, const N: usize>(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<[T; N]> {
    let values: Vec<T> = if obj.is_instance_of::<PyTuple>() || obj.is_instance_of::<PyList>() {
        obj.try_iter()?
            .map(|item| T::from_any(&item?))
            .collect::<PyResult<_>>()?
    } else {
        let buffer = PyBuffer::<T>::get(obj)?;
        if !buffer.is_c_contiguous() {
            return Err(PyTypeError::new_err(format!(
                "{name}: the buffer is not contiguous"
            )));
        }
        buffer.to_vec(obj.py())?
    };
    let found = values.len();
    values
        .try_into()
        .map_err(|_| PyValueError::new_err(format!("{name}: expected {N} values, found {found}")))
}

/// The core edge of a C edge code (`Take for i32` of the C library).
fn edge_of(code: i32) -> Result<Edge, Error> {
    match code {
        0 => Ok(Edge::SimplySupported),
        1 => Ok(Edge::Clamped),
        _ => Err(Error::InvalidInput {
            name: "edge",
            reason: "must be 0 or 1",
        }),
    }
}

/// The result dataclass `out` of the ctypes layer with the given values.
fn result<'py, T: Scalar + IntoPyObject<'py>, const N: usize>(
    py: Python<'py>,
    out: &str,
    values: [T; N],
) -> PyResult<Py<PyAny>> {
    let types = py.import("pyrmplatesshells._functions")?.getattr("TYPES")?;
    let args = PyTuple::new(py, values)?;
    Ok(types.get_item(out)?.call1(args)?.unbind())
}

/// Reads one Python argument of a kind; an argument with no kind is a scalar.
macro_rules! read {
    ([plate], $t:ty, $v:ident) => {
        [
            <$t>::from_any(&$v.getattr("e")?)?,
            <$t>::from_any(&$v.getattr("h")?)?,
            <$t>::from_any(&$v.getattr("nu")?)?,
        ]
    };
    ([edge], $t:ty, $v:ident) => {
        $v.extract::<i32>()?
    };
    ([pair], $t:ty, $v:ident) => {
        vector::<$t, 2>($v, stringify!($v))?
    };
    ([quad], $t:ty, $v:ident) => {
        vector::<$t, 4>($v, stringify!($v))?
    };
    ([count], $t:ty, $v:ident) => {
        $v.extract::<u32>()?
    };
    ([], $t:ty, $v:ident) => {
        <$t>::from_any($v)?
    };
}

/// Turns one read argument into its core argument, in argument order as the C library does.
macro_rules! core_of {
    ([plate], $v:ident) => {
        &{
            let [e, h, nu] = $v;
            Plate::new(e, h, nu)?
        }
    };
    ([edge], $v:ident) => {
        edge_of($v)?
    };
    ([$($k:ident)?], $v:ident) => {
        $v
    };
}

/// The core error names of one argument (`names!` of the C library).
macro_rules! names {
    ([plate], $p:ident) => {
        &["e", "h", "nu"]
    };
    ([pair], loads) => {
        &["m0", "q0"]
    };
    ([$($k:ident)?], $p:ident) => {
        &[stringify!($p)]
    };
}

/// Defines the form `$name` (float `$t`) that calls the core function `$core`.
macro_rules! export {
    ($name:ident, $core:ident, $t:ty, $out:literal, ($($p:ident $(: $k:ident)?),*)) => {
        #[doc = concat!("A pyo3 form (", stringify!($t), "); consistent units and radians.")]
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $name(py: Python<'_>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            let params: &[&[&str]] = &[$(names!([$($k)?], $p)),*];
            $(let $p = read!([$($k)?], $t, $p);)*
            let computed = py.detach(move || -> Result<_, Error> {
                $(let $p = core_of!([$($k)?], $p);)*
                ricemath_plates_shells::$core($($p),*)
            });
            match computed {
                Ok(values) => result::<$t, _>(py, $out, values),
                Err(error) => Err(to_pyerr(py, &error, params)?),
            }
        }
    };
}

/// Defines the `f64` form `$name` and the `f32` form `$name32` of each function, and `register`.
macro_rules! functions {
    ($($name:ident, $name32:ident, $out:literal, $params:tt;)*) => {
        $(
            export!($name, $name, f64, $out, $params);
            export!($name32, $name, f32, $out, $params);
        )*

        /// Adds every function to the module, grouped by core module.
        pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                m.add_function(wrap_pyfunction!($name, m)?)?;
                m.add_function(wrap_pyfunction!($name32, m)?)?;
            )*
            Ok(())
        }
    };
}

functions! {
    // Module `circular`.
    circular_uniform, circular_uniform_f32, "out5", (plate: plate, edge: edge, a, q, r);
    // Module `annular`.
    annular_uniform, annular_uniform_f32, "out5", (plate: plate, edge: edge, a, b, q, r);
    annular_inner_load, annular_inner_load_f32, "out5", (plate: plate, edge: edge, a, b, p, r);
    // Module `circular_load`.
    circular_point, circular_point_f32, "out5", (plate: plate, edge: edge, a, p, r);
    circular_patch, circular_patch_f32, "out5", (plate: plate, edge: edge, a, q, c, r);
    // Module `cylinder_edge`.
    cylinder_edge, cylinder_edge_f32, "out4", (plate: plate, radius, loads: pair, x);
    // Module `dome`.
    spherical_dome_weight, spherical_dome_weight_f32, "out2", (g, radius, phi);
    spherical_dome_snow, spherical_dome_snow_f32, "out2", (s, radius, phi);
    conical_roof_weight, conical_roof_weight_f32, "out2", (g, alpha, s);
    // Module `levy`.
    levy_simply_supported, levy_simply_supported_f32, "outm",
        (plate: plate, size: pair, q, at: pair, terms: count);
    levy_clamped, levy_clamped_f32, "outm", (plate: plate, size: pair, q, at: pair, terms: count);
    // Module `membrane`.
    sphere_pressure, sphere_pressure_f32, "out2", (p, radius);
    cylinder_pressure, cylinder_pressure_f32, "out2", (p, radius);
    cone_pressure, cone_pressure_f32, "out2", (p, alpha, r0);
    ellipsoid_pressure, ellipsoid_pressure_f32, "out2", (p, a, b, phi);
    torus_pressure, torus_pressure_f32, "out2", (p, a, r0, phi);
    // Module `navier`.
    navier_uniform, navier_uniform_f32, "outm", (plate: plate, size: pair, q, at: pair, terms: count);
    navier_patch, navier_patch_f32, "outm",
        (plate: plate, size: pair, q, patch: quad, at: pair, terms: count);
    navier_point, navier_point_f32, "outm",
        (plate: plate, size: pair, p, load: pair, at: pair, terms: count);
}
