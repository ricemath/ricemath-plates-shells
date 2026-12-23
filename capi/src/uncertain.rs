//! The `_u` and `_propagate` C functions: numbers with an uncertainty. The plain functions are
//! in `lib.rs` and do not change. `note` is 0, or `kind + 256 * (input position + 1)`.
use super::{
    Fault, Float, RmPlatesshellsErrorDetail, Take, code_at, fault_of, finish, null_fault, run,
};
use core::ffi::c_char;
use ricemath_plates_shells::annular::{
    annular_inner_load_propagate, annular_inner_load_u, annular_uniform_propagate,
    annular_uniform_u,
};
use ricemath_plates_shells::circular::{circular_uniform_propagate, circular_uniform_u};
use ricemath_plates_shells::circular_load::{
    circular_patch_propagate, circular_patch_u, circular_point_propagate, circular_point_u,
};
use ricemath_plates_shells::dome::{
    conical_roof_weight_propagate, conical_roof_weight_u, spherical_dome_snow_propagate,
    spherical_dome_snow_u, spherical_dome_weight_propagate, spherical_dome_weight_u,
};
use ricemath_plates_shells::membrane::{
    cone_pressure_propagate, cone_pressure_u, cylinder_pressure_propagate, cylinder_pressure_u,
    ellipsoid_pressure_propagate, ellipsoid_pressure_u, sphere_pressure_propagate,
    sphere_pressure_u, torus_pressure_propagate, torus_pressure_u,
};
use ricemath_plates_shells::uncertain::{
    Circular, Field, Fields, Measured, Membrane, UncertainError,
};
use ricemath_plates_shells::{Edge, Plate};

/// Kind: a `std_dev` is negative, infinite or NaN.
pub const RM_PLATESSHELLS_BAD_STD_DEV: i32 = 5;
/// Kind: the correlation matrix is not valid.
pub const RM_PLATESSHELLS_BAD_CORRELATION: i32 = 6;
/// Kind: no output is available.
pub const RM_PLATESSHELLS_UNAVAILABLE: i32 = 7;
/// Note kind: an input is near a limit; the result is valid.
pub const RM_PLATESSHELLS_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable; value and `std_dev` are NaN.
pub const RM_PLATESSHELLS_NOTE_UNAVAILABLE: i32 = 2;

/// A measured input: the layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
}
/// A measured output: the layout is frozen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
    /// 0, or `kind + 256 * (input position + 1)`.
    pub note: i32,
}
/// A plate with measured `e`, `h` and `nu`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPlatesshellsMeasuredPlate<T> {
    /// Young modulus.
    pub e: RmMeasured<T>,
    /// Thickness.
    pub h: RmMeasured<T>,
    /// Poisson ratio.
    pub nu: RmMeasured<T>,
}
/// The two membrane results with an uncertainty.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPlatesshellsUncertain2<T> {
    /// Meridian force.
    pub n_meridian: RmMeasuredOut<T>,
    /// Hoop force.
    pub n_hoop: RmMeasuredOut<T>,
}
/// The five plate results with an uncertainty.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPlatesshellsUncertain5<T> {
    /// Deflection.
    pub w: RmMeasuredOut<T>,
    /// Slope.
    pub slope: RmMeasuredOut<T>,
    /// Radial moment.
    pub mr: RmMeasuredOut<T>,
    /// Tangential moment.
    pub mt: RmMeasuredOut<T>,
    /// Shear.
    pub shear: RmMeasuredOut<T>,
}

type Params<'a> = &'a [&'a [&'static str]];

