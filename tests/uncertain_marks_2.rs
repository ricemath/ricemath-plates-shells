//! Marks of the functions of task PLATES-UNCERTAIN-REST-2: no `to do` in the column `reason`.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 1] = [("levy_edges", "levy_edges_hydrostatic")];

#[test]
fn no_function_has_the_uncertain_mark_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs/number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms/ is absent; nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(dir.join(format!("{module}.tsv"))).unwrap();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line is absent"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
