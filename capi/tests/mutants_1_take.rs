//! Regression tests for C edge conversion and observable error details.
use core::ffi::c_char;
use core::ptr::null_mut;
use ricemath_plates_shells::{Edge, Error, Plate, circular_uniform};
use ricemath_plates_shells_capi as ffi;

fn empty_detail() -> ffi::RmPlatesshellsErrorDetail {
    ffi::fault_of(
        &Error::InvalidInput {
            name: "edge",
            reason: "must be 0 or 1",
        },
        &[&[], &["edge"]],
    )
    .detail()
}

fn bytes(text: &[c_char]) -> Vec<u8> {
    text.iter().map(|c| c.to_ne_bytes()[0]).collect()
}

macro_rules! edge_test {
    ($name:ident, $t:ty, $call:ident) => {
        // Given both C edge values and their neighbours, when called at the centre and rim,
        // then the exports match core output bits or report the exact edge fault.
        #[test]
        fn $name() -> Result<(), Error> {
            let plate = Plate::<$t>::new(200.0, 0.25, 0.3)?;
            let input = ffi::RmPlatesshellsPlate {
                e: plate.e,
                h: plate.h,
                nu: plate.nu,
            };
            let mut detail = empty_detail();
            for (edge, support) in [(0, Edge::SimplySupported), (1, Edge::Clamped)] {
                for radius in [0.0, 1.0] {
                    let mut out = ffi::RmPlatesshellsResult5 {
                        w: -17.0,
                        slope: -17.0,
                        mr: -17.0,
                        mt: -17.0,
                        shear: -17.0,
                    };
                    let expected = circular_uniform(&plate, support, 1.0, 2.0, radius)?;
                    // SAFETY: input is readable; out and detail are writable, disjoint structs.
                    let code = unsafe {
                        ffi::$call(&input, edge, 1.0, 2.0, radius, &mut out, &mut detail)
                    };
                    assert_eq!(code, 0);
                    assert_eq!(ffi::rm_platesshells_error_kind(code), 0);
                    assert_eq!(detail.code, 0);
                    assert_eq!(detail.set, 0);
                    assert_eq!((detail.expected, detail.found, detail.index), (0, 0, 0));
                    assert_eq!(detail.expected_value.to_bits(), 0);
                    assert_eq!(detail.found_value.to_bits(), 0);
                    assert_eq!(detail.field, [0; 32]);
                    assert_eq!(detail.reason, [0; 128]);
                    let actual = [out.w, out.slope, out.mr, out.mt, out.shear];
                    assert_eq!(actual.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                }
            }
            for edge in [-1, 2] {
                let sentinel = ffi::RmPlatesshellsResult5 {
                    w: -17.0,
                    slope: -17.0,
                    mr: -17.0,
                    mt: -17.0,
                    shear: -17.0,
                };
                let mut out = sentinel;
                let code =
                    // SAFETY: input is readable; out and detail are writable, disjoint structs.
                    unsafe { ffi::$call(&input, edge, 1.0, 2.0, 0.0, &mut out, &mut detail) };
                assert_eq!(code, 513);
                assert_eq!(ffi::rm_platesshells_error_kind(code), 1);
                assert_eq!(detail.code, code);
                assert_eq!(detail, empty_detail());
                assert_eq!(out, sentinel);
            }
            let mut out = ffi::RmPlatesshellsResult5 {
                w: -17.0,
                slope: -17.0,
                mr: -17.0,
                mt: -17.0,
                shear: -17.0,
            };
            // SAFETY: input and out are valid; a null detail is explicitly permitted.
            let code = unsafe { ffi::$call(&input, 1, 1.0, 2.0, 1.0, &mut out, null_mut()) };
            assert_eq!(code, 0);
            Ok(())
        }
    };
}

edge_test!(clamped_edge_f64, f64, rm_platesshells_circular_uniform);
edge_test!(clamped_edge_f32, f32, rm_platesshells_circular_uniform_f32);

// Given each defined kind and an unknown kind, when position bits are present,
// then both exported helpers return the exact kind and nul-terminated name.
#[test]
fn packed_kind_names() {
    for (kind, expected) in [
        (0, b"ok\0".as_slice()),
        (1, b"invalid_input\0".as_slice()),
        (2, b"null_pointer\0".as_slice()),
        (3, b"panic\0".as_slice()),
        (4, b"unknown_error\0".as_slice()),
        (255, b"unknown\0".as_slice()),
    ] {
        for position_bits in [0, 256, 65_536, -256] {
            let code = position_bits + kind;
            assert_eq!(ffi::rm_platesshells_error_kind(code), kind);
            // SAFETY: the helper returns a static nul-terminated string.
            let name =
                unsafe { core::ffi::CStr::from_ptr(ffi::rm_platesshells_error_kind_name(code)) };
            assert_eq!(name.to_bytes_with_nul(), expected);
        }
    }
}

// Given texts at and beyond the detail capacities, when copied,
// then complete UTF-8 characters fit and the final byte remains nul.
#[test]
fn detail_text_boundaries() {
    for (field_len, reason_len, suffix) in [(31, 127, ""), (30, 126, "é"), (29, 125, "éé")] {
        let field = format!("{}{}", "f".repeat(field_len), suffix);
        let reason = format!("{}{}", "r".repeat(reason_len), suffix);
        let fault = ffi::fault_of(
            &Error::InvalidInput {
                name: Box::leak(field.into_boxed_str()),
                reason: Box::leak(reason.into_boxed_str()),
            },
            &[],
        );
        let detail = fault.detail();
        let mut expected_field = vec![b'f'; field_len];
        let mut expected_reason = vec![b'r'; reason_len];
        if field_len == 29 {
            expected_field.extend_from_slice("é".as_bytes());
            expected_reason.extend_from_slice("é".as_bytes());
        }
        expected_field.resize(32, 0);
        expected_reason.resize(128, 0);
        assert_eq!(bytes(&detail.field), expected_field);
        assert_eq!(bytes(&detail.reason), expected_reason);
    }
}
