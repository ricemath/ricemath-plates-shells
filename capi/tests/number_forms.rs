//! The C number forms are generated from the shared index, with no uncovered entry.
use std::{path::Path, process::Command};

#[test]
fn number_form_inventory_is_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn exact_input_errors_preserve_output_and_report_the_argument() {
    use ricemath_plates_shells_capi::{
        RmPlatesshellsResult2, RmRatio, rm_platesshells_sphere_pressure_ratio,
    };
    let original = RmPlatesshellsResult2 {
        n_meridian: 17.0,
        n_hoop: 19.0,
    };
    let mut out = original;
    for value in [
        RmRatio { num: 1, den: 0 },
        RmRatio {
            num: 9_007_199_254_740_993,
            den: 1,
        },
        RmRatio {
            num: 18_014_398_509_481_986,
            den: 2,
        },
    ] {
        // SAFETY: out is writable, the optional detail is null.
        let code = unsafe {
            rm_platesshells_sphere_pressure_ratio(
                value,
                RmRatio { num: 2, den: 1 },
                &raw mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(code, 257);
        assert_eq!(out, original);
    }
    // SAFETY: a null output must be reported before inspecting invalid ratios.
    let code = unsafe {
        rm_platesshells_sphere_pressure_ratio(
            RmRatio { num: 1, den: 0 },
            RmRatio { num: 1, den: 0 },
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 770);
    // SAFETY: out is writable and the negative denominator is a valid exact input.
    let code = unsafe {
        rm_platesshells_sphere_pressure_ratio(
            RmRatio { num: -8, den: -2 },
            RmRatio { num: 2, den: 1 },
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        out,
        RmPlatesshellsResult2 {
            n_meridian: 4.0,
            n_hoop: 4.0
        }
    );
}

#[test]
fn values_above_the_float_range_are_refused() {
    use ricemath_plates_shells_capi::{RmPlatesshellsResult2, rm_platesshells_sphere_pressure_f32};
    let original = RmPlatesshellsResult2 {
        n_meridian: 17.0_f32,
        n_hoop: 19.0,
    };
    let mut out = original;
    let above = f64::from(f32::MAX) * 2.0;
    let narrowed = <f32 as ricemath_plates_shells::Float>::from_f64(above);
    assert!(narrowed.is_infinite());
    // SAFETY: out is writable; an infinite input must be refused.
    let code = unsafe {
        rm_platesshells_sphere_pressure_f32(narrowed, 2.0, &raw mut out, core::ptr::null_mut())
    };
    assert_eq!(code, 257);
    assert_eq!(out, original);
}
