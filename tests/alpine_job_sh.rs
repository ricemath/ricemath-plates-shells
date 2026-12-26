//! Checks that the script of the Alpine job in release-ci.yml is POSIX sh text: the job runs it with `sh -eu -c`,
//! so a bash array such as `crates=(...)` is a syntax error there.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const WORKFLOW: &str = include_str!("../.github/workflows/release-ci.yml");
const MARKER: &str = "LIB_MUSL_IMAGE\" sh -eu -c '";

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
    let script = alpine_script(WORKFLOW)?;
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
    let script = alpine_script(WORKFLOW)?;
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
