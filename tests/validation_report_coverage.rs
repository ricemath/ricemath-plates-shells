//! Every documented function is in the validation report or in `NOT_IN_REPORT` with a reason.

use std::fs;
use std::path::Path;

/// Documented functions that have no reference rows in the report, each with the reason.
/// A name here must not be in the report. A function with an "open fault" goes here too.
const NOT_IN_REPORT: [(&str, &str); 5] = [
    (
        "series_sum_st",
        "helper; checked with closed-form sums in tests/convergence.rs, no reference rows",
    ),
    (
        "series_sum_aitken",
        "helper; checked with closed-form sums in tests/convergence.rs, no reference rows",
    ),
    (
        "sphere_pressure_batch",
        "lanes equal the scalar function in bits (tests/batch.rs); no rows of its own",
    ),
    (
        "cylinder_pressure_batch",
        "lanes equal the scalar function in bits (tests/batch.rs); no rows of its own",
    ),
    ("batch_kernel", "reports the kernel name; no numeric result"),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The functions with a `### ` heading in `docs/pages/functions.md`.
fn documented() -> Vec<String> {
    let text = fs::read_to_string(root().join("docs/pages/functions.md")).expect("read page");
    text.lines()
        .filter_map(|l| l.strip_prefix("### `"))
        .filter_map(|l| l.split('`').next())
        .map(|n| if n == "Plate::new" { "plate" } else { n }.to_string())
        .collect()
}

/// The function names in `docs/validation-report.json`.
fn reported() -> Vec<String> {
    let text = fs::read_to_string(root().join("docs/validation-report.json")).expect("report");
    let mut names: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("{\"function\":\""))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect();
    names.dedup();
    names
}

/// The names that are documented but neither reported nor listed, and the listed names that
/// are reported (and so must leave the list).
fn faults(docs: &[String], report: &[String], list: &[(&str, &str)]) -> Vec<String> {
    let mut out = Vec::new();
    for name in docs {
        let listed = list.iter().find(|(n, _)| n == name);
        match (report.contains(name), listed) {
            (false, None) => out.push(format!("{name}: not in the report or NOT_IN_REPORT")),
            (false, Some((_, why))) if why.trim().is_empty() => {
                out.push(format!("{name}: NOT_IN_REPORT has no reason"));
            }
            (true, Some(_)) => out.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            _ => {}
        }
    }
    for (name, _) in list {
        if !docs.iter().any(|d| d == name) {
            out.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
    }
    out
}

#[test]
fn given_documented_functions_when_compared_then_each_is_reported_or_listed() {
    let bad = faults(&documented(), &reported(), &NOT_IN_REPORT);
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn given_the_eight_new_functions_when_read_then_each_is_in_the_report() {
    let report = reported();
    for name in [
        "annular_ring",
        "annular_uniform_edges",
        "circular_offcentre",
        "levy_edges_hydrostatic",
        "levy_edges_point",
        "levy_edges_uniform",
    ] {
        assert!(report.iter().any(|r| r == name), "{name}");
    }
}

#[test]
fn given_a_missing_or_double_entry_when_checked_then_it_is_a_fault() {
    let docs = ["a".to_string(), "b".to_string(), "c".to_string()];
    let report = ["a".to_string(), "c".to_string()];
    let none = faults(&docs, &report, &[("b", "reason")]);
    assert!(none.is_empty(), "{none:?}");
    assert_eq!(faults(&docs, &report, &[]).len(), 1);
    assert_eq!(faults(&docs, &report, &[("b", " ")]).len(), 1);
    assert_eq!(faults(&docs, &report, &[("a", "x"), ("b", "y")]).len(), 1);
}
