//! C library over `ricemath-plates-shells`: the return code is 0, or `kind + 256 * (position + 1)`;
//! the last argument may point to an error detail.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::levy_edges::{
    LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform,
};
use ricemath_plates_shells::{
    Edge, Error, Float, Plate, annular_inner_load, annular_uniform,
    circular_offcentre::circular_offcentre, circular_patch, circular_point, circular_uniform,
    cone_pressure, conical_roof_weight, cylinder_edge, cylinder_pressure, ellipsoid_pressure,
    levy_clamped, levy_simply_supported, navier_patch, navier_point, navier_uniform,
    sphere_pressure, spherical_dome_snow, spherical_dome_weight, torus_pressure,
};
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
#[rustfmt::skip]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! { loop { core::hint::spin_loop(); } }
#[rustfmt::skip]
mod consts {
    #[doc = "Kind: success."] pub const RM_PLATESSHELLS_OK: i32 = 0;
    #[doc = "Kind: the core refused an input (`Error::InvalidInput`)."] pub const RM_PLATESSHELLS_INVALID_INPUT: i32 = 1;
    #[doc = "Kind: a pointer argument is null."] pub const RM_PLATESSHELLS_NULL_POINTER: i32 = 2;
    #[doc = "Kind: the library had an internal error (a panic)."] pub const RM_PLATESSHELLS_PANIC: i32 = 3;
    #[doc = "Kind: an error the library does not know."] pub const RM_PLATESSHELLS_UNKNOWN_ERROR: i32 = 4;
    #[doc = "Detail bit: `expected` is set."] pub const RM_PLATESSHELLS_DETAIL_EXPECTED: u32 = 1;
    #[doc = "Detail bit: `found` is set."] pub const RM_PLATESSHELLS_DETAIL_FOUND: u32 = 2;
    #[doc = "Detail bit: `index` is set."] pub const RM_PLATESSHELLS_DETAIL_INDEX: u32 = 4;
    #[doc = "Detail bit: `expected_value` is set."] pub const RM_PLATESSHELLS_DETAIL_EXPECTED_VALUE: u32 = 8;
    #[doc = "Detail bit: `found_value` is set."] pub const RM_PLATESSHELLS_DETAIL_FOUND_VALUE: u32 = 16;
}
pub use consts::*;
mod number_forms;
mod number_forms_generated;
pub use number_forms::RmRatio;
pub use number_forms_generated::*;
mod convergence;
pub use convergence::*;
/// The error detail that the caller owns. A function writes the whole struct once.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsErrorDetail {
    #[doc = "The return code of the call."] pub code: i32,
    #[doc = "The `RM_PLATESSHELLS_DETAIL_*` bits of the number fields that are set."] pub set: u32,
    #[doc = "A count that the core expected."] pub expected: u64,
    #[doc = "A count that the core found."] pub found: u64,
    #[doc = "An index."] pub index: u64,
    #[doc = "A value that the core expected."] pub expected_value: f64,
    #[doc = "A value that the core found."] pub found_value: f64,
    #[doc = "The name of the faulty argument, 0 terminated."] pub field: [c_char; 32],
    #[doc = "A short text, 0 terminated."] pub reason: [c_char; 128],
}
/// A plate for the C functions: the Young modulus, the thickness and the Poisson ratio.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsPlate<T> {
    #[doc = "Young modulus."] pub e: T,
    #[doc = "Thickness."] pub h: T,
    #[doc = "Poisson ratio."] pub nu: T,
}
/// The five results of a solid round plate load.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsResult5<T> {
    #[doc = "Deflection."] pub w: T,
    #[doc = "Slope."] pub slope: T,
    #[doc = "Radial bending moment."] pub mr: T,
    #[doc = "Tangential bending moment."] pub mt: T,
    #[doc = "Shear force."] pub shear: T,
}
/// Deflection, slope, axial bending moment and shear of a cylindrical shell.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsResult4<T> {
    #[doc = "Deflection."] pub w: T,
    #[doc = "Slope."] pub slope: T,
    #[doc = "Axial bending moment."] pub mx: T,
    #[doc = "Axial shear force."] pub qx: T,
}
/// Deflection and the three moments of a round plate under an off-centre force.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsResultOffcentre<T> {
    #[doc = "Deflection."] pub w: T,
    #[doc = "Radial bending moment."] pub mr: T,
    #[doc = "Tangential bending moment."] pub mt: T,
    #[doc = "Twisting moment."] pub mrt: T,
}
/// Membrane forces per unit length, with tension positive.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsResult2<T> {
    #[doc = "Meridional membrane force."] pub n_meridian: T,
    #[doc = "Hoop membrane force."] pub n_hoop: T,
}
/// Deflection and the three bending moments of a rectangular plate at one point.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[rustfmt::skip]
pub struct RmPlatesshellsResultMoments<T> {
    #[doc = "Deflection."] pub w: T,
    #[doc = "Bending moment about the y axis."] pub mx: T,
    #[doc = "Bending moment about the x axis."] pub my: T,
    #[doc = "Twisting moment."] pub mxy: T,
}
#[rustfmt::skip]
macro_rules! result_from {
    ($result:ident, $n:literal, $($field:ident),+) => {
        impl<T> From<[T; $n]> for $result<T> {
            fn from([$($field),+]: [T; $n]) -> Self { Self { $($field),+ } }
        }
    };
}
result_from!(RmPlatesshellsResult5, 5, w, slope, mr, mt, shear);
result_from!(RmPlatesshellsResult4, 4, w, slope, mx, qx);
result_from!(RmPlatesshellsResultOffcentre, 4, w, mr, mt, mrt);
result_from!(RmPlatesshellsResult2, 2, n_meridian, n_hoop);
result_from!(RmPlatesshellsResultMoments, 4, w, mx, my, mxy);
/// A fault: the code and the texts of the detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub struct Fault { code: i32, field: &'static str, reason: &'static str }
#[rustfmt::skip]
const ZERO: RmPlatesshellsErrorDetail = RmPlatesshellsErrorDetail {
    code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0,
    field: [0; 32], reason: [0; 128],
};
#[rustfmt::skip]
fn code_at(kind: i32, position: Option<usize>) -> i32 {
    let at = position.and_then(|p| i32::try_from(p).ok()?.checked_add(1)?.checked_mul(256));
    at.and_then(|p| p.checked_add(kind)).unwrap_or(kind)
}
/// The code of an error: the kind, plus `256 * (position + 1)` when a parameter name matches.
/// `params[k]` holds the core error names of C parameter `k`.
#[must_use]
#[rustfmt::skip]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            code_at(RM_PLATESSHELLS_INVALID_INPUT, params.iter().position(|p| p.contains(name)))
        }
        _ => RM_PLATESSHELLS_UNKNOWN_ERROR,
    }
}
/// The fault of a core error.
#[must_use]
#[rustfmt::skip]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        _ => ("", "the library does not know this error"),
    };
    Fault { code: error_code(e, params), field, reason }
}
#[rustfmt::skip]
fn fill<const N: usize>(dst: &mut [c_char; N], text: &str) {
    let mut n = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(n) { n = n.saturating_sub(1); }
    for (d, s) in dst.iter_mut().zip(text.bytes().take(n)) { *d = c_char::from_ne_bytes([s]); }
}
impl Fault {
    /// The detail of this fault: texts cut at a character boundary to 31 and 127 bytes.
    #[must_use]
    #[rustfmt::skip]
    pub fn detail(&self) -> RmPlatesshellsErrorDetail {
        let mut d = RmPlatesshellsErrorDetail { code: self.code, ..ZERO };
        fill(&mut d.field, self.field);
        fill(&mut d.reason, self.reason);
        d
    }
}
#[rustfmt::skip]
fn null_fault(position: usize, field: &'static str) -> Fault {
    Fault { code: code_at(RM_PLATESSHELLS_NULL_POINTER, Some(position)), field, reason: "the pointer is null" }
}
/// Runs the core call; with `std` a panic gives the panic fault.
#[rustfmt::skip]
fn run<R>(f: impl FnOnce() -> Result<R, Fault>) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    {
        let reason = "the library had an internal error";
        let panic = Fault { code: RM_PLATESSHELLS_PANIC, field: "", reason };
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(panic))
    }
    #[cfg(not(feature = "std"))]
    f()
}
/// Writes one output, once. Only the success path calls it.
///
/// # Safety
/// `out` is not null and valid for one write.
#[rustfmt::skip]
unsafe fn put<R, O: From<R>>(out: *mut O, value: R) {
    // SAFETY: valid for one write by the contract of this function.
    unsafe { out.write(O::from(value)) };
}
/// Reads one input into the core value.
#[rustfmt::skip]
trait Take { type Core; fn take(self) -> Result<Self::Core, Error>; }
#[rustfmt::skip]
macro_rules! take_scalar {
    ($($t:ty),*) => {$(impl Take for $t { type Core = $t; fn take(self) -> Result<$t, Error> { Ok(self) } })*};
}
take_scalar!(f64, f32, u32);
#[rustfmt::skip]
impl Take for i32 {
    type Core = Edge;
    fn take(self) -> Result<Edge, Error> {
        match self {
            0 => Ok(Edge::SimplySupported),
            1 => Ok(Edge::Clamped),
            _ => Err(Error::InvalidInput { name: "edge", reason: "must be 0 or 1" }),
        }
    }
}
impl<T: Float> Take for *const RmPlatesshellsPlate<T> {
    type Core = Plate<T>;
    fn take(self) -> Result<Plate<T>, Error> {
        // SAFETY: the caller of the exported function guarantees that a non-null pointer is valid
        // for one read; the macro checked that it is not null.
        let p = unsafe { self.read() };
        Plate::new(p.e, p.h, p.nu)
    }
}
impl<T: Float> Take for *const [T; 2] {
    type Core = [T; 2];
    fn take(self) -> Result<[T; 2], Error> {
        // SAFETY: the export checks null; the caller guarantees one readable array.
        Ok(unsafe { self.read() })
    }
}
impl<T: Float> Take for *const [T; 4] {
    type Core = [T; 4];
    fn take(self) -> Result<[T; 4], Error> {
        // SAFETY: the export checks null; the caller guarantees one readable array.
        Ok(unsafe { self.read() })
    }
}
// The edge pointer addresses two consecutive int32_t values.
impl Take for *const i32 {
    type Core = [i32; 2];
    fn take(self) -> Result<Self::Core, Error> {
        // SAFETY: exports check null; callers provide two readable edge codes.
        Ok(unsafe { self.cast::<[i32; 2]>().read() })
    }
}
fn annular_edge(code: i32) -> Result<AnnularEdge, Error> {
    match code {
        0 => Ok(AnnularEdge::SimplySupported),
        1 => Ok(AnnularEdge::Clamped),
        2 => Ok(AnnularEdge::Guided),
        3 => Ok(AnnularEdge::Free),
        _ => Err(Error::InvalidInput {
            name: "edges",
            reason: "must be 0, 1, 2 or 3",
        }),
    }
}
fn levy_edge(code: i32) -> Result<LevyEdge, Error> {
    match code {
        0 => Ok(LevyEdge::SimplySupported),
        1 => Ok(LevyEdge::Clamped),
        2 => Ok(LevyEdge::Free),
        _ => Err(Error::InvalidInput {
            name: "edges",
            reason: "must be 0, 1 or 2",
        }),
    }
}
fn annular_pair([lo, hi]: [i32; 2]) -> Result<[AnnularEdge; 2], Error> {
    Ok([annular_edge(lo)?, annular_edge(hi)?])
}
fn levy_pair([lo, hi]: [i32; 2]) -> Result<[LevyEdge; 2], Error> {
    Ok([levy_edge(lo)?, levy_edge(hi)?])
}
/// Writes the detail (all zero on success) and returns the code.
///
/// # Safety
/// `detail` is null or valid for one write.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmPlatesshellsErrorDetail) -> i32 {
    let (code, d) = result.map_or_else(|f| (f.code, f.detail()), |()| (RM_PLATESSHELLS_OK, ZERO));
    if !detail.is_null() {
        // SAFETY: not null, and valid for one write by the contract of this function.
        unsafe { detail.write(d) };
    }
    code
}
/// C argument rules: `f64` is `double`; generic floats have `double` and `float` twins.
/// Integers retain width: `u64/uint64_t`, `i64/int64_t`, `usize/size_t`, `u32/uint32_t`.
/// A `bool` is `int32_t`, 0 or 1. A slice is a pointer and `size_t` length; even an empty
/// slice needs a non-null pointer. A fixed array is a pointer to one complete array.
/// Result structs are `repr(C)` mirrors with `From` conversions from core results.
/// An `Option` result is a value and `int32_t` presence flag. A `Vec` result uses a
/// caller buffer, capacity and written count. A callback is a C function pointer
/// with `void *ctx`. An enum without data is an `int32_t` code.
#[rustfmt::skip]
macro_rules! abi {
    (edges, $t:ty) => { *const i32 };
    (plate, $t:ty) => { *const RmPlatesshellsPlate<$t> };
    (edge, $t:ty) => { i32 };
    (scalar, $t:ty) => { $t };
    (loads, $t:ty) => { *const [$t; 2] };
    (pair, $t:ty) => { *const [$t; 2] };
    (quad, $t:ty) => { *const [$t; 4] };
    (count, $t:ty) => { u32 };
    (outm, $t:ty) => { *mut RmPlatesshellsResultMoments<$t> };
    (out4, $t:ty) => { *mut RmPlatesshellsResult4<$t> };
    (outo, $t:ty) => { *mut RmPlatesshellsResultOffcentre<$t> };
    (out2, $t:ty) => { *mut RmPlatesshellsResult2<$t> };
    (out5, $t:ty) => { *mut RmPlatesshellsResult5<$t> };
}
#[rustfmt::skip]
macro_rules! null {
    (edges, $v:expr) => { $v.is_null() };
    (plate, $v:expr) => { $v.is_null() };
    (loads, $v:expr) => { $v.is_null() };
    (pair, $v:expr) => { $v.is_null() };
    (quad, $v:expr) => { $v.is_null() };
    (outm, $v:expr) => { $v.is_null() };
    (out4, $v:expr) => { $v.is_null() };
    (outo, $v:expr) => { $v.is_null() };
    (out2, $v:expr) => { $v.is_null() };
    (out5, $v:expr) => { $v.is_null() };
    ($k:ident, $v:expr) => { false };
}
#[rustfmt::skip]
macro_rules! names {
    (edges, $p:ident) => { &["edges"] };
    (plate, $p:ident) => { &["e", "h", "nu"] };
    (edge, $p:ident) => { &["edge"] };
    (scalar, $p:ident) => { &[stringify!($p)] };
    (loads, $p:ident) => { &["m0", "q0"] };
    (pair, $p:ident) => { &[stringify!($p)] };
    (quad, $p:ident) => { &[stringify!($p)] };
    (count, $p:ident) => { &[stringify!($p)] };
    (outm, $p:ident) => { &[] };
    (out4, $p:ident) => { &[] };
    (outo, $p:ident) => { &[] };
    (out2, $p:ident) => { &[] };
    (out5, $p:ident) => { &[] };
}
macro_rules! export {
    ($doc:literal, $n64:ident, $n32:ident, ($($p:ident : $k:ident),*; $o:ident : $ok:ident), $body:expr) => {
        export!(@one $doc, $n64, f64, ($($p : $k),*; $o : $ok), $body);
        export!(@one $doc, $n32, f32, ($($p : $k),*; $o : $ok), $body);
    };
    (@one $doc:literal, $name:ident, $t:ty, ($($p:ident : $k:ident),*; $o:ident : $ok:ident), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each pointer is null or valid for its use: an input for one read, an output for one
        /// write. `detail` is null or valid for one write; null is allowed and is not an error.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($p: abi!($k, $t),)*
            $o: abi!($ok, $t),
            detail: *mut RmPlatesshellsErrorDetail,
        ) -> i32 {
            let params: &[&[&str]] = &[$(names!($k, $p),)* names!($ok, $o)];
            let result = (|| -> Result<(), Fault> {
                let position = 0_usize;
                $(
                    if null!($k, $p) {
                        return Err(null_fault(position, stringify!($p)));
                    }
                    let position = position + 1;
                )*
                if null!($ok, $o) {
                    return Err(null_fault(position, stringify!($o)));
                }
                let r = run(|| {
                    ($body)($(Take::take($p).map_err(|e| fault_of(&e, params))?),*)
                        .map_err(|e| fault_of(&e, params))
                })?;
                // SAFETY: the null check above passed, so `$o` is valid for one write.
                unsafe { put($o, r) };
                Ok(())
            })();
            // SAFETY: `detail` is null or valid for one write by the contract of this function.
            unsafe { finish(result, detail) }
        }
    };
}
export!(
    "The deflection, slope, moments and shear of a solid round plate under a uniform pressure.",
    rm_platesshells_circular_uniform,
    rm_platesshells_circular_uniform_f32,
    (plate: plate, edge: edge, a: scalar, q: scalar, r: scalar; out: out5),
    |plate, edge, a, q, r| circular_uniform(&plate, edge, a, q, r)
);
export!("Annular plate under uniform pressure.",
    rm_platesshells_annular_uniform, rm_platesshells_annular_uniform_f32,
    (plate: plate, edge: edge, a: scalar, b: scalar, q: scalar, r: scalar; out: out5), |plate, edge, a, b, q, r| annular_uniform(&plate, edge, a, b, q, r));
