//! Checks that every step of the wheel workflow that runs `maturin build` stages the licence files
//! first, and that every job that builds wheels checks them before the upload.

use std::fs;
use std::path::Path;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

/// Return a problem for each step that runs `maturin build` without the staging call first,
/// and for each job that runs `maturin build` without the licence check.
fn problems(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    // Jobs: a line with two spaces, a name and a colon; steps: a line with six spaces and "- ".
    let mut job = String::new();
    let mut job_name = String::new();
    let mut step = String::new();
    for line in text.lines() {
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && line
                .trim()
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '-' || c == ':');
        if is_job {
            close_job(&mut found, &job_name, &job);
            job = String::new();
            job_name = line.trim().trim_end_matches(':').to_string();
            step.clear();
            continue;
        }
        if line.starts_with("      - ") {
            close_step(&mut found, &job_name, &step);
            step.clear();
        }
        step.push_str(line);
        step.push('\n');
        job.push_str(line);
        job.push('\n');
    }
    close_step(&mut found, &job_name, &step);
    close_job(&mut found, &job_name, &job);
    found
}

fn close_step(found: &mut Vec<String>, job: &str, step: &str) {
    if let Some(build) = step.find("maturin build") {
        let staged = step.find(STAGE).is_some_and(|at| at < build);
        if !staged {
            found.push(format!(
                "job {job}: a step runs maturin build without {STAGE} first"
            ));
        }
    }
}

fn close_job(found: &mut Vec<String>, job: &str, text: &str) {
    if text.contains("maturin build") && !text.contains(CHECK) {
        found.push(format!(
            "job {job}: builds wheels without {CHECK} before the upload"
        ));
    }
}

fn workflow() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    fs::read_to_string(path).expect("read wheels.yml")
}

#[test]
fn every_maturin_build_step_stages_the_licence_files_first() {
    let text = workflow();
    assert!(
        text.matches("maturin build").count() >= 3,
        "expected the three wheel build steps"
    );
    let found: Vec<String> = problems(&text)
        .into_iter()
        .filter(|p| p.contains(STAGE))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_wheel_job_checks_its_wheels_before_the_upload() {
    let text = workflow();
    let found: Vec<String> = problems(&text)
        .into_iter()
        .filter(|p| p.contains(CHECK))
        .collect();
    assert!(found.is_empty(), "{found:?}");
    assert!(
        text.matches(CHECK).count() >= 2,
        "the wheel and free-threaded jobs check"
    );
}

#[test]
fn a_changed_copy_without_the_staging_call_is_refused() {
    let text = workflow();
    let line = format!("bash {STAGE}");
    assert!(
        text.contains(&line),
        "the workflow stages the licence files"
    );
    let changed = text.replacen(&format!("{line}\n"), "", 1);
    let found = problems(&changed);
    assert!(found.iter().any(|p| p.contains(STAGE)), "{found:?}");
}

#[test]
fn a_changed_copy_without_the_check_is_refused() {
    let text = workflow();
    let changed = text.replace(CHECK, "tools/python/none.py");
    let found = problems(&changed);
    assert!(found.iter().any(|p| p.contains(CHECK)), "{found:?}");
}
