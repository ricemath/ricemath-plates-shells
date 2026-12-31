//! Exact input numbers: the pair (1, 3) and the `Fraction` 1/3 are equal, and 2^53 + 1 is refused as `f64`.

use ricemath_plates_shells::{ExactNumber, Fraction};

#[test]
fn pair_one_third_equals_fraction_one_third() {
    let pair = (1_i64, 3_i64).to_fraction();
    let fraction = Fraction::new(1, 3);
    assert!(pair.is_some());
    assert_eq!(pair, fraction);
}

#[test]
fn integer_two_pow_53_plus_one_is_refused_as_f64() {
    let n = (1_i64 << 53) + 1;
    assert_eq!(n.to_f64(), None);
    assert_eq!(n.to_fraction(), Some(Fraction::from_int(i128::from(n))));
}

// Given exact inputs, when a root ratio form is called, then it succeeds with the plain result bits.
#[test]
fn given_integer_and_ratio_inputs_when_called_then_plain_bits_and_errors() {
    use ricemath_plates_shells::{Error, sphere_pressure, sphere_pressure_ratio};

    let plain = sphere_pressure(1.0 / 3.0, 2.0).unwrap();
    let fraction = Fraction::new(1, 3).unwrap();
    for value in [
        sphere_pressure_ratio((1_i32, 3_i32), 2_i32).unwrap(),
        sphere_pressure_ratio(fraction, 2_i64).unwrap(),
    ] {
        assert_eq!(value.map(f64::to_bits), plain.map(f64::to_bits));
    }
    assert_eq!(sphere_pressure_ratio(-4_i32, 2_i64).unwrap(), [-4.0, -4.0]);
    assert!(matches!(
        sphere_pressure_ratio((1_i64, 0_i64), 2_i32),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        sphere_pressure_ratio((1_i64 << 53) + 1, 2_i32),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        sphere_pressure_ratio(1_i32, 0_i64),
        Err(Error::InvalidInput { name: "radius", .. })
    ));
}

// Given the inventories, when checked, then every listed form is current and has no unresolved cell.
#[test]
fn given_number_form_lists_when_checked_then_complete_and_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        println!("SKIPPED: number-form tools or inventories are absent from this package");
        return;
    }
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .expect("run number-form consistency check");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

// Given generated and hand-written declarations, when readers run, then only generated forms are omitted.
#[test]
fn given_generated_forms_when_readers_run_then_plain_checks_remain_strict() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("SKIPPED: documentation reader tools are absent from this package");
        return;
    }
    let script = r#"
import runpy
import tempfile
from pathlib import Path

docs = runpy.run_path('tools/lint/check_fn_docs.py')
pages = runpy.run_path('tools/check_pages.py')
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    (root / 'src/generated').mkdir(parents=True)
    (root / 'src/generated/forms.rs').write_text(
        'pub fn solve_ratio() {}\npub fn solve_f32() {}\n', encoding='utf-8')
    (root / 'src/plain.rs').write_text(
        'pub fn handmade_ratio() {}\npub fn handmade_f32() {}\n', encoding='utf-8')
    (root / 'src/lib.rs').write_text(
        'pub use plain::{handmade_ratio, handmade_f32, solve_ratio, solve_f32};\n',
        encoding='utf-8')
    faults, count = docs['check'](root)
    assert count == 2, (count, faults)
    assert len(faults) == 2, faults
    assert all('handmade_' in fault for fault in faults), faults
    assert pages['crate_functions'](root) == ['handmade_f32', 'handmade_ratio']
"#;
    let out = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .expect("run documentation reader regression");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