export!("Annular plate under a total force along the inner edge.",
    rm_platesshells_annular_inner_load, rm_platesshells_annular_inner_load_f32,
    (plate: plate, edge: edge, a: scalar, b: scalar, p: scalar, r: scalar; out: out5), |plate, edge, a, b, p, r| annular_inner_load(&plate, edge, a, b, p, r));
export!("Circular plate under a central point force.",
    rm_platesshells_circular_point, rm_platesshells_circular_point_f32,
    (plate: plate, edge: edge, a: scalar, p: scalar, r: scalar; out: out5), |plate, edge, a, p, r| circular_point(&plate, edge, a, p, r));
export!("Circular plate under pressure on a central disk.",
    rm_platesshells_circular_patch, rm_platesshells_circular_patch_f32,
    (plate: plate, edge: edge, a: scalar, q: scalar, c: scalar, r: scalar; out: out5), |plate, edge, a, q, c, r| circular_patch(&plate, edge, a, q, c, r));
export!("Cylinder edge bending; loads points to [m0, q0].",
    rm_platesshells_cylinder_edge, rm_platesshells_cylinder_edge_f32,
    (plate: plate, radius: scalar, loads: loads, x: scalar; out: out4), |plate, radius, loads, x| cylinder_edge(&plate, radius, loads, x));
