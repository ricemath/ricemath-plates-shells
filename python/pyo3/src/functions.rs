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
use ricemath_plates_shells::{
    Edge, Error, Plate, annular_inner_load, annular_uniform, circular_patch, circular_point,
    circular_uniform, cone_pressure, conical_roof_weight, cylinder_edge, cylinder_pressure,
    ellipsoid_pressure, levy_clamped, levy_simply_supported, navier_patch, navier_point,
    navier_uniform, sphere_pressure, spherical_dome_snow, spherical_dome_weight, torus_pressure,
};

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

/// Reads one Python argument of a kind.
macro_rules! read {
    (plate, $t:ty, $v:ident) => {
        [
            <$t>::from_any(&$v.getattr("e")?)?,
            <$t>::from_any(&$v.getattr("h")?)?,
            <$t>::from_any(&$v.getattr("nu")?)?,
        ]
    };
    (edge, $t:ty, $v:ident) => {
        $v.extract::<i32>()?
    };
    (scalar, $t:ty, $v:ident) => {
        <$t>::from_any($v)?
    };
    (pair, $t:ty, $v:ident) => {
        vector::<$t, 2>($v, stringify!($v))?
    };
    (quad, $t:ty, $v:ident) => {
        vector::<$t, 4>($v, stringify!($v))?
    };
    (count, $t:ty, $v:ident) => {
        $v.extract::<u32>()?
    };
}

/// Turns one read argument into its core value, in argument order as the C library does.
macro_rules! core_of {
    (plate, $v:ident) => {{
        let [e, h, nu] = $v;
        Plate::new(e, h, nu)?
    }};
    (edge, $v:ident) => {
        edge_of($v)?
    };
    ($k:ident, $v:ident) => {
        $v
    };
}

/// The core error names of one argument (`names!` of the C library).
macro_rules! names {
    (plate, $p:ident) => {
        &["e", "h", "nu"]
    };
    (pair, loads) => {
        &["m0", "q0"]
    };
    ($k:ident, $p:ident) => {
        &[stringify!($p)]
    };
}

/// Defines the `f64` and the `f32` form of one function.
macro_rules! export {
    ($name:ident = $py:literal, $name32:ident, $out:literal, ($($p:ident : $k:ident),*), $body:expr) => {
        export!(@one $name ($py), f64, $out, ($($p : $k),*), $body);
        export!(@one $name32 (), f32, $out, ($($p : $k),*), $body);
    };
    (@one $name:ident ($($py:literal)?), $t:ty, $out:literal, ($($p:ident : $k:ident),*), $body:expr) => {
        #[doc = concat!("A pyo3 form (", stringify!($t), "); consistent units and radians.")]
        #[pyfunction]
        #[pyo3($(name = $py,)? signature = ($($p),*))]
        fn $name(py: Python<'_>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            let params: &[&[&str]] = &[$(names!($k, $p)),*];
            $(let $p = read!($k, $t, $p);)*
            let computed = py.detach(move || -> Result<_, Error> {
                $(let $p = core_of!($k, $p);)*
                ($body)($($p),*)
            });
            match computed {
                Ok(values) => result::<$t, _>(py, $out, values),
                Err(error) => Err(to_pyerr(py, &error, params)?),
            }
        }
    };
}

// Module `circular`.
export!(circular_uniform_py = "circular_uniform", circular_uniform_f32, "out5",
    (plate: plate, edge: edge, a: scalar, q: scalar, r: scalar),
    |plate, edge, a, q, r| circular_uniform(&plate, edge, a, q, r));
// Module `annular`.
export!(annular_uniform_py = "annular_uniform", annular_uniform_f32, "out5",
    (plate: plate, edge: edge, a: scalar, b: scalar, q: scalar, r: scalar),
    |plate, edge, a, b, q, r| annular_uniform(&plate, edge, a, b, q, r));
export!(annular_inner_load_py = "annular_inner_load", annular_inner_load_f32, "out5",
    (plate: plate, edge: edge, a: scalar, b: scalar, p: scalar, r: scalar),
    |plate, edge, a, b, p, r| annular_inner_load(&plate, edge, a, b, p, r));
// Module `circular_load`.
export!(circular_point_py = "circular_point", circular_point_f32, "out5",
    (plate: plate, edge: edge, a: scalar, p: scalar, r: scalar),
    |plate, edge, a, p, r| circular_point(&plate, edge, a, p, r));
export!(circular_patch_py = "circular_patch", circular_patch_f32, "out5",
    (plate: plate, edge: edge, a: scalar, q: scalar, c: scalar, r: scalar),
    |plate, edge, a, q, c, r| circular_patch(&plate, edge, a, q, c, r));
// Module `cylinder_edge`.
export!(cylinder_edge_py = "cylinder_edge", cylinder_edge_f32, "out4",
    (plate: plate, radius: scalar, loads: pair, x: scalar),
    |plate, radius, loads, x| cylinder_edge(&plate, radius, loads, x));
