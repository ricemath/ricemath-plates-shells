//! C library over `ricemath-plates-shells`.
//!
//! Each function checks its pointers, calls the core function and writes the result. The return
//! code is 0, or `kind + 256 * (position + 1)`; the last argument may point to an error detail.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_plates_shells::{Edge, Error, Float, Plate, circular_uniform};

#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Kind: success.
pub const RM_PLATESSHELLS_OK: i32 = 0;
/// Kind: the core refused an input (`Error::InvalidInput`).
pub const RM_PLATESSHELLS_INVALID_INPUT: i32 = 1;
/// Kind: a pointer argument is null.
pub const RM_PLATESSHELLS_NULL_POINTER: i32 = 2;
/// Kind: the library had an internal error (a panic).
pub const RM_PLATESSHELLS_PANIC: i32 = 3;
/// Kind: an error the library does not know.
pub const RM_PLATESSHELLS_UNKNOWN_ERROR: i32 = 4;

/// Detail bit: `expected` is set.
pub const RM_PLATESSHELLS_DETAIL_EXPECTED: u32 = 1;
/// Detail bit: `found` is set.
pub const RM_PLATESSHELLS_DETAIL_FOUND: u32 = 2;
/// Detail bit: `index` is set.
pub const RM_PLATESSHELLS_DETAIL_INDEX: u32 = 4;
/// Detail bit: `expected_value` is set.
pub const RM_PLATESSHELLS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Detail bit: `found_value` is set.
pub const RM_PLATESSHELLS_DETAIL_FOUND_VALUE: u32 = 16;

/// The error detail that the caller owns. A function writes the whole struct once.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPlatesshellsErrorDetail {
    /// The return code of the call.
    pub code: i32,
    /// The `RM_PLATESSHELLS_DETAIL_*` bits of the number fields that are set.
    pub set: u32,
    /// A count that the core expected.
    pub expected: u64,
    /// A count that the core found.
    pub found: u64,
    /// An index.
    pub index: u64,
    /// A value that the core expected.
    pub expected_value: f64,
    /// A value that the core found.
    pub found_value: f64,
    /// The name of the faulty argument, 0 terminated.
    pub field: [c_char; 32],
    /// A short text, 0 terminated.
    pub reason: [c_char; 128],
}

/// A plate for the C functions: the Young modulus, the thickness and the Poisson ratio.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPlatesshellsPlate<T> {
    /// Young modulus.
    pub e: T,
    /// Thickness.
    pub h: T,
    /// Poisson ratio.
    pub nu: T,
}

/// The five results of a solid round plate load: deflection, slope, radial and tangential moment, shear.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmPlatesshellsResult5<T> {
    /// Deflection.
    pub w: T,
    /// Slope.
    pub slope: T,
    /// Radial bending moment.
    pub mr: T,
    /// Tangential bending moment.
    pub mt: T,
    /// Shear force.
    pub shear: T,
}

/// A fault: the code and the texts of the detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}

/// The code of an error: the kind, plus `256 * (position + 1)` when a parameter name matches.
/// `params[k]` holds the core error names of C parameter `k`.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let at = params.iter().position(|p| p.contains(name));
            code_at(RM_PLATESSHELLS_INVALID_INPUT, at)
        }
        _ => RM_PLATESSHELLS_UNKNOWN_ERROR,
    }
}

fn code_at(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| p.checked_add(1))
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// The fault of a core error.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let code = error_code(e, params);
    match e {
        Error::InvalidInput { name, reason } => Fault {
            code,
            field: name,
            reason,
        },
        _ => Fault {
            code,
            field: "",
            reason: "the library does not know this error",
        },
    }
}

fn fill<const N: usize>(dst: &mut [c_char; N], text: &str) {
    let mut n = text.len().min(N.saturating_sub(1));
    while !text.is_char_boundary(n) {
        n = n.saturating_sub(1);
    }
    for (d, s) in dst.iter_mut().zip(text.bytes().take(n)) {
        *d = c_char::from_ne_bytes([s]);
    }
}

impl Fault {
    /// The detail of this fault: texts cut at a character boundary to 31 and 127 bytes.
    #[must_use]
    pub fn detail(&self) -> RmPlatesshellsErrorDetail {
        let mut d = RmPlatesshellsErrorDetail {
            code: self.code,
            ..ZERO
        };
        fill(&mut d.field, self.field);
        fill(&mut d.reason, self.reason);
        d
    }
}

const ZERO: RmPlatesshellsErrorDetail = RmPlatesshellsErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};

fn null_fault(position: usize, field: &'static str) -> Fault {
    let code = code_at(RM_PLATESSHELLS_NULL_POINTER, Some(position));
    Fault {
        code,
        field,
        reason: "the pointer is null",
    }
}