export!("Spherical dome membrane forces under weight per shell area.",
    rm_platesshells_spherical_dome_weight, rm_platesshells_spherical_dome_weight_f32,
    (g: scalar, radius: scalar, phi: scalar; out: out2), spherical_dome_weight);
export!("Spherical dome membrane forces under snow per horizontal area.",
    rm_platesshells_spherical_dome_snow, rm_platesshells_spherical_dome_snow_f32,
    (s: scalar, radius: scalar, phi: scalar; out: out2), spherical_dome_snow);
export!("Conical roof membrane forces under weight per shell area.",
    rm_platesshells_conical_roof_weight, rm_platesshells_conical_roof_weight_f32,
    (g: scalar, alpha: scalar, s: scalar; out: out2), conical_roof_weight);
export!("Rectangular plate, two opposite edges simply supported, uniform pressure (Levy series).",
    rm_platesshells_levy_simply_supported, rm_platesshells_levy_simply_supported_f32,
    (plate: plate, size: pair, q: scalar, at: pair, terms: count; out: outm), |plate, size, q, at, terms| levy_simply_supported(&plate, size, q, at, terms));
export!("Rectangular plate, two opposite edges simply supported and two clamped, uniform pressure.",
    rm_platesshells_levy_clamped, rm_platesshells_levy_clamped_f32,
    (plate: plate, size: pair, q: scalar, at: pair, terms: count; out: outm), |plate, size, q, at, terms| levy_clamped(&plate, size, q, at, terms));
