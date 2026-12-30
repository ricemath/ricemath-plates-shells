//! Runs the self-test of tools/gate_scope.py (the rules that leave out the steps of the languages
//! a review does not touch). The crate package has no tools/, so the test passes with a message
//! when python3 or the file is not there.

#[test]
fn gate_scope_self_test_passes() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = std::process::Command::new("python3")
        .arg("--version")
        .output();
    if python.map(|o| !o.status.success()).unwrap_or(true) {
        eprintln!("gate_scope self-test skipped: python3 is not installed");
        return;
    }
    let out = std::process::Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .output()
        .expect("run python3 tools/gate_scope.py --self-test");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