fn position(params: Params<'_>, input: &str) -> Option<usize> {
    params.iter().position(|p| p.contains(&input))
}
fn bad_std(params: Params<'_>, input: &'static str) -> Fault {
    Fault {
        code: code_at(RM_PLATESSHELLS_BAD_STD_DEV, position(params, input)),
        field: input,
        reason: "std_dev is negative, infinite or NaN",
    }
}
fn ufault(e: &UncertainError, params: Params<'_>) -> Fault {
    match e {
        UncertainError::Plain(p) => fault_of(p, params),
        UncertainError::BadStdDev { input } => bad_std(params, input),
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_PLATESSHELLS_BAD_CORRELATION,
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_PLATESSHELLS_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        _ => Fault {
            code: super::RM_PLATESSHELLS_UNKNOWN_ERROR,
            field: "",
            reason: "the library does not know this error",
        },
    }
}
fn measured<T: Float>(
    m: RmMeasured<T>,
    name: &'static str,
    params: Params<'_>,
) -> Result<Measured<T>, Fault> {
    Measured::new(m.value, m.std_dev).map_err(|_| bad_std(params, name))
}

/// Reads one measured input into the core value.
trait TakeU {
    type Core;
    fn take_u(self, name: &'static str, params: Params<'_>) -> Result<Self::Core, Fault>;
}
impl<T: Float> TakeU for RmMeasured<T> {
    type Core = Measured<T>;
    fn take_u(self, name: &'static str, params: Params<'_>) -> Result<Measured<T>, Fault> {
        measured(self, name, params)
    }
}
impl TakeU for i32 {
    type Core = Edge;
    fn take_u(self, _: &'static str, params: Params<'_>) -> Result<Edge, Fault> {
        Take::take(self).map_err(|e| fault_of(&e, params))
    }
}
impl<T: Float> TakeU for *const RmPlatesshellsMeasuredPlate<T> {
    type Core = ricemath_plates_shells::uncertain::MeasuredPlate<T>;
    fn take_u(self, _: &'static str, params: Params<'_>) -> Result<Self::Core, Fault> {
        // SAFETY: the export checked that the pointer is not null; the caller guarantees one
        // readable plate.
        let p = unsafe { self.read() };
        let (e, h, nu) = (
            measured(p.e, "e", params)?,
            measured(p.h, "h", params)?,
            measured(p.nu, "nu", params)?,
        );
        Plate::new_u(e, h, nu).map_err(|e| ufault(&e, params))
    }
}

