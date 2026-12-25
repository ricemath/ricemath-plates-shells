//! The public functions with the names, parameter names and `f64` and `f32` forms of the ctypes
//! layer. Each reads its arguments with the GIL and runs the core without it. A slice input is
//! a tuple, a list or a C-contiguous buffer; other buffers give `TypeError`, as in ctypes.

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};
use ricemath_plates_shells::{Edge, Error, Plate};

use crate::to_pyerr;

/// A float of a function form: `f64` or `f32`.
trait Scalar: Element + Copy + Send + for<'a, 'py> FromPyObject<'a, 'py, Error = PyErr> {}

impl<T: Element + Copy + Send + for<'a, 'py> FromPyObject<'a, 'py, Error = PyErr>> Scalar for T {}

/// Reads `N` numbers from a tuple, a list or a C-contiguous buffer.
fn vector<T: Scalar, const N: usize>(obj: &Bound<'_, PyAny>, name: &str) -> PyResult<[T; N]> {
    let values: Vec<T> = if obj.is_instance_of::<PyTuple>() || obj.is_instance_of::<PyList>() {
        obj.try_iter()?
            .map(|item| item?.extract::<T>())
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

/// The result dataclass `out` of the ctypes layer with the given values.
fn result<'py, T: Scalar + IntoPyObject<'py>, const N: usize>(
    py: Python<'py>,
    out: &str,
    values: [T; N],
) -> PyResult<Py<PyAny>> {
    let types = py
        .import("pyrmathplatesshells._functions")?
        .getattr("TYPES")?;
    let args = PyTuple::new(py, values)?;
    Ok(types.get_item(out)?.call1(args)?.unbind())
}

/// Reads one Python argument of a kind; an argument with no kind is a scalar.
macro_rules! read {
    ([annular], $t:ty, $v:ident) => {
        vector::<i32, 2>($v, "edges")?
    };
    ([levy], $t:ty, $v:ident) => {
        vector::<i32, 2>($v, "edges")?
    };
    ([plate], $t:ty, $v:ident) => {
        [
            $v.getattr("e")?.extract::<$t>()?,
            $v.getattr("h")?.extract::<$t>()?,
            $v.getattr("nu")?.extract::<$t>()?,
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
        $v.extract::<$t>()?
    };
}

/// Turns one read argument into its core argument, in argument order as the C library does.
macro_rules! core_of {
    ([annular], $v:ident) => {
        $v.map(|code| match code {
            0 => Ok(ricemath_plates_shells::annular_edges::AnnularEdge::SimplySupported),
            1 => Ok(ricemath_plates_shells::annular_edges::AnnularEdge::Clamped),
            2 => Ok(ricemath_plates_shells::annular_edges::AnnularEdge::Guided),
            3 => Ok(ricemath_plates_shells::annular_edges::AnnularEdge::Free),
            _ => Err(Error::InvalidInput {
                name: "edges",
                reason: "must be 0, 1, 2 or 3",
            }),
        })
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| Error::InvalidInput {
            name: "edges",
            reason: "expected two edges",
        })?
    };
    ([levy], $v:ident) => {
        $v.map(|code| match code {
            0 => Ok(ricemath_plates_shells::levy_edges::LevyEdge::SimplySupported),
            1 => Ok(ricemath_plates_shells::levy_edges::LevyEdge::Clamped),
            2 => Ok(ricemath_plates_shells::levy_edges::LevyEdge::Free),
            _ => Err(Error::InvalidInput {
                name: "edges",
                reason: "must be 0, 1 or 2",
            }),
        })
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| Error::InvalidInput {
            name: "edges",
            reason: "expected two edges",
        })?
    };
    ([plate], $v:ident) => {
        &{
            let [e, h, nu] = $v;
            Plate::new(e, h, nu)?
        }
    };
    // The core edge of a C edge code (`Take for i32` of the C library).
    ([edge], $v:ident) => {
        match $v {
            0 => Edge::SimplySupported,
            1 => Edge::Clamped,
            _ => {
                return Err(Error::InvalidInput {
                    name: "edge",
                    reason: "must be 0 or 1",
                })
            }
        }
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

macro_rules! compute {
    (annular_uniform_edges, $($arg:expr),*) => { ricemath_plates_shells::annular_edges::annular_uniform_edges($($arg),*) };
    (annular_ring, $($arg:expr),*) => { ricemath_plates_shells::annular_edges::annular_ring($($arg),*) };
    (levy_edges_uniform, $($arg:expr),*) => { ricemath_plates_shells::levy_edges::levy_edges_uniform($($arg),*) };
    (levy_edges_hydrostatic, $($arg:expr),*) => { ricemath_plates_shells::levy_edges::levy_edges_hydrostatic($($arg),*) };
    (levy_edges_point, $($arg:expr),*) => { ricemath_plates_shells::levy_edges::levy_edges_point($($arg),*) };
    (circular_offcentre, $($arg:expr),*) => { ricemath_plates_shells::circular_offcentre::circular_offcentre($($arg),*) };
    ($name:ident, $($arg:expr),*) => { ricemath_plates_shells::$name($($arg),*) };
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
                compute!($core, $($p),*)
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

// Grouped by core module: circular, annular, circular_load, cylinder_edge, dome, levy, ...
functions! {
    annular_uniform_edges, annular_uniform_edges_f32, "out5", (plate: plate, edges: annular, a, b, q, r);
    annular_ring, annular_ring_f32, "out5", (plate: plate, edges: annular, a, b, p, c, r);
    circular_offcentre, circular_offcentre_f32, "outo", (plate: plate, edge: edge, a, p, c, at: pair, terms: count);
    levy_edges_uniform, levy_edges_uniform_f32, "outm", (plate: plate, edges: levy, size: pair, q, at: pair, terms: count);
    levy_edges_hydrostatic, levy_edges_hydrostatic_f32, "outm", (plate: plate, edges: levy, size: pair, q: pair, at: pair, terms: count);
    levy_edges_point, levy_edges_point_f32, "outm", (plate: plate, edges: levy, size: pair, p, load_at: pair, at: pair, terms: count);
    circular_uniform, circular_uniform_f32, "out5", (plate: plate, edge: edge, a, q, r);
    annular_uniform, annular_uniform_f32, "out5", (plate: plate, edge: edge, a, b, q, r);
    annular_inner_load, annular_inner_load_f32, "out5", (plate: plate, edge: edge, a, b, p, r);
    circular_point, circular_point_f32, "out5", (plate: plate, edge: edge, a, p, r);
    circular_patch, circular_patch_f32, "out5", (plate: plate, edge: edge, a, q, c, r);
    cylinder_edge, cylinder_edge_f32, "out4", (plate: plate, radius, loads: pair, x);
    spherical_dome_weight, spherical_dome_weight_f32, "out2", (g, radius, phi);
    spherical_dome_snow, spherical_dome_snow_f32, "out2", (s, radius, phi);
    conical_roof_weight, conical_roof_weight_f32, "out2", (g, alpha, s);
    levy_simply_supported, levy_simply_supported_f32, "outm",
        (plate: plate, size: pair, q, at: pair, terms: count);
    levy_clamped, levy_clamped_f32, "outm", (plate: plate, size: pair, q, at: pair, terms: count);
    sphere_pressure, sphere_pressure_f32, "out2", (p, radius);
    cylinder_pressure, cylinder_pressure_f32, "out2", (p, radius);
    cone_pressure, cone_pressure_f32, "out2", (p, alpha, r0);
    ellipsoid_pressure, ellipsoid_pressure_f32, "out2", (p, a, b, phi);
    torus_pressure, torus_pressure_f32, "out2", (p, a, r0, phi);
    navier_uniform, navier_uniform_f32, "outm", (plate: plate, size: pair, q, at: pair, terms: count);
    navier_patch, navier_patch_f32, "outm",
        (plate: plate, size: pair, q, patch: quad, at: pair, terms: count);
    navier_point, navier_point_f32, "outm",
        (plate: plate, size: pair, p, load: pair, at: pair, terms: count);
}
