//! Numbered WebAssembly calls, with results widened to f64.
use core::{cell::RefCell, ffi::CStr};
use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::levy_edges::{
    LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform,
};
use ricemath_plates_shells::{
    Edge, Error, Float, Plate, annular_inner_load, annular_uniform, circular_patch, circular_point,
    circular_uniform, cone_pressure, conical_roof_weight, cylinder_edge, cylinder_pressure,
    ellipsoid_pressure, levy_clamped, levy_simply_supported, navier_patch, navier_point,
    navier_uniform, sphere_pressure, spherical_dome_snow, spherical_dome_weight, torus_pressure,
};
use ricemath_plates_shells_capi::{self as capi, RmPlatesshellsErrorDetail};
/// Status for malformed calls, including unknown function numbers.
pub const RM_PLATESSHELLS_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// A malformed call or a core validation error with C parameter positions.
#[derive(Debug)]
pub enum Fault {
    /// The call cannot be decoded.
    BadCall(&'static str),
    /// A core error with its C detail.
    Core(capi::Fault),
}
#[rustfmt::skip]
const ZERO: RmPlatesshellsErrorDetail = RmPlatesshellsErrorDetail {
    code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
    found_value: 0.0, field: [0; 32], reason: [0; 128],
};
impl Fault {
    fn detail(&self) -> RmPlatesshellsErrorDetail {
        match self {
            Self::Core(fault) => fault.detail(),
            Self::BadCall(reason) => {
                let mut d = RmPlatesshellsErrorDetail {
                    code: RM_PLATESSHELLS_WASM_BAD_CALL,
                    ..ZERO
                };
                for (dst, byte) in d.reason.iter_mut().zip(reason.bytes().take(127)) {
                    *dst = core::ffi::c_char::from_ne_bytes([byte]);
                }
                d
            }
        }
    }
}
struct Input<'a>(core::slice::Iter<'a, f64>);
#[rustfmt::skip]
impl Input<'_> {
    fn scalar<T: Float>(&mut self) -> T { T::from_f64(self.raw()) }
    fn raw(&mut self) -> f64 { self.0.next().copied().unwrap_or(f64::NAN) }
    fn count(&mut self) -> Result<u32, Fault> {
        self.raw().to_string().parse().map_err(|_| Fault::BadCall("count must be a u32 integer"))
    }
    fn annular_edge(&mut self) -> Result<AnnularEdge, Error> {
        match self.raw() {
            0.0 => Ok(AnnularEdge::SimplySupported), 1.0 => Ok(AnnularEdge::Clamped),
            2.0 => Ok(AnnularEdge::Guided), 3.0 => Ok(AnnularEdge::Free),
            _ => Err(Error::InvalidInput { name: "edges", reason: "must be 0, 1, 2 or 3" }),
        }
    }
    fn levy_edge(&mut self) -> Result<LevyEdge, Error> {
        match self.raw() {
            0.0 => Ok(LevyEdge::SimplySupported), 1.0 => Ok(LevyEdge::Clamped), 2.0 => Ok(LevyEdge::Free),
            _ => Err(Error::InvalidInput { name: "edges", reason: "must be 0, 1 or 2" }),
        }
    }
    fn edge(&mut self) -> Result<Edge, Error> {
        match self.raw() {
            0.0 => Ok(Edge::SimplySupported), 1.0 => Ok(Edge::Clamped),
            _ => Err(Error::InvalidInput { name: "edge", reason: "must be 0 or 1" }),
        }
    }
}
#[rustfmt::skip]
macro_rules! width {
    (annular) => {2}; (levy) => {2}; (plate) => {3}; (edge) => {1}; (scalar) => {1}; (pair) => {2}; (loads) => {2}; (quad) => {4}; (count) => {1};
}
#[rustfmt::skip]
macro_rules! names {
    (plate, $p:ident) => { &["e", "h", "nu"] }; (loads, $p:ident) => { &["m0", "q0"] };
    ($k:ident, $p:ident) => { &[stringify!($p)] };
}
#[rustfmt::skip]
macro_rules! read {
    (annular, $i:ident, $err:ident) => { [$i.annular_edge().map_err($err)?, $i.annular_edge().map_err($err)?] };
    (levy, $i:ident, $err:ident) => { [$i.levy_edge().map_err($err)?, $i.levy_edge().map_err($err)?] };
    (plate, $i:ident, $err:ident) => { Plate::new($i.scalar::<T>(), $i.scalar::<T>(), $i.scalar::<T>()).map_err($err)? };
    (edge, $i:ident, $err:ident) => { $i.edge().map_err($err)? };
    (scalar, $i:ident, $err:ident) => { $i.scalar::<T>() };
    (pair, $i:ident, $err:ident) => { [$i.scalar::<T>(), $i.scalar::<T>()] };
    (loads, $i:ident, $err:ident) => { read!(pair, $i, $err) };
    (quad, $i:ident, $err:ident) => { [$i.scalar::<T>(), $i.scalar::<T>(), $i.scalar::<T>(), $i.scalar::<T>()] };
    (count, $i:ident, $err:ident) => { $i.count()? };
}
#[rustfmt::skip]
macro_rules! pass {
    (plate, $p:ident) => { &$p }; ($k:ident, $p:ident) => { $p };
}
#[rustfmt::skip]
macro_rules! dispatch {
    ($($id:literal: $name:ident ($($p:ident: $k:ident),*)),* $(,)?) => {
        /// Function numbers in C export declaration order; names are zero terminated.
        pub const FUNCTION_NAMES: [&CStr; 25] = [$(const { match CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()) { Ok(s) => s, Err(_) => c"" } }),*];
        /// Calls the Rust core, replacing `out` with fields in core result order.
        ///
        /// # Errors
        /// Returns `BadCall` for unknown numbers, wrong lengths, oversized lists or invalid counts;
        /// otherwise preserves the core validation error and its C argument position.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            if args.len() > LIMIT { return Err(Fault::BadCall("too many arguments")); }
            match function { $($id => {
                if args.len() != 0 $(+ width!($k))* { return Err(Fault::BadCall("wrong argument count")); }
                let params: &[&[&str]] = &[$(names!($k, $p)),*];
                let err = |e: Error| Fault::Core(capi::fault_of(&e, params));
                let mut input = Input(args.iter());
                $(let $p = read!($k, input, err);)*
                let result = $name($(pass!($k, $p)),*).map_err(err)?;
                out.extend(result.into_iter().map(Float::to_f64));
                Ok(())
            }),* _ => Err(Fault::BadCall("unknown function number")) }
        }
    };
}
dispatch! {
    0: circular_uniform(plate: plate, edge: edge, a: scalar, q: scalar, r: scalar),
    1: annular_uniform(plate: plate, edge: edge, a: scalar, b: scalar, q: scalar, r: scalar),
    2: annular_inner_load(plate: plate, edge: edge, a: scalar, b: scalar, p: scalar, r: scalar),
    3: circular_point(plate: plate, edge: edge, a: scalar, p: scalar, r: scalar),
    4: circular_patch(plate: plate, edge: edge, a: scalar, q: scalar, c: scalar, r: scalar),
    5: cylinder_edge(plate: plate, radius: scalar, loads: loads, x: scalar),
    6: spherical_dome_weight(g: scalar, radius: scalar, phi: scalar),
    7: spherical_dome_snow(s: scalar, radius: scalar, phi: scalar),
    8: conical_roof_weight(g: scalar, alpha: scalar, s: scalar),
    9: levy_simply_supported(plate: plate, size: pair, q: scalar, at: pair, terms: count),
    10: levy_clamped(plate: plate, size: pair, q: scalar, at: pair, terms: count),
    11: sphere_pressure(p: scalar, radius: scalar),
    12: cylinder_pressure(p: scalar, radius: scalar),
    13: cone_pressure(p: scalar, alpha: scalar, r0: scalar),
    14: ellipsoid_pressure(p: scalar, a: scalar, b: scalar, phi: scalar),
    15: torus_pressure(p: scalar, a: scalar, r0: scalar, phi: scalar),
    16: navier_uniform(plate: plate, size: pair, q: scalar, at: pair, terms: count),
    17: navier_patch(plate: plate, size: pair, q: scalar, patch: quad, at: pair, terms: count),
    18: navier_point(plate: plate, size: pair, p: scalar, load: pair, at: pair, terms: count),
    19: annular_uniform_edges(plate: plate, edges: annular, a: scalar, b: scalar, q: scalar, r: scalar),
    20: annular_ring(plate: plate, edges: annular, a: scalar, b: scalar, p: scalar, c: scalar, r: scalar),
    21: levy_edges_uniform(plate: plate, edges: levy, size: pair, q: scalar, at: pair, terms: count),
    22: levy_edges_hydrostatic(plate: plate, edges: levy, size: pair, q: pair, at: pair, terms: count),
    23: levy_edges_point(plate: plate, edges: levy, size: pair, p: scalar, load_at: pair, at: pair, terms: count),
    24: circular_offcentre(plate: plate, edge: edge, a: scalar, p: scalar, c: scalar, at: pair, terms: count),
}
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, detail: RmPlatesshellsErrorDetail }
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: ZERO }) };
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.detail = call::<T>(function, &s.args, &mut s.out)
            .err()
            .map_or(ZERO, |f| f.detail());
        s.detail.code
    })
}
/// Resizes and zeroes the f64 input buffer; returns its address, or zero above the limit.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_platesshells_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        s.args.clear(); s.out.clear(); s.detail = ZERO;
        if let Ok(n) = usize::try_from(count) {
            if n <= LIMIT { s.args.resize(n, 0.0); return address(s.args.as_ptr()); }
        }
        s.detail = Fault::BadCall("too many arguments").detail();
        0
    })
}
/// Runs a numbered f64 call and returns its status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Runs a numbered call with float arguments rounded to f32; counts remain u32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the f64 result buffer.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| address(s.out.as_ptr()))
}
/// Number of f64 result values.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.out.len()).unwrap_or(0))
}
/// Address of the C error detail record.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| address(core::ptr::from_ref(&s.detail)))
}
/// Number of supported functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_function_count() -> u32 {
    25
}
/// Address of a static zero terminated name; zero for unknown numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |s| address(s.as_ptr()))
}
/// Address of a static zero terminated status kind name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_status_name(status: i32) -> u32 {
    if status == RM_PLATESSHELLS_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(capi::rm_platesshells_error_kind_name(status))
    }
}
/// Address of the static zero terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_version() -> u32 {
    address(capi::rm_platesshells_version())
}
type PlateProp = unsafe extern "C" fn(
    i32,
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmPlatesshellsErrorDetail,
) -> i32;
type PlainProp = unsafe extern "C" fn(
    *const f64,
    *const f64,
    *const f64,
    *mut f64,
    *mut f64,
    *mut i32,
    *mut f64,
    *mut RmPlatesshellsErrorDetail,
) -> i32;
/// A propagation function of the C library, with its input and output counts.
enum Prop {
    Plate(PlateProp, usize, usize),
    Plain(PlainProp, usize, usize),
}
#[rustfmt::skip]
fn prop(function: u32) -> Option<Prop> {
    Some(match function {
        0 => Prop::Plate(capi::rm_platesshells_circular_uniform_propagate, 6, 5),
        1 => Prop::Plate(capi::rm_platesshells_annular_uniform_propagate, 7, 5),
        2 => Prop::Plate(capi::rm_platesshells_annular_inner_load_propagate, 7, 5),
        3 => Prop::Plate(capi::rm_platesshells_circular_point_propagate, 6, 5),
        4 => Prop::Plate(capi::rm_platesshells_circular_patch_propagate, 7, 5),
        6 => Prop::Plain(capi::rm_platesshells_spherical_dome_weight_propagate, 3, 2),
        7 => Prop::Plain(capi::rm_platesshells_spherical_dome_snow_propagate, 3, 2),
        8 => Prop::Plain(capi::rm_platesshells_conical_roof_weight_propagate, 3, 2),
        11 => Prop::Plain(capi::rm_platesshells_sphere_pressure_propagate, 2, 2),
        12 => Prop::Plain(capi::rm_platesshells_cylinder_pressure_propagate, 2, 2),
        13 => Prop::Plain(capi::rm_platesshells_cone_pressure_propagate, 3, 2),
        14 => Prop::Plain(capi::rm_platesshells_ellipsoid_pressure_propagate, 4, 2),
        15 => Prop::Plain(capi::rm_platesshells_torus_pressure_propagate, 4, 2),
        _ => return None,
    })
}
fn run_u(function: u32, edge: i32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let State { args, out, detail } = s;
        out.clear();
        *detail = ZERO;
        let Some(entry) = prop(function) else {
            *detail = Fault::BadCall("function has no uncertain form").detail();
            return detail.code;
        };
        let (n, m) = match entry {
            Prop::Plate(_, n, m) | Prop::Plain(_, n, m) => (n, m),
        };
        if args.len() != 2 * n {
            *detail = Fault::BadCall("wrong argument count").detail();
            return detail.code;
        }
        out.resize(3 * m + m * n, 0.0);
        let (values, rest) = out.split_at_mut(m);
        let (stds, rest) = rest.split_at_mut(m);
        let (notes, grad) = rest.split_at_mut(m);
        let mut note = [0_i32; 5];
        let (value, std_dev) = args.split_at(n);
        // SAFETY: every pointer is valid for the counts above: n inputs, m outputs, m * n
        // gradient entries; `corr` is null (independent inputs) and `detail` is one record.
        let status = match entry {
            // SAFETY: see above; the pointers match the plate entry's counts.
            Prop::Plate(f, _, _) => unsafe {
                f(
                    edge,
                    value.as_ptr(),
                    std_dev.as_ptr(),
                    core::ptr::null(),
                    values.as_mut_ptr(),
                    stds.as_mut_ptr(),
                    note.as_mut_ptr(),
                    grad.as_mut_ptr(),
                    detail,
                )
            },
            // SAFETY: see above; the pointers match the plain entry's counts.
            Prop::Plain(f, _, _) => unsafe {
                f(
                    value.as_ptr(),
                    std_dev.as_ptr(),
                    core::ptr::null(),
                    values.as_mut_ptr(),
                    stds.as_mut_ptr(),
                    note.as_mut_ptr(),
                    grad.as_mut_ptr(),
                    detail,
                )
            },
        };
        if status == 0 {
            for (dst, src) in notes.iter_mut().zip(note) {
                *dst = f64::from(src);
            }
        } else {
            out.clear();
        }
        status
    })
}
/// Runs an uncertain call of the f64 functions: the input buffer holds the values, then the
/// standard deviations (independent inputs). The result buffer holds the output values, the
/// standard deviations, the notes and the gradient rows. `edge` is the discrete edge, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_call_u(function: u32, edge: i32) -> i32 {
    run_u(function, edge)
}
/// Address of a static zero terminated text for a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_wasm_note_text(note: i32) -> u32 {
    address(capi::rm_platesshells_note_text(note))
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn check<T: Float, const N: usize>(id: u32, args: &[f64], direct: Result<[T; N], Error>) {
        let expected = direct.unwrap().map(Float::to_f64).map(f64::to_bits);
        let mut out = vec![999.0];
        call::<T>(id, args, &mut out).unwrap();
        assert_eq!(out.into_iter().map(f64::to_bits).collect::<Vec<_>>(), expected);
        STATE.with_borrow_mut(|s| s.args = args.to_vec());
        assert_eq!(run::<T>(id), 0);
        STATE.with_borrow(|s| { assert_eq!(s.detail, ZERO); assert_eq!(s.out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected); });
    }
    fn bits<T: Float>() {
        let p = Plate::new(T::from_f64(2.1e11), T::from_f64(0.013), T::from_f64(0.31)).unwrap();
        let n = T::from_f64;
        macro_rules! check {
            ($id:literal, [$($arg:expr),*], $direct:expr) => { check($id, &[$($arg),*], $direct); };
        }
        let edge = Edge::SimplySupported;
        check!(0, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.8], circular_uniform(&p,edge,n(2.3),n(7.1),n(0.8)));
        check!(1, [2.1e11,0.013,0.31,0.0,2.3,0.4,7.1,0.8], annular_uniform(&p,edge,n(2.3),n(0.4),n(7.1),n(0.8)));
        check!(2, [2.1e11,0.013,0.31,0.0,2.3,0.4,7.1,0.8], annular_inner_load(&p,edge,n(2.3),n(0.4),n(7.1),n(0.8)));
        check!(3, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.8], circular_point(&p,edge,n(2.3),n(7.1),n(0.8)));
        check!(4, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.6,0.8], circular_patch(&p,edge,n(2.3),n(7.1),n(0.6),n(0.8)));
        check!(5, [2.1e11,0.013,0.31,2.3,7.1,-3.2,0.08], cylinder_edge(&p,n(2.3),[n(7.1),n(-3.2)],n(0.08)));
        check!(6, [7.1,2.3,0.8], spherical_dome_weight(n(7.1),n(2.3),n(0.8)));
        check!(7, [7.1,2.3,0.8], spherical_dome_snow(n(7.1),n(2.3),n(0.8)));
        check!(8, [7.1,0.8,2.3], conical_roof_weight(n(7.1),n(0.8),n(2.3)));
        check!(9, [2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,5.0], levy_simply_supported(&p,[n(2.3),n(3.2)],n(7.1),[n(0.8),n(0.3)],5));
        check!(10, [2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,5.0], levy_clamped(&p,[n(2.3),n(3.2)],n(7.1),[n(0.8),n(0.3)],5));
        check!(11, [7.1,2.3], sphere_pressure(n(7.1),n(2.3)));
        check!(12, [7.1,2.3], cylinder_pressure(n(7.1),n(2.3)));
        check!(13, [7.1,0.8,2.3], cone_pressure(n(7.1),n(0.8),n(2.3)));
        check!(14, [7.1,2.3,3.2,0.8], ellipsoid_pressure(n(7.1),n(2.3),n(3.2),n(0.8)));
        check!(15, [7.1,2.3,3.2,0.8], torus_pressure(n(7.1),n(2.3),n(3.2),n(0.8)));
        check!(16, [2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,5.0], navier_uniform(&p,[n(2.3),n(3.2)],n(7.1),[n(0.8),n(0.3)],5));
        check!(17, [2.1e11,0.013,0.31,2.3,3.2,7.1,1.1,1.2,0.4,0.6,0.8,0.3,5.0], navier_patch(&p,[n(2.3),n(3.2)],n(7.1),[n(1.1),n(1.2),n(0.4),n(0.6)],[n(0.8),n(0.3)],5));
        check!(18, [2.1e11,0.013,0.31,2.3,3.2,7.1,1.1,1.2,0.8,0.3,5.0], navier_point(&p,[n(2.3),n(3.2)],n(7.1),[n(1.1),n(1.2)],[n(0.8),n(0.3)],5));
        check!(24, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.8,0.3,0.5,5.0], circular_offcentre(&p,edge,n(2.3),n(7.1),n(0.8),[n(0.3),n(0.5)],5));
    }
    #[test] fn core_bits_f64() { bits::<f64>(); }
    #[test] fn core_bits_f32() { bits::<f32>(); }
    #[test] fn bad_calls_clear_results() {
        for (id, args) in [(0, vec![]), (19, vec![1.0]), (u32::MAX, vec![]), (11, vec![1.0,2.0,3.0])] {
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![9.0]; });
            assert_eq!(run::<f64>(id), 100);
            STATE.with_borrow(|s| { assert_eq!(s.out.len(), 0); assert_eq!(s.detail.code, 100); });
        }
    }
    #[test] fn core_errors() {
        let plate = [2.1e11,0.013,0.31];
        for (id, tail, field, code) in [(0,vec![0.0,-1.0,7.1,0.8],"a",769), (1,vec![0.0,-1.0,0.4,7.1,0.8],"a",769), (3,vec![0.0,-1.0,7.1,0.8],"a",769), (5,vec![-1.0,7.1,-3.2,0.08],"radius",513), (9,vec![-1.0,3.2,7.1,0.8,0.3,5.0],"size",513), (16,vec![-1.0,3.2,7.1,0.8,0.3,5.0],"size",513), (6,vec![7.1,-1.0,0.8],"radius",513), (11,vec![7.1,-1.0],"radius",513)] {
            for f32_mode in [false, true] {
                STATE.with_borrow_mut(|s| { s.args = if id < 6 || id == 9 || id == 16 { plate.to_vec() } else { vec![] }; s.args.extend(&tail); s.out = vec![9.0]; });
                assert_eq!(if f32_mode { rm_platesshells_wasm_call_f32(id) } else { rm_platesshells_wasm_call(id) }, code);
                STATE.with_borrow(|s| { assert_eq!(s.out.len(), 0); assert_eq!(s.detail.code, code); assert_eq!(s.detail.field.iter().take(field.len()).map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), field.as_bytes()); });
            }
        }
    }
    #[test] fn malformed_counts_and_oversized_buffer() {
        for count in [f64::NAN, f64::INFINITY, -1.0, 1.5, 4_294_967_296.0] {
            STATE.with_borrow_mut(|s| { s.args = vec![2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,count]; s.out = vec![9.0]; });
            assert_eq!(run::<f64>(16), 100);
            assert_eq!(rm_platesshells_wasm_result_len(), 0);
        }
        assert_eq!(rm_platesshells_wasm_args(16_777_217), 0);
        STATE.with_borrow(|s| { assert_eq!(s.args.len(), 0); assert_eq!(s.detail.code, 100); });
    }
    #[test] fn record_layout_and_export_count() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmPlatesshellsErrorDetail>(), 208);
        assert_eq!(offset_of!(RmPlatesshellsErrorDetail, field), 48);
        assert_eq!(offset_of!(RmPlatesshellsErrorDetail, reason), 80);
        assert_eq!(rm_platesshells_wasm_function_count(), 25);
        assert_eq!(rm_platesshells_wasm_function_name(25), 0);
    }
    #[test] fn names_follow_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let exports: Vec<_> = source.split("\nexport!(").skip(1).map(|s| s.split("rm_platesshells_").nth(1).unwrap().split(',').next().unwrap().trim()).collect();
        assert_eq!(exports.len(), FUNCTION_NAMES.len());
        for (name, actual) in exports.iter().zip(FUNCTION_NAMES) { assert_eq!(*name, actual.to_str().unwrap()); }
    }
}