fn out_of<T: Float>(f: Field<T>, params: Params<'_>) -> RmMeasuredOut<T> {
    match f {
        Ok(u) => RmMeasuredOut {
            value: u.value,
            std_dev: u.std_dev,
            note: u.warning.map_or(0, |w| {
                code_at(RM_PLATESSHELLS_NOTE_NEAR_LIMIT, position(params, w.input))
            }),
        },
        Err(_) => RmMeasuredOut {
            value: T::NAN,
            std_dev: T::NAN,
            note: RM_PLATESSHELLS_NOTE_UNAVAILABLE,
        },
    }
}
/// Converts a core result into the C result struct.
trait ToOut {
    type Out;
    fn to_out(self, params: Params<'_>) -> Self::Out;
}
impl<T: Float> ToOut for Membrane<T> {
    type Out = RmPlatesshellsUncertain2<T>;
    fn to_out(self, params: Params<'_>) -> Self::Out {
        RmPlatesshellsUncertain2 {
            n_meridian: out_of(self.n_meridian, params),
            n_hoop: out_of(self.n_hoop, params),
        }
    }
}
impl<T: Float> ToOut for Circular<T> {
    type Out = RmPlatesshellsUncertain5<T>;
    fn to_out(self, params: Params<'_>) -> Self::Out {
        RmPlatesshellsUncertain5 {
            w: out_of(self.w, params),
            slope: out_of(self.slope, params),
            mr: out_of(self.mr, params),
            mt: out_of(self.mt, params),
            shear: out_of(self.qr, params),
        }
    }
}

#[rustfmt::skip]
macro_rules! uabi {
    (plate, $t:ty) => { *const RmPlatesshellsMeasuredPlate<$t> };
    (edge, $t:ty) => { i32 };
    (scalar, $t:ty) => { RmMeasured<$t> };
    (out2, $t:ty) => { *mut RmPlatesshellsUncertain2<$t> };
    (out5, $t:ty) => { *mut RmPlatesshellsUncertain5<$t> };
}
#[rustfmt::skip]
macro_rules! unull {
    (plate, $v:expr) => { $v.is_null() };
    (out2, $v:expr) => { $v.is_null() };
    (out5, $v:expr) => { $v.is_null() };
    ($k:ident, $v:expr) => { false };
}
#[rustfmt::skip]
macro_rules! unames {
    (plate, $p:ident) => { &["e", "h", "nu"] };
    (edge, $p:ident) => { &["edge"] };
    (scalar, $p:ident) => { &[stringify!($p)] };
    (out2, $p:ident) => { &[] };
    (out5, $p:ident) => { &[] };
}
macro_rules! export_u {
    ($doc:literal, $n64:ident, $n32:ident, ($($p:ident : $k:ident),*; $o:ident : $ok:ident), $body:expr) => {
        export_u!(@one $doc, $n64, f64, ($($p : $k),*; $o : $ok), $body);
        export_u!(@one $doc, $n32, f32, ($($p : $k),*; $o : $ok), $body);
    };
    (@one $doc:literal, $name:ident, $t:ty, ($($p:ident : $k:ident),*; $o:ident : $ok:ident), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each pointer is null or valid for its use: an input for one read, an output for one
        /// write. `detail` is null or valid for one write. An error writes nothing to the output.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($p: uabi!($k, $t),)*
            $o: uabi!($ok, $t),
            detail: *mut RmPlatesshellsErrorDetail,
        ) -> i32 {
            let params: Params<'_> = &[$(unames!($k, $p),)* unames!($ok, $o)];
            let result = (|| -> Result<(), Fault> {
                let position = 0_usize;
                $(
                    if unull!($k, $p) {
                        return Err(null_fault(position, stringify!($p)));
                    }
                    let position = position + 1;
                )*
                if unull!($ok, $o) {
                    return Err(null_fault(position, stringify!($o)));
                }
                $(let $p = TakeU::take_u($p, stringify!($p), params)?;)*
                let r = run(|| ($body)($($p),*).map_err(|e| ufault(&e, params)))?;
                // SAFETY: the null check above passed, so `$o` is valid for one write.
                unsafe { $o.write(ToOut::to_out(r, params)) };
                Ok(())
            })();
            // SAFETY: `detail` is null or valid for one write by the contract of this function.
            unsafe { finish(result, detail) }
        }
    };
}

export_u!("Uncertain `circular_uniform`: measured plate and inputs.",
    rm_platesshells_circular_uniform_u, rm_platesshells_circular_uniform_f32_u,
    (plate: plate, edge: edge, a: scalar, q: scalar, r: scalar; out: out5),
    |plate, edge, a, q, r| circular_uniform_u(&plate, edge, a, q, r));
export_u!("Uncertain `annular_uniform`.",
    rm_platesshells_annular_uniform_u, rm_platesshells_annular_uniform_f32_u,
    (plate: plate, edge: edge, a: scalar, b: scalar, q: scalar, r: scalar; out: out5),
    |plate, edge, a, b, q, r| annular_uniform_u(&plate, edge, a, b, q, r));
export_u!("Uncertain `annular_inner_load`.",
    rm_platesshells_annular_inner_load_u, rm_platesshells_annular_inner_load_f32_u,
    (plate: plate, edge: edge, a: scalar, b: scalar, p: scalar, r: scalar; out: out5),
    |plate, edge, a, b, p, r| annular_inner_load_u(&plate, edge, a, b, p, r));
export_u!("Uncertain `circular_point`.",
    rm_platesshells_circular_point_u, rm_platesshells_circular_point_f32_u,
    (plate: plate, edge: edge, a: scalar, p: scalar, r: scalar; out: out5),
    |plate, edge, a, p, r| circular_point_u(&plate, edge, a, p, r));