/// Runs the core call; with `std` a panic gives the panic fault.
fn run<R>(f: impl FnOnce() -> Result<R, Fault>) -> Result<R, Fault> {
    #[cfg(feature = "std")]
    {
        let panic = Fault {
            code: RM_PLATESSHELLS_PANIC,
            field: "",
            reason: "the library had an internal error",
        };
        std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)).unwrap_or(Err(panic))
    }
    #[cfg(not(feature = "std"))]
    {
        f()
    }
}

/// Writes one output, once. Only the success path calls it.
trait Put {
    type Core;
    fn put(self, v: Self::Core);
}

impl<T> Put for *mut RmPlatesshellsResult5<T> {
    type Core = [T; 5];
    fn put(self, v: [T; 5]) {
        let [w, slope, mr, mt, shear] = v;
        let r = RmPlatesshellsResult5 {
            w,
            slope,
            mr,
            mt,
            shear,
        };
        // SAFETY: the caller of the exported function guarantees that a non-null pointer is valid
        // for one write; the macro checked that it is not null.
        unsafe { self.write(r) };
    }
}

/// Reads one input into the core value.
trait Take {
    type Core;
    fn take(self) -> Result<Self::Core, Error>;
}

macro_rules! take_scalar {
    ($($t:ty),*) => {$(impl Take for $t {
        type Core = $t;
        fn take(self) -> Result<$t, Error> { Ok(self) }
    })*};
}
take_scalar!(f64, f32);

impl Take for i32 {
    type Core = Edge;
    fn take(self) -> Result<Edge, Error> {
        match self {
            0 => Ok(Edge::SimplySupported),
            1 => Ok(Edge::Clamped),
            _ => Err(Error::InvalidInput {
                name: "edge",
                reason: "must be 0 or 1",
            }),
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

/// Writes the detail (all zero on success) and returns the code.
///
/// # Safety
/// `detail` is null or valid for one write.
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmPlatesshellsErrorDetail) -> i32 {
    let (code, d) = match result {
        Ok(()) => (RM_PLATESSHELLS_OK, ZERO),
        Err(f) => (f.code, f.detail()),
    };
    if !detail.is_null() {
        // SAFETY: not null, and valid for one write by the contract of this function.
        unsafe { detail.write(d) };
    }
    code
}

macro_rules! abi {
    (plate, $t:ty) => { *const RmPlatesshellsPlate<$t> };
    (edge, $t:ty) => { i32 };
    (scalar, $t:ty) => { $t };
    (out5, $t:ty) => { *mut RmPlatesshellsResult5<$t> };
}

macro_rules! null {
    (plate, $v:expr) => {
        $v.is_null()
    };
    (out5, $v:expr) => {
        $v.is_null()
    };
    ($k:ident, $v:expr) => {
        false
    };
}

macro_rules! names {
    (plate, $p:ident) => {
        &["e", "h", "nu"]
    };
    (edge, $p:ident) => {
        &["edge"]
    };
    (scalar, $p:ident) => {
        &[stringify!($p)]
    };
    (out5, $p:ident) => {
        &[]
    };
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
                Put::put($o, r);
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

/// The kind of a code: `code & 255`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_error_kind(code: i32) -> i32 {
    code & 255
}

/// The name of a kind as a static 0 terminated text; `unknown` for another value.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        RM_PLATESSHELLS_OK => c"ok",
        RM_PLATESSHELLS_INVALID_INPUT => c"invalid_input",
        RM_PLATESSHELLS_NULL_POINTER => c"null_pointer",
        RM_PLATESSHELLS_PANIC => c"panic",
        RM_PLATESSHELLS_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

static VERSION_Z: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");

/// The version of the library as a static 0 terminated text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_platesshells_version() -> *const c_char {
    VERSION_Z.as_ptr().cast::<c_char>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr::{null, null_mut};
    use core::str::FromStr;
    use std::ffi::CStr;

    fn text(s: &[c_char]) -> String {
        let bytes: Vec<u8> = s
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).unwrap()
    }

    /// The edge, the six inputs and the error name of the first fixture row that is valid (`bad`
    /// false) or has an `InvalidInput` error (`bad` true).
    fn fixture<T: FromStr>(file: &str, bad: bool) -> (i32, Vec<T>, String)
    where
        T::Err: core::fmt::Debug,
    {
        for line in file.lines().filter(|l| l.starts_with("circular_uniform\t")) {
            let c: Vec<&str> = line.split('\t').collect();
            if (c[5] != "-") != bad || c[4] != "0" {
                continue;
            }
            let args = c[3].split(',').map(|v| v.parse::<T>().unwrap()).collect();
            return (
                i32::from(c[1] == "clamped"),
                args,
                c[5].replace("InvalidInput:", ""),
            );
        }
        panic!("no row");
    }

