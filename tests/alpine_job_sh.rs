//! Checks that the script of the Alpine job in release-ci.yml is POSIX sh text: the job runs it with `sh -eu -c`,
//! so a bash array such as `crates=(...)` is a syntax error there.
//! The workflow is not in the crate package, so in the unpacked package the checks pass without reading it;
//! the repository run of `cargo test` checks it.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const MARKER: &str = "LIB_MUSL_IMAGE\" sh -eu -c '";

/// Reads the workflow of the repository; `None` when the crate package does not hold it.
fn workflow() -> Result<Option<String>, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release-ci.yml");
    match fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Returns the text between the `sh -eu -c '` of the Alpine job and the line that closes the quote.
fn alpine_script(workflow: &str) -> Result<String, String> {
    let start = workflow
        .find(MARKER)
        .ok_or("the Alpine job has no `sh -eu -c` script")?;
    let body = &workflow[start + MARKER.len()..];
    let end = body
        .find("\n            '")
        .ok_or("the Alpine script has no closing quote")?;
    Ok(body[..end].to_string())
}

#[test]
fn alpine_script_has_no_bash_array() -> Result<(), String> {
    let Some(text) = workflow()? else {
        return Ok(());
    };
    let script = alpine_script(&text)?;
    if script.contains("=(") {
        return Err("the Alpine script assigns a bash array".to_string());
    }
    if !script.contains("set -- ") {
        return Err("the Alpine script does not set the crate list with `set --`".to_string());
    }
    Ok(())
}

#[test]
fn alpine_script_passes_sh_syntax_check() -> Result<(), String> {
    let Some(text) = workflow()? else {
        return Ok(());
    };
    let script = alpine_script(&text)?;
    let path: PathBuf = std::env::temp_dir().join(format!("alpine-job-{}.sh", std::process::id()));
    fs::write(&path, script.as_bytes()).map_err(|e| e.to_string())?;
    let output = Command::new("sh").arg("-n").arg(&path).output();
    let _ = fs::remove_file(&path);
    let output = output.map_err(|e| format!("sh could not run: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "sh -n rejects the Alpine script: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}