export_u!("Uncertain `circular_patch`.",
    rm_platesshells_circular_patch_u, rm_platesshells_circular_patch_f32_u,
    (plate: plate, edge: edge, a: scalar, q: scalar, c: scalar, r: scalar; out: out5),
    |plate, edge, a, q, c, r| circular_patch_u(&plate, edge, a, q, c, r));
export_u!("Uncertain `spherical_dome_weight`.",
    rm_platesshells_spherical_dome_weight_u, rm_platesshells_spherical_dome_weight_f32_u,
    (g: scalar, radius: scalar, phi: scalar; out: out2), spherical_dome_weight_u);
export_u!("Uncertain `spherical_dome_snow`.",
    rm_platesshells_spherical_dome_snow_u, rm_platesshells_spherical_dome_snow_f32_u,
    (s: scalar, radius: scalar, phi: scalar; out: out2), spherical_dome_snow_u);
export_u!("Uncertain `conical_roof_weight`.",
    rm_platesshells_conical_roof_weight_u, rm_platesshells_conical_roof_weight_f32_u,
    (g: scalar, alpha: scalar, s: scalar; out: out2), conical_roof_weight_u);
export_u!("Uncertain `sphere_pressure`.",
    rm_platesshells_sphere_pressure_u, rm_platesshells_sphere_pressure_f32_u,
    (p: scalar, radius: scalar; out: out2), sphere_pressure_u);
export_u!("Uncertain `cylinder_pressure`.",
    rm_platesshells_cylinder_pressure_u, rm_platesshells_cylinder_pressure_f32_u,
    (p: scalar, radius: scalar; out: out2), cylinder_pressure_u);
export_u!("Uncertain `cone_pressure`.",
    rm_platesshells_cone_pressure_u, rm_platesshells_cone_pressure_f32_u,
    (p: scalar, alpha: scalar, r0: scalar; out: out2), cone_pressure_u);
export_u!("Uncertain `ellipsoid_pressure`.",
    rm_platesshells_ellipsoid_pressure_u, rm_platesshells_ellipsoid_pressure_f32_u,
    (p: scalar, a: scalar, b: scalar, phi: scalar; out: out2), ellipsoid_pressure_u);
export_u!("Uncertain `torus_pressure`.",
    rm_platesshells_torus_pressure_u, rm_platesshells_torus_pressure_f32_u,
    (p: scalar, a: scalar, r0: scalar, phi: scalar; out: out2), torus_pressure_u);

