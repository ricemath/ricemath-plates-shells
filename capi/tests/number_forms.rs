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
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
