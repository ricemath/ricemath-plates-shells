//! Exact number inputs and checks for number form inventory completeness.

use ricemath_plates_shells::{ExactNumber, Fraction};

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64;
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &std::path::Path, args: &[&str]) -> (bool, String) {
    let run = std::process::Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/gen_number_forms.py"))
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !std::process::Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
        || !here.join("tools").is_dir()
    {
        return;
    }
    let root = std::env::temp_dir().join(format!("number-forms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    std::fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    std::fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    std::fs::remove_dir_all(&root).unwrap();
}