/// The array form for `N` inputs and `M` outputs; `base` is the number of leading arguments.
///
/// # Safety
/// Pointers are null or valid as the exported functions document.
unsafe fn propagate_c<const N: usize, const M: usize>(
    names: Params<'_>,
    base: usize,
    arrays: [*const f64; 3],
    outs: (*mut f64, *mut f64, *mut i32, *mut f64),
    detail: *mut RmPlatesshellsErrorDetail,
    call: impl FnOnce(
        [f64; N],
        [f64; N],
        Option<[[f64; N]; N]>,
    ) -> Result<Fields<f64, N, M>, UncertainError>,
) -> i32 {
    let [value, std_dev, corr] = arrays;
    let (out_value, out_std_dev, out_note, out_grad) = outs;
    let result = (|| -> Result<(), Fault> {
        let required = [
            (value.is_null(), "value"),
            (std_dev.is_null(), "std_dev"),
            (out_value.is_null(), "out_value"),
            (out_std_dev.is_null(), "out_std_dev"),
            (out_note.is_null(), "out_note"),
        ];
        for (k, (is_null, name)) in required.iter().enumerate() {
            if *is_null {
                return Err(null_fault(base + k, name));
            }
        }
        // SAFETY: not null; the caller guarantees `N` readable values.
        let v: [f64; N] = core::array::from_fn(|i| unsafe { value.wrapping_add(i).read() });
        // SAFETY: not null; the caller guarantees `N` readable values.
        let s: [f64; N] = core::array::from_fn(|i| unsafe { std_dev.wrapping_add(i).read() });
        for (x, n) in s.iter().zip(names) {
            if !x.is_finite() || *x < 0.0 {
                return Err(bad_std(names, n.first().copied().unwrap_or("")));
            }
        }
        let c = if corr.is_null() {
            None
        } else {
            // SAFETY: not null; the caller guarantees `N * N` readable values, row-major.
            Some(core::array::from_fn(|i| {
                core::array::from_fn(|j| {
                    // SAFETY: not null; `i * N + j` is below `N * N`, which the caller guarantees readable.
                    unsafe { corr.wrapping_add(i * N + j).read() }
                })
            }))
        };
        let f = run(|| call(v, s, c).map_err(|e| ufault(&e, names)))?;
        for (k, field) in f.fields.iter().enumerate() {
            let (val, sd, note, grad) = match field {
                Ok(p) => (
                    p.output.value,
                    p.output.std_dev,
                    p.output.warning.map_or(0, |w| {
                        code_at(RM_PLATESSHELLS_NOTE_NEAR_LIMIT, position(names, w.input))
                    }),
                    p.gradient,
                ),
                Err(_) => (
                    f64::NAN,
                    f64::NAN,
                    RM_PLATESSHELLS_NOTE_UNAVAILABLE,
                    [f64::NAN; N],
                ),
            };
            // SAFETY: the outputs are not null and the caller guarantees `M` writable values.
            unsafe { out_value.wrapping_add(k).write(val) };
            // SAFETY: as above.
            unsafe { out_std_dev.wrapping_add(k).write(sd) };
            // SAFETY: as above.
            unsafe { out_note.wrapping_add(k).write(note) };
            if !out_grad.is_null() {
                for (j, g) in grad.iter().enumerate() {
                    // SAFETY: not null; the caller guarantees `M * N` writable values.
                    unsafe { out_grad.wrapping_add(k * N + j).write(*g) };
                }
            }
        }
        Ok(())
    })();
    // SAFETY: `detail` is null or valid for one write by the contract of the callers.
    unsafe { finish(result, detail) }
}

macro_rules! export_p {
    ($doc:literal, $name:ident, $n:literal, $m:literal, [$($in:literal),*], plate $f:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `value` and `std_dev` hold the real inputs in the plain order (plate `e`, `h`, `nu`
        /// first); `corr` is null or n x n row-major; outputs hold the outputs of the plain
        /// function; `out_grad` is null or outputs x inputs. `detail` is null or valid.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            edge: i32, value: *const f64, std_dev: *const f64, corr: *const f64,
            out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32, out_grad: *mut f64,
            detail: *mut RmPlatesshellsErrorDetail,
        ) -> i32 {
            let names: Params<'_> = &[$(&[$in]),*];
            let edge = match Take::take(edge) {
                Ok(e) => e,
                // SAFETY: `detail` is null or valid for one write.
                Err(e) => return unsafe { finish(Err(fault_of(&e, &[&["edge"]])), detail) },
            };
            // SAFETY: the pointer contract is documented above.
            unsafe {
                propagate_c::<$n, $m>(names, 1, [value, std_dev, corr],
                    (out_value, out_std_dev, out_note, out_grad), detail,
                    |v, s, c| $f(edge, v, s, c))
            }
        }
    };
    ($doc:literal, $name:ident, $n:literal, $m:literal, [$($in:literal),*], $f:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `value` and `std_dev` hold the real inputs in the plain order; `corr` is null or
        /// n x n row-major; outputs hold the outputs of the plain function; `out_grad` is null
        /// or outputs x inputs. `detail` is null or valid for one write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const f64, std_dev: *const f64, corr: *const f64,
            out_value: *mut f64, out_std_dev: *mut f64, out_note: *mut i32, out_grad: *mut f64,
            detail: *mut RmPlatesshellsErrorDetail,
        ) -> i32 {
            let names: Params<'_> = &[$(&[$in]),*];
            // SAFETY: the pointer contract is documented above.
            unsafe {
                propagate_c::<$n, $m>(names, 0, [value, std_dev, corr],
                    (out_value, out_std_dev, out_note, out_grad), detail, $f)
            }
        }
    };
}
export_p!("Propagation form of `circular_uniform`.", rm_platesshells_circular_uniform_propagate, 6, 5,
    ["e", "h", "nu", "a", "q", "r"], plate circular_uniform_propagate);