export!("Membrane forces of a sphere under pressure.",
    rm_platesshells_sphere_pressure, rm_platesshells_sphere_pressure_f32,
    (p: scalar, radius: scalar; out: out2), sphere_pressure);
export!("Membrane forces of a cylinder under pressure.",
    rm_platesshells_cylinder_pressure, rm_platesshells_cylinder_pressure_f32,
    (p: scalar, radius: scalar; out: out2), cylinder_pressure);
export!("Membrane forces of a cone under pressure.",
    rm_platesshells_cone_pressure, rm_platesshells_cone_pressure_f32,
    (p: scalar, alpha: scalar, r0: scalar; out: out2), cone_pressure);
export!("Membrane forces of an ellipsoid of revolution under pressure.",
    rm_platesshells_ellipsoid_pressure, rm_platesshells_ellipsoid_pressure_f32,
    (p: scalar, a: scalar, b: scalar, phi: scalar; out: out2), ellipsoid_pressure);
export!("Membrane forces of a torus under pressure.",
    rm_platesshells_torus_pressure, rm_platesshells_torus_pressure_f32,
    (p: scalar, a: scalar, r0: scalar, phi: scalar; out: out2), torus_pressure);
export!("Simply supported rectangular plate under uniform pressure (Navier series).",
    rm_platesshells_navier_uniform, rm_platesshells_navier_uniform_f32,
    (plate: plate, size: pair, q: scalar, at: pair, terms: count; out: outm), |plate, size, q, at, terms| navier_uniform(&plate, size, q, at, terms));
export!("Simply supported rectangular plate under pressure on a patch [xi, eta, u, v].",
    rm_platesshells_navier_patch, rm_platesshells_navier_patch_f32,
    (plate: plate, size: pair, q: scalar, patch: quad, at: pair, terms: count; out: outm), |plate, size, q, patch, at, terms| navier_patch(&plate, size, q, patch, at, terms));
export!("Simply supported rectangular plate under a point force at load.",
    rm_platesshells_navier_point, rm_platesshells_navier_point_f32,
    (plate: plate, size: pair, p: scalar, load: pair, at: pair, terms: count; out: outm), |plate, size, p, load, at, terms| navier_point(&plate, size, p, load, at, terms));
export!("`annular_uniform_edges`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.",
    rm_platesshells_annular_uniform_edges, rm_platesshells_annular_uniform_edges_f32,
    (plate: plate, edges: edges, a: scalar, b: scalar, q: scalar, r: scalar; out: out5),
    |plate, edges, a, b, q, r| annular_uniform_edges(&plate, annular_pair(edges)?, a, b, q, r));
export!("`annular_ring`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.",
    rm_platesshells_annular_ring, rm_platesshells_annular_ring_f32,
    (plate: plate, edges: edges, a: scalar, b: scalar, p: scalar, c: scalar, r: scalar; out: out5),
    |plate, edges, a, b, p, c, r| annular_ring(&plate, annular_pair(edges)?, a, b, p, c, r));
export!("`levy_edges_uniform`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.",
    rm_platesshells_levy_edges_uniform, rm_platesshells_levy_edges_uniform_f32,
    (plate: plate, edges: edges, size: pair, q: scalar, at: pair, terms: count; out: outm),
    |plate, edges, size, q, at, terms| levy_edges_uniform(&plate, levy_pair(edges)?, size, q, at, terms));
