//! Checks that each release workflow defines the names it uses and installs the programs it calls.
//! The folder `.github/workflows` is not in the crate package: there the checks print a message and pass.
//! When the folder is present, an absent or wrong file fails the check.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

const SETUP_JAVA: &str = "actions/setup-java@";

/// Reads every workflow file as (name, text); `None` when the folder is absent.
fn workflows() -> Result<Option<Vec<(String, String)>>, String> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here: check skipped");
        return Ok(None);
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("yml" | "yaml")
        ) {
            let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            out.push((path.display().to_string(), text));
        }
    }
    if out.is_empty() {
        return Err("the workflows folder holds no workflow".to_string());
    }
    Ok(Some(out))
}

/// Splits a workflow into (job name, text) at the two-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = line.starts_with("jobs:");
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(job) = out.last_mut() {
            job.1.push_str(line);
            job.1.push('\n');
        }
    }
    out
}

/// Returns the `LIB_` names used in the text but not defined as `LIB_X:` keys.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
            let mut j = i + 4;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == '_')
            {
                j += 1;
            }
            let name: String = bytes[i..j].iter().collect();
            used.push((name, j));
            i = j;
        } else {
            i += 1;
        }
    }
    let mut missing = Vec::new();
    for (name, end) in used {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        let is_def_here = bytes.get(end) == Some(&':');
        if !defined && !is_def_here && !missing.contains(&name) {
            missing.push(name);
        }
    }
    missing
}

/// Position of the first line of the job that holds a word-bounded `program` call, outside comments.
fn first_use(job: &str, program: &str) -> Option<usize> {
    job.lines().position(|l| {
        let l = l.trim_start();
        !l.starts_with('#')
            && l.split(|c: char| {
                !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '/')
            })
            .any(|w| w == program)
    })
}

/// Checks one workflow and returns the faults found.
fn check(name: &str, text: &str) -> Vec<String> {
    let mut faults = Vec::new();
    for lib in undefined_lib_names(text) {
        faults.push(format!("{name}: the name {lib} is used and not defined"));
    }
    for (job, body) in jobs(text) {
        if body.contains("cpanm") && !(body.contains("PERL5LIB") && body.contains("GITHUB_ENV")) {
            faults.push(format!(
                "{name}: job {job} calls cpanm without PERL5LIB in GITHUB_ENV"
            ));
        }
        if let Some(use_at) = first_use(&body, "pytest") {
            let install_at = body
                .lines()
                .position(|l| l.contains("pip install") && l.contains("pytest"));
            if install_at.is_none_or(|i| i > use_at) {
                faults.push(format!(
                    "{name}: job {job} calls pytest and installs it in no earlier step"
                ));
            }
        }
        for program in ["javac", "java", "mvn"] {
            if let Some(use_at) = first_use(&body, program) {
                let setup_at = body.lines().position(|l| l.contains(SETUP_JAVA));
                if setup_at.is_none_or(|i| i > use_at) {
                    faults.push(format!(
                        "{name}: job {job} calls {program} without an earlier setup-java step"
                    ));
                }
            }
        }
        if body.contains("JAVA_HOME_") {
            faults.push(format!(
                "{name}: job {job} looks for a machine Java by name"
            ));
        }
    }
    faults
}

#[test]
fn workflows_define_and_install_what_they_use() -> Result<(), String> {
    let Some(all) = workflows()? else {
        return Ok(());
    };
    let faults: Vec<String> = all.iter().flat_map(|(n, t)| check(n, t)).collect();
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults.join("\n"))
    }
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let faults = check("w.yml", text);
    assert_eq!(
        faults,
        vec!["w.yml: the name LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn java_without_setup_and_cpanm_without_perl5lib_fail() {
    let text = "jobs:\n  j:\n    steps:\n      - run: mvn verify\n      - run: cpanm X\n";
    let faults = check("w.yml", text);
    assert_eq!(faults.len(), 2, "{faults:?}");
}

#[test]
fn pytest_installed_earlier_passes() {
    let ok = "jobs:\n  j:\n    steps:\n      - run: python -m pip install pytest\n      - run: python -m pytest -q\n";
    assert_eq!(check("w.yml", ok), Vec::<String>::new());
    let bad = "jobs:\n  j:\n    steps:\n      - run: python -m pytest -q\n";
    assert_eq!(check("w.yml", bad).len(), 1);
}