export_p!("Propagation form of `annular_uniform`.", rm_platesshells_annular_uniform_propagate, 7, 5,
    ["e", "h", "nu", "a", "b", "q", "r"], plate annular_uniform_propagate);
export_p!("Propagation form of `annular_inner_load`.", rm_platesshells_annular_inner_load_propagate, 7, 5,
    ["e", "h", "nu", "a", "b", "p", "r"], plate annular_inner_load_propagate);
export_p!("Propagation form of `circular_point`.", rm_platesshells_circular_point_propagate, 6, 5,
    ["e", "h", "nu", "a", "p", "r"], plate circular_point_propagate);
export_p!("Propagation form of `circular_patch`.", rm_platesshells_circular_patch_propagate, 7, 5,
    ["e", "h", "nu", "a", "q", "c", "r"], plate circular_patch_propagate);
export_p!(
    "Propagation form of `spherical_dome_weight`.",
    rm_platesshells_spherical_dome_weight_propagate,
    3,
    2,
    ["g", "radius", "phi"],
    spherical_dome_weight_propagate
);
export_p!(
    "Propagation form of `spherical_dome_snow`.",
    rm_platesshells_spherical_dome_snow_propagate,
    3,
    2,
    ["s", "radius", "phi"],
    spherical_dome_snow_propagate
);
export_p!(
    "Propagation form of `conical_roof_weight`.",
    rm_platesshells_conical_roof_weight_propagate,
    3,
    2,
    ["g", "alpha", "s"],
    conical_roof_weight_propagate
);
export_p!(
    "Propagation form of `sphere_pressure`.",
    rm_platesshells_sphere_pressure_propagate,
    2,
    2,
    ["p", "radius"],
    sphere_pressure_propagate
);
export_p!(
    "Propagation form of `cylinder_pressure`.",
    rm_platesshells_cylinder_pressure_propagate,
    2,
    2,
    ["p", "radius"],
    cylinder_pressure_propagate
);
export_p!(
    "Propagation form of `cone_pressure`.",
    rm_platesshells_cone_pressure_propagate,
    3,
    2,
    ["p", "alpha", "r0"],
    cone_pressure_propagate
);
export_p!(
    "Propagation form of `ellipsoid_pressure`.",
    rm_platesshells_ellipsoid_pressure_propagate,
    4,
    2,
    ["p", "a", "b", "phi"],
    ellipsoid_pressure_propagate
);
export_p!(
    "Propagation form of `torus_pressure`.",
    rm_platesshells_torus_pressure_propagate,
    4,
    2,
    ["p", "a", "r0", "phi"],
    torus_pressure_propagate
);

/// A static text for a note: 0 nothing to report, kind 1 `near_limit`, kind 2 unavailable.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_note_text(note: i32) -> *const c_char {
    let text: &'static [u8] = match note & 255 {
        0 => b"nothing to report\0",
        1 => b"near_limit: an input is within 2 standard deviations of a limit or seam; the result is valid\0",
        2 => b"unavailable: the output has no valid std_dev; value and std_dev are NaN\0",
        _ => b"unknown note\0",
    };
    text.as_ptr().cast()
}
