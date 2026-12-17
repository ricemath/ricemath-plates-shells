//! Guard for the binding status of the series convergence helper (docs/expansion/x45-series-convergence-helper.md).
//! The wasm binding is deferred for these two functions (owner answer, rule R5(f)); this test fails
//! when the deferred list in the doc changes, or when the wasm crate starts to export one of them.

const DOC: &str = include_str!("../docs/expansion/x45-series-convergence-helper.md");
const WASM_LIB: &str = include_str!("../wasm/src/lib.rs");

/// The functions whose wasm binding is deferred. Keep equal to the doc line.
const DEFERRED_WASM: [&str; 2] = ["series_sum_st", "series_sum_aitken"];

#[test]
fn deferred_wasm_list_matches_the_doc() {
    let line = DOC
        .lines()
        .find(|l| l.starts_with("Deferred to wasm (not exported): "))
        .expect("the doc names the deferred wasm functions");
    let listed: Vec<&str> = line
        .trim_start_matches("Deferred to wasm (not exported): ")
        .trim_end_matches('.')
        .split(", ")
        .collect();
    assert_eq!(listed, DEFERRED_WASM.to_vec());
}

/// The functions whose MATLAB/Octave and Office.js bindings are deferred (owner answer, rule R5(f)).
const DEFERRED_OTHER: [&str; 2] = ["series_sum_st", "series_sum_aitken"];

fn listed_names(prefix: &str) -> Vec<String> {
    let line = DOC
        .lines()
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("the doc names the deferred functions: {prefix}"));
    line.trim_start_matches(prefix)
        .trim_end_matches('.')
        .split(", ")
        .map(str::to_owned)
        .collect()
}

#[test]
fn deferred_matlab_and_office_lists_match_the_doc() {
    let expected: Vec<String> = DEFERRED_OTHER.iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(
        listed_names("Deferred to MATLAB/Octave (not bound): "),
        expected
    );
    assert_eq!(
        listed_names("Deferred to Office.js (not bound): "),
        expected
    );
}

#[test]
fn wasm_crate_does_not_export_deferred_functions() {
    for name in DEFERRED_WASM {
        assert!(
            !WASM_LIB.contains(name),
            "wasm exports {name}; update the doc and this test"
        );
    }
}