// Module `dome`.
export!(spherical_dome_weight_py = "spherical_dome_weight", spherical_dome_weight_f32, "out2",
    (g: scalar, radius: scalar, phi: scalar), spherical_dome_weight);
export!(spherical_dome_snow_py = "spherical_dome_snow", spherical_dome_snow_f32, "out2",
    (s: scalar, radius: scalar, phi: scalar), spherical_dome_snow);
export!(conical_roof_weight_py = "conical_roof_weight", conical_roof_weight_f32, "out2",
    (g: scalar, alpha: scalar, s: scalar), conical_roof_weight);
// Module `levy`.
export!(levy_simply_supported_py = "levy_simply_supported", levy_simply_supported_f32, "outm",
    (plate: plate, size: pair, q: scalar, at: pair, terms: count),
    |plate, size, q, at, terms| levy_simply_supported(&plate, size, q, at, terms));
export!(levy_clamped_py = "levy_clamped", levy_clamped_f32, "outm",
    (plate: plate, size: pair, q: scalar, at: pair, terms: count),
    |plate, size, q, at, terms| levy_clamped(&plate, size, q, at, terms));
// Module `membrane`.
export!(sphere_pressure_py = "sphere_pressure", sphere_pressure_f32, "out2", (p: scalar, radius: scalar), sphere_pressure);
export!(cylinder_pressure_py = "cylinder_pressure", cylinder_pressure_f32, "out2",
    (p: scalar, radius: scalar), cylinder_pressure);
export!(cone_pressure_py = "cone_pressure", cone_pressure_f32, "out2",
    (p: scalar, alpha: scalar, r0: scalar), cone_pressure);
export!(ellipsoid_pressure_py = "ellipsoid_pressure", ellipsoid_pressure_f32, "out2",
    (p: scalar, a: scalar, b: scalar, phi: scalar), ellipsoid_pressure);
export!(torus_pressure_py = "torus_pressure", torus_pressure_f32, "out2",
    (p: scalar, a: scalar, r0: scalar, phi: scalar), torus_pressure);
// Module `navier`.
export!(navier_uniform_py = "navier_uniform", navier_uniform_f32, "outm",
    (plate: plate, size: pair, q: scalar, at: pair, terms: count),
    |plate, size, q, at, terms| navier_uniform(&plate, size, q, at, terms));
export!(navier_patch_py = "navier_patch", navier_patch_f32, "outm",
    (plate: plate, size: pair, q: scalar, patch: quad, at: pair, terms: count),
    |plate, size, q, patch, at, terms| navier_patch(&plate, size, q, patch, at, terms));
export!(navier_point_py = "navier_point", navier_point_f32, "outm",
    (plate: plate, size: pair, p: scalar, load: pair, at: pair, terms: count),
    |plate, size, p, load, at, terms| navier_point(&plate, size, p, load, at, terms));

/// Adds the `f64` form under `name` and the `f32` form under `name_f32`.
macro_rules! register {
    ($m:ident; $($name:literal => $f64:ident, $f32:ident;)*) => {
        $(
            $m.add_function(wrap_pyfunction!($f64, $m)?)?;
            $m.add_function(wrap_pyfunction!($f32, $m)?)?;
        )*
    };
}

/// Adds every function to the module, grouped by core module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(m;
        "circular_uniform" => circular_uniform_py, circular_uniform_f32;
        "annular_uniform" => annular_uniform_py, annular_uniform_f32;
        "annular_inner_load" => annular_inner_load_py, annular_inner_load_f32;
        "circular_point" => circular_point_py, circular_point_f32;
        "circular_patch" => circular_patch_py, circular_patch_f32;
        "cylinder_edge" => cylinder_edge_py, cylinder_edge_f32;
        "spherical_dome_weight" => spherical_dome_weight_py, spherical_dome_weight_f32;
        "spherical_dome_snow" => spherical_dome_snow_py, spherical_dome_snow_f32;
        "conical_roof_weight" => conical_roof_weight_py, conical_roof_weight_f32;
        "levy_simply_supported" => levy_simply_supported_py, levy_simply_supported_f32;
        "levy_clamped" => levy_clamped_py, levy_clamped_f32;
        "sphere_pressure" => sphere_pressure_py, sphere_pressure_f32;
        "cylinder_pressure" => cylinder_pressure_py, cylinder_pressure_f32;
        "cone_pressure" => cone_pressure_py, cone_pressure_f32;
        "ellipsoid_pressure" => ellipsoid_pressure_py, ellipsoid_pressure_f32;
        "torus_pressure" => torus_pressure_py, torus_pressure_f32;
        "navier_uniform" => navier_uniform_py, navier_uniform_f32;
        "navier_patch" => navier_patch_py, navier_patch_f32;
        "navier_point" => navier_point_py, navier_point_f32;
    );
    Ok(())
}
