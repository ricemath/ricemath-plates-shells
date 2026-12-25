//! Checks that the Kotlin page does not promise Android, and that the page checker's Android rule passes.

mod tool_present;

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn under_construction_kotlin_does_not_promise_android() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/under-construction.md"),
    )
    .expect("read under-construction.md");
    let kotlin = text
        .split("## Kotlin")
        .nth(1)
        .expect("Kotlin section")
        .split("\n## ")
        .next()
        .unwrap_or("");
    for sentence in kotlin.split(". ") {
        if sentence.contains("Android") {
            assert!(
                sentence.contains("not") || sentence.contains("no "),
                "Android promised without negation: {sentence}"
            );
        }
    }
}

#[test]
fn check_pages_android_rule_self_test_passes() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("run check_pages self-test");
    assert!(
        out.status.success(),
        "self-test failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}