export!("`levy_edges_hydrostatic`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.",
    rm_platesshells_levy_edges_hydrostatic, rm_platesshells_levy_edges_hydrostatic_f32,
    (plate: plate, edges: edges, size: pair, q: pair, at: pair, terms: count; out: outm),
    |plate, edges, size, q, at, terms| levy_edges_hydrostatic(&plate, levy_pair(edges)?, size, q, at, terms));
export!("`levy_edges_point`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.",
    rm_platesshells_levy_edges_point, rm_platesshells_levy_edges_point_f32,
    (plate: plate, edges: edges, size: pair, p: scalar, load_at: pair, at: pair, terms: count; out: outm),
    |plate, edges, size, p, load_at, at, terms| levy_edges_point(&plate, levy_pair(edges)?, size, p, load_at, at, terms));
export!("Circular plate under one off-centre force; at is [r, theta]; returns w, mr, mt, mrt.",
    rm_platesshells_circular_offcentre, rm_platesshells_circular_offcentre_f32,
    (plate: plate, edge: edge, a: scalar, p: scalar, c: scalar, at: pair, terms: count; out: outo), |plate, edge, a, p, c, at, terms| circular_offcentre(&plate, edge, a, p, c, at, terms));
mod uncertain;
pub use uncertain::*;
/// The kind of a code: `code & 255`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_error_kind(code: i32) -> i32 {
    code & 255
}
/// The name of a kind as a static 0 terminated text; `unknown` for another value.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_platesshells_error_kind_name(code: i32) -> *const c_char {
    let names = [c"ok", c"invalid_input", c"null_pointer", c"panic", c"unknown_error"];
    let name = usize::try_from(code & 255).ok().and_then(|k| names.get(k));
    name.unwrap_or(&c"unknown").as_ptr()
}
static VERSION_Z: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
/// The version of the library as a static 0 terminated text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_version() -> *const c_char {
    VERSION_Z.as_ptr().cast::<c_char>()
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};
    use std::ffi::CStr;
    fn text(s: &[c_char]) -> String {
        let b: Vec<u8> = s.iter().take_while(|c| **c != 0).map(|c| c.to_ne_bytes()[0]).collect();
        String::from_utf8(b).unwrap()
    }
    /// Edge, six inputs and error name of the first fixture row that is valid or has an error.
    fn fixture<T: core::str::FromStr>(file: &str, bad: bool) -> (i32, Vec<T>, String)
    where
        T::Err: core::fmt::Debug,
    {
        let rows = file.lines().filter(|l| l.starts_with("circular_uniform\t"));
        let c: Vec<&str> = rows.map(|l| l.split('\t').collect::<Vec<_>>())
            .find(|c| (c[5] != "-") == bad && c[4] == "0").expect("no row");
        let args = c[3].split(',').map(|v| v.parse::<T>().unwrap()).collect();
        (i32::from(c[1] == "clamped"), args, c[5].replace("InvalidInput:", ""))
    }
    macro_rules! tests_for {
        ($m:ident, $t:ty, $f:ident, $file:literal) => {
            mod $m {
                use super::*;
                type R = RmPlatesshellsResult5<$t>;
                const NAN: R = R { w: 9.0, slope: 9.0, mr: 9.0, mt: 9.0, shear: 9.0 };
                fn call(edge: i32, v: &[$t], out: *mut R, d: *mut RmPlatesshellsErrorDetail) -> i32 {
                    let p = RmPlatesshellsPlate { e: v[0], h: v[1], nu: v[2] };
                    // SAFETY: the pointers are valid or null, as the function allows.
                    unsafe { $f(&raw const p, edge, v[3], v[4], v[5], out, d) }
                }
                #[test]
                fn bits_of_the_core() {
                    let (edge, v, _) = fixture::<$t>(include_str!($file), false);
                    let plate = Plate::new(v[0], v[1], v[2]).unwrap();
                    let e = if edge == 1 { Edge::Clamped } else { Edge::SimplySupported };
                    let core = circular_uniform(&plate, e, v[3], v[4], v[5]).unwrap();
                    let (mut out, mut d) = (NAN, ZERO);
                    assert_eq!(call(edge, &v, &raw mut out, &raw mut d), 0);
                    let got = [out.w, out.slope, out.mr, out.mt, out.shear];
                    assert!(got.iter().zip(core).all(|(g, c)| g.to_bits() == c.to_bits()));
                    assert_eq!(d, ZERO);
                }
                #[test]
                fn error_code_field_reason_and_no_output() {
                    let (edge, v, name) = fixture::<$t>(include_str!($file), true);
                    let pos = match name.as_str() { "e" | "h" | "nu" => 0, "a" => 2, "q" => 3, _ => 4 };
                    let (mut out, mut d) = (NAN, ZERO);
                    let code = call(edge, &v, &raw mut out, &raw mut d);
                    assert_eq!(code, 1 + 256 * (pos + 1));
                    assert_eq!(d.code, code);
                    assert_eq!(text(&d.field), name);
                    assert!(!text(&d.reason).is_empty());
                    assert_eq!(out, NAN);
                    assert_eq!(call(edge, &v, &raw mut out, null_mut()), code);
                }
                #[test]
                fn null_out_and_null_pointers() {
                    let (edge, v, _) = fixture::<$t>(include_str!($file), false);
                    let (mut out, mut d) = (NAN, ZERO);
                    let code = call(edge, &v, null_mut(), &raw mut d);
                    assert_eq!(code, 2 + 256 * 6);
                    assert_eq!(text(&d.field), "out");
                    assert_eq!(text(&d.reason), "the pointer is null");
                    assert_eq!(call(edge, &v, null_mut(), null_mut()), code);
                    // SAFETY: a null input pointer is allowed and gives the code of position 0.
                    let c = unsafe { $f(null(), edge, v[3], v[4], v[5], &raw mut out, &raw mut d) };
                    assert_eq!((c, text(&d.field).as_str(), out), (2 + 256, "plate", NAN));
                }
            }
        };
    }
    tests_for!(f64_fns, f64, rm_platesshells_circular_uniform, "../../tests/fixtures/cases.tsv");
    tests_for!(f32_fns, f32, rm_platesshells_circular_uniform_f32, "../../tests/fixtures/cases_f32.tsv");
    // Given fixture inputs, when either C precision runs, then results match core bits.
    macro_rules! row_tests {
        ($module:ident, $t:ty, $file:literal, $edge:ident, $(($name:ident, $ffi:ident, $result:ident,
            [$($field:ident),+], $position:literal, $params:expr, [$($arg:ident),+], $core:expr, [$($input:expr),*])),+ $(,)?) => {
            mod $module {
                use super::*;
                $(#[test]
                fn $name() {
                    let rows = include_str!($file).lines().filter(|line| {
                        line.split('\t').next() == Some(stringify!($name))
                    });
                    // Test every valid fixture input, including both edge conditions and limits.
                    for line in rows {
                        let columns: Vec<_> = line.split('\t').collect();
                        if columns.get(4) != Some(&"0") { continue; }
                        let values: Vec<$t> = columns.get(3).unwrap().split(',')
                            .map(|v| v.parse().unwrap()).collect();
                        let [$($arg),+]: [$t; row_tests!(@count $($arg),+)] = values.try_into().unwrap();
                        let $edge = i32::from(columns.get(1) == Some(&"clamped"));
                        let expected = ($core)($edge);
                        let sentinel: $result<$t> = $result { $($field: 9.0),+ };
                        let (mut out, mut detail) = (sentinel, ZERO);
                        // SAFETY: inputs and outputs are valid for their declared uses.
                        let code = unsafe { $ffi($($input,)* &raw mut out, &raw mut detail) };
                        let expected = match expected {
                            Ok(values) => values,
                            Err(Error::InvalidInput { name, reason }) => {
                                let params: &[&str] = &$params;
                                let position = params.iter().position(|p| p.split(',').any(|n| n == name)).unwrap();
                                let position = i32::try_from(position).unwrap();
                                let expected_code = 1 + 256 * (position + 1);
                                assert_eq!((code, detail.code), (expected_code, expected_code));
                                assert_eq!((text(&detail.field), text(&detail.reason)), (name.into(), reason.into()));
                                assert_eq!(out, sentinel);
                                // SAFETY: valid pointers, with the optional detail omitted.
                                let code = unsafe { $ffi($($input,)* &raw mut out, null_mut()) };
                                assert_eq!((code, out), (expected_code, sentinel));
                                continue;
                            }
                            Err(error) => panic!("unexpected core error: {error:?}"),
                        };
                        assert_eq!((code, detail), (0, ZERO));
                        let got = [$(out.$field),+];
                        assert!(got.iter().zip(expected).all(|(g, e)| g.to_bits() == e.to_bits()));
                        // SAFETY: null output is accepted and all inputs remain valid.
                        let code = unsafe { $ffi($($input,)* null_mut(), &raw mut detail) };
                        assert_eq!(code, 2 + 256 * ($position + 1));
                        assert_eq!(detail, null_fault($position, "out").detail());
                        // SAFETY: both output and optional detail may be null.
                        let without_detail = unsafe { $ffi($($input,)* null_mut(), null_mut()) };
                        assert_eq!(code, without_detail);
                    }
                })+
            }
        };
        (@count $($arg:ident),+) => { <[&str]>::len(&[$(stringify!($arg)),+]) };
    }
    row_tests!(added_f64, f64, "../../tests/fixtures/cases.tsv", edge,
        (annular_uniform, rm_platesshells_annular_uniform, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 6, ["e,h,nu", "edge", "a", "b", "q", "r"], [e, h, nu, a, b, q, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::annular_uniform(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, b, q, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, b, q, r]),
        (annular_inner_load, rm_platesshells_annular_inner_load, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 6, ["e,h,nu", "edge", "a", "b", "p", "r"], [e, h, nu, a, b, p, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::annular_inner_load(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, b, p, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, b, p, r]),
        (circular_point, rm_platesshells_circular_point, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 5, ["e,h,nu", "edge", "a", "p", "r"], [e, h, nu, a, p, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::circular_point(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, p, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, p, r]),
        (circular_patch, rm_platesshells_circular_patch, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 6, ["e,h,nu", "edge", "a", "q", "c", "r"], [e, h, nu, a, q, c, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::circular_patch(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, q, c, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, q, c, r]),
        (cylinder_edge, rm_platesshells_cylinder_edge, RmPlatesshellsResult4,
            [w, slope, mx, qx], 4, ["e,h,nu", "radius", "m0,q0", "x"], [e, h, nu, radius, m0, q0, x], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::cylinder_edge(&plate, radius, [m0, q0], x)), [&RmPlatesshellsPlate { e, h, nu }, radius, &[m0, q0], x]),
        (spherical_dome_weight, rm_platesshells_spherical_dome_weight, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["g", "radius", "phi"], [g, radius, phi], |_| ricemath_plates_shells::spherical_dome_weight(g, radius, phi), [g, radius, phi]),
        (spherical_dome_snow, rm_platesshells_spherical_dome_snow, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["s", "radius", "phi"], [s, radius, phi], |_| ricemath_plates_shells::spherical_dome_snow(s, radius, phi), [s, radius, phi]),
        (conical_roof_weight, rm_platesshells_conical_roof_weight, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["g", "alpha", "s"], [g, alpha, s], |_| ricemath_plates_shells::conical_roof_weight(g, alpha, s), [g, alpha, s]),
        (levy_simply_supported, rm_platesshells_levy_simply_supported, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 5, ["e,h,nu", "size", "q", "at", "terms"], [e, h, nu, a, b, q, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::levy_simply_supported(&plate, [a, b], q, [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[x, y], count(&terms)]),
        (levy_clamped, rm_platesshells_levy_clamped, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 5, ["e,h,nu", "size", "q", "at", "terms"], [e, h, nu, a, b, q, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::levy_clamped(&plate, [a, b], q, [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[x, y], count(&terms)]),
        (navier_uniform, rm_platesshells_navier_uniform, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 5, ["e,h,nu", "size", "q", "at", "terms"], [e, h, nu, a, b, q, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::navier_uniform(&plate, [a, b], q, [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[x, y], count(&terms)]),
        (navier_patch, rm_platesshells_navier_patch, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 6, ["e,h,nu", "size", "q", "patch", "at", "terms"], [e, h, nu, a, b, q, xi, eta, u, v, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::navier_patch(&plate, [a, b], q, [xi, eta, u, v], [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[xi, eta, u, v], &[x, y], count(&terms)]),
        (navier_point, rm_platesshells_navier_point, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 6, ["e,h,nu", "size", "p", "load", "at", "terms"], [e, h, nu, a, b, p, xi, eta, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::navier_point(&plate, [a, b], p, [xi, eta], [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], p, &[xi, eta], &[x, y], count(&terms)]),
        (sphere_pressure, rm_platesshells_sphere_pressure, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 2, ["p", "radius"], [p, radius], |_| ricemath_plates_shells::sphere_pressure(p, radius), [p, radius]),
        (cylinder_pressure, rm_platesshells_cylinder_pressure, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 2, ["p", "radius"], [p, radius], |_| ricemath_plates_shells::cylinder_pressure(p, radius), [p, radius]),
        (cone_pressure, rm_platesshells_cone_pressure, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["p", "alpha", "r0"], [p, alpha, r0], |_| ricemath_plates_shells::cone_pressure(p, alpha, r0), [p, alpha, r0]),
        (ellipsoid_pressure, rm_platesshells_ellipsoid_pressure, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 4, ["p", "a", "b", "phi"], [p, a, b, phi], |_| ricemath_plates_shells::ellipsoid_pressure(p, a, b, phi), [p, a, b, phi]),
        (torus_pressure, rm_platesshells_torus_pressure, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 4, ["p", "a", "r0", "phi"], [p, a, r0, phi], |_| ricemath_plates_shells::torus_pressure(p, a, r0, phi), [p, a, r0, phi]),
    );
    row_tests!(added_f32, f32, "../../tests/fixtures/cases_f32.tsv", edge,
        (annular_uniform, rm_platesshells_annular_uniform_f32, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 6, ["e,h,nu", "edge", "a", "b", "q", "r"], [e, h, nu, a, b, q, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::annular_uniform(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, b, q, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, b, q, r]),
        (annular_inner_load, rm_platesshells_annular_inner_load_f32, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 6, ["e,h,nu", "edge", "a", "b", "p", "r"], [e, h, nu, a, b, p, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::annular_inner_load(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, b, p, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, b, p, r]),
        (circular_point, rm_platesshells_circular_point_f32, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 5, ["e,h,nu", "edge", "a", "p", "r"], [e, h, nu, a, p, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::circular_point(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, p, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, p, r]),
        (circular_patch, rm_platesshells_circular_patch_f32, RmPlatesshellsResult5,
            [w, slope, mr, mt, shear], 6, ["e,h,nu", "edge", "a", "q", "c", "r"], [e, h, nu, a, q, c, r], |edge| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::circular_patch(&plate, if edge == 1 { Edge::Clamped } else { Edge::SimplySupported }, a, q, c, r)), [&RmPlatesshellsPlate { e, h, nu }, edge, a, q, c, r]),
        (cylinder_edge, rm_platesshells_cylinder_edge_f32, RmPlatesshellsResult4,
            [w, slope, mx, qx], 4, ["e,h,nu", "radius", "m0,q0", "x"], [e, h, nu, radius, m0, q0, x], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::cylinder_edge(&plate, radius, [m0, q0], x)), [&RmPlatesshellsPlate { e, h, nu }, radius, &[m0, q0], x]),
        (spherical_dome_weight, rm_platesshells_spherical_dome_weight_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["g", "radius", "phi"], [g, radius, phi], |_| ricemath_plates_shells::spherical_dome_weight(g, radius, phi), [g, radius, phi]),
        (spherical_dome_snow, rm_platesshells_spherical_dome_snow_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["s", "radius", "phi"], [s, radius, phi], |_| ricemath_plates_shells::spherical_dome_snow(s, radius, phi), [s, radius, phi]),
        (conical_roof_weight, rm_platesshells_conical_roof_weight_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["g", "alpha", "s"], [g, alpha, s], |_| ricemath_plates_shells::conical_roof_weight(g, alpha, s), [g, alpha, s]),
        (levy_simply_supported, rm_platesshells_levy_simply_supported_f32, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 5, ["e,h,nu", "size", "q", "at", "terms"], [e, h, nu, a, b, q, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::levy_simply_supported(&plate, [a, b], q, [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[x, y], count(&terms)]),
        (levy_clamped, rm_platesshells_levy_clamped_f32, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 5, ["e,h,nu", "size", "q", "at", "terms"], [e, h, nu, a, b, q, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::levy_clamped(&plate, [a, b], q, [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[x, y], count(&terms)]),
        (navier_uniform, rm_platesshells_navier_uniform_f32, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 5, ["e,h,nu", "size", "q", "at", "terms"], [e, h, nu, a, b, q, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::navier_uniform(&plate, [a, b], q, [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[x, y], count(&terms)]),
        (navier_patch, rm_platesshells_navier_patch_f32, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 6, ["e,h,nu", "size", "q", "patch", "at", "terms"], [e, h, nu, a, b, q, xi, eta, u, v, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::navier_patch(&plate, [a, b], q, [xi, eta, u, v], [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], q, &[xi, eta, u, v], &[x, y], count(&terms)]),
        (navier_point, rm_platesshells_navier_point_f32, RmPlatesshellsResultMoments,
            [w, mx, my, mxy], 6, ["e,h,nu", "size", "p", "load", "at", "terms"], [e, h, nu, a, b, p, xi, eta, x, y, terms], |_| Plate::new(e, h, nu).and_then(|plate| ricemath_plates_shells::navier_point(&plate, [a, b], p, [xi, eta], [x, y], count(&terms))), [&RmPlatesshellsPlate { e, h, nu }, &[a, b], p, &[xi, eta], &[x, y], count(&terms)]),
        (sphere_pressure, rm_platesshells_sphere_pressure_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 2, ["p", "radius"], [p, radius], |_| ricemath_plates_shells::sphere_pressure(p, radius), [p, radius]),
        (cylinder_pressure, rm_platesshells_cylinder_pressure_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 2, ["p", "radius"], [p, radius], |_| ricemath_plates_shells::cylinder_pressure(p, radius), [p, radius]),
        (cone_pressure, rm_platesshells_cone_pressure_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 3, ["p", "alpha", "r0"], [p, alpha, r0], |_| ricemath_plates_shells::cone_pressure(p, alpha, r0), [p, alpha, r0]),
        (ellipsoid_pressure, rm_platesshells_ellipsoid_pressure_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 4, ["p", "a", "b", "phi"], [p, a, b, phi], |_| ricemath_plates_shells::ellipsoid_pressure(p, a, b, phi), [p, a, b, phi]),
        (torus_pressure, rm_platesshells_torus_pressure_f32, RmPlatesshellsResult2,
            [n_meridian, n_hoop], 4, ["p", "a", "r0", "phi"], [p, a, r0, phi], |_| ricemath_plates_shells::torus_pressure(p, a, r0, phi), [p, a, r0, phi]),
    );
    #[test]
    fn layouts() {
        type D = RmPlatesshellsErrorDetail;
        let o = [offset_of!(D, code), offset_of!(D, set), offset_of!(D, expected), offset_of!(D, found)];
        let p = [offset_of!(D, index), offset_of!(D, expected_value), offset_of!(D, found_value)];
        assert_eq!((size_of::<D>(), o, p), (208, [0, 4, 8, 16], [24, 32, 40]));
        assert_eq!([offset_of!(D, field), offset_of!(D, reason)], [48, 80]);
        assert_eq!(size_of::<RmPlatesshellsResult5<f64>>(), 40);
        assert_eq!(size_of::<RmPlatesshellsResult5<f32>>(), 20);
        assert_eq!(offset_of!(RmPlatesshellsResult5<f64>, shear), 32);
    }
    // Given null inputs, when checked before core validation, then outputs stay untouched.
    macro_rules! pointer_tests {
        ($name:ident, $t:ty, $ffi:ident) => {
            #[test]
            fn $name() {
                let (_, values, _) = fixture::<$t>(include_str!("../../tests/fixtures/cases.tsv"), false);
                let [e, h, nu, _, _, _]: [$t; 6] = values.try_into().unwrap();
                let plate = RmPlatesshellsPlate { e, h, nu };
                let sentinel = RmPlatesshellsResult4 { w: 9.0, slope: 9.0, mx: 9.0, qx: 9.0 };
                let (mut out, mut detail) = (sentinel, ZERO);
                // SAFETY: null loads and output are allowed; the plate is readable.
                let code = unsafe { $ffi(&raw const plate, -1.0, null(), 0.0, null_mut(), &raw mut detail) };
                assert_eq!(code, 2 + 256 * 3);
                assert_eq!(detail, null_fault(2, "loads").detail());
                // SAFETY: null loads is allowed; output is writable and detail is optional.
                let code = unsafe { $ffi(&raw const plate, -1.0, null(), 0.0, &raw mut out, null_mut()) };
                assert_eq!((code, out), (2 + 256 * 3, sentinel));
                // SAFETY: all null inputs are allowed and checked before use.
                let code = unsafe { $ffi(null(), -1.0, null(), 0.0, &raw mut out, &raw mut detail) };
                assert_eq!(code, 2 + 256);
                assert_eq!(detail, null_fault(0, "plate").detail());
                assert_eq!(out, sentinel);
            }
        };
    }
    pointer_tests!(null_cylinder_f64, f64, rm_platesshells_cylinder_edge);
    pointer_tests!(null_cylinder_f32, f32, rm_platesshells_cylinder_edge_f32);
    /// A fixture count as `u32`.
    fn count(v: &impl ToString) -> u32 { v.to_string().parse().unwrap() }
    // Given repr(C) mirrors, when queried, then every field has its C offset.
    #[test]
    fn added_layouts() {
        macro_rules! layout {
            ($t:ty, $width:literal) => {{
                type R2 = RmPlatesshellsResult2<$t>;
                type R4 = RmPlatesshellsResult4<$t>;
                type M = RmPlatesshellsResultMoments<$t>;
                assert_eq!(size_of::<R2>(), 2 * $width);
                assert_eq!([offset_of!(R2, n_meridian), offset_of!(R2, n_hoop)], [0, $width]);
                assert_eq!(size_of::<M>(), 4 * $width);
                assert_eq!([offset_of!(M, w), offset_of!(M, mx), offset_of!(M, my), offset_of!(M, mxy)],
                    [0, $width, 2 * $width, 3 * $width]);
                assert_eq!(size_of::<R4>(), 4 * $width);
                assert_eq!([offset_of!(R4, w), offset_of!(R4, slope), offset_of!(R4, mx), offset_of!(R4, qx)],
                    [0, $width, 2 * $width, 3 * $width]);
            }};
        }
        layout!(f64, 8);
        layout!(f32, 4);
    }
    #[test]
    fn fixed_functions_and_texts() {
        assert_eq!(rm_platesshells_error_kind(2 + 256 * 6), 2);
        // SAFETY: the functions return pointers to static 0 terminated texts.
        let name = |k| unsafe { CStr::from_ptr(rm_platesshells_error_kind_name(k)) }.to_str().unwrap();
        assert_eq!((name(1), name(77)), ("invalid_input", "unknown"));
        // SAFETY: the function returns a pointer to a static 0 terminated text.
        let v = unsafe { CStr::from_ptr(rm_platesshells_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_plates_shells::VERSION);
        let long = Fault { code: 1, field: "é".repeat(40).leak(), reason: "r" };
        assert_eq!(text(&long.detail().field).len(), 30);
    }
}