    macro_rules! tests_for {
        ($m:ident, $t:ty, $f:ident, $file:literal) => {
            mod $m {
                use super::*;

                type R = RmPlatesshellsResult5<$t>;
                const NAN: R = R {
                    w: 9.0,
                    slope: 9.0,
                    mr: 9.0,
                    mt: 9.0,
                    shear: 9.0,
                };

                fn call(
                    edge: i32,
                    v: &[$t],
                    out: *mut R,
                    d: *mut RmPlatesshellsErrorDetail,
                ) -> i32 {
                    let p = RmPlatesshellsPlate {
                        e: v[0],
                        h: v[1],
                        nu: v[2],
                    };
                    // SAFETY: the pointers are valid or null, as the function allows.
                    unsafe { $f(&raw const p, edge, v[3], v[4], v[5], out, d) }
                }

                #[test]
                fn bits_of_the_core() {
                    let (edge, v, _) = fixture::<$t>(include_str!($file), false);
                    let plate = Plate::new(v[0], v[1], v[2]).unwrap();
                    let e = if edge == 1 {
                        Edge::Clamped
                    } else {
                        Edge::SimplySupported
                    };
                    let core = circular_uniform(&plate, e, v[3], v[4], v[5]).unwrap();
                    let mut out = NAN;
                    let mut d = ZERO;
                    assert_eq!(call(edge, &v, &raw mut out, &raw mut d), 0);
                    let got = [out.w, out.slope, out.mr, out.mt, out.shear];
                    for (g, c) in got.iter().zip(core) {
                        assert_eq!(g.to_bits(), c.to_bits());
                    }
                    assert_eq!(d, ZERO);
                }

                #[test]
                fn error_code_field_reason_and_no_output() {
                    let (edge, v, name) = fixture::<$t>(include_str!($file), true);
                    let pos = match name.as_str() {
                        "e" | "h" | "nu" => 0,
                        "a" => 2,
                        "q" => 3,
                        _ => 4,
                    };
                    let mut out = NAN;
                    let mut d = ZERO;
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
                    let mut d = ZERO;
                    let code = call(edge, &v, null_mut(), &raw mut d);
                    assert_eq!(code, 2 + 256 * 6);
                    assert_eq!(text(&d.field), "out");
                    assert_eq!(text(&d.reason), "the pointer is null");
                    assert_eq!(call(edge, &v, null_mut(), null_mut()), code);
                    let mut out = NAN;
                    // SAFETY: a null input pointer is allowed and gives the code of position 0.
                    let c = unsafe { $f(null(), edge, v[3], v[4], v[5], &raw mut out, &raw mut d) };
                    assert_eq!(c, 2 + 256);
                    assert_eq!(text(&d.field), "plate");
                    assert_eq!(out, NAN);
                }
            }
        };
    }
    tests_for!(
        f64_fns,
        f64,
        rm_platesshells_circular_uniform,
        "../../tests/fixtures/cases.tsv"
    );
    tests_for!(
        f32_fns,
        f32,
        rm_platesshells_circular_uniform_f32,
        "../../tests/fixtures/cases_f32.tsv"
    );

    #[test]
    fn layouts() {
        assert_eq!(size_of::<RmPlatesshellsErrorDetail>(), 208);
        let o = [
            offset_of!(RmPlatesshellsErrorDetail, code),
            offset_of!(RmPlatesshellsErrorDetail, set),
            offset_of!(RmPlatesshellsErrorDetail, expected),
            offset_of!(RmPlatesshellsErrorDetail, found),
            offset_of!(RmPlatesshellsErrorDetail, index),
            offset_of!(RmPlatesshellsErrorDetail, expected_value),
            offset_of!(RmPlatesshellsErrorDetail, found_value),
            offset_of!(RmPlatesshellsErrorDetail, field),
            offset_of!(RmPlatesshellsErrorDetail, reason),
        ];
        assert_eq!(o, [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!(size_of::<RmPlatesshellsResult5<f64>>(), 40);
        assert_eq!(size_of::<RmPlatesshellsResult5<f32>>(), 20);
        assert_eq!(offset_of!(RmPlatesshellsResult5<f64>, shear), 32);
        assert_eq!(size_of::<RmPlatesshellsPlate<f32>>(), 12);
    }

    #[test]
    fn fixed_functions_and_texts() {
        assert_eq!(rm_platesshells_error_kind(2 + 256 * 6), 2);
        let name = |k| {
            // SAFETY: the function returns a pointer to a static 0 terminated text.
            let c = unsafe { CStr::from_ptr(rm_platesshells_error_kind_name(k)) };
            c.to_str().unwrap()
        };
        assert_eq!(name(1), "invalid_input");
        assert_eq!(name(77), "unknown");
        // SAFETY: the function returns a pointer to a static 0 terminated text.
        let v = unsafe { CStr::from_ptr(rm_platesshells_version()) };
        assert_eq!(v.to_str().unwrap(), ricemath_plates_shells::VERSION);
        let field = "é".repeat(40).leak();
        let long = Fault {
            code: 1,
            field,
            reason: "r",
        };
        assert_eq!(text(&long.detail().field).len(), 30);
    }
}
