//! Checks that the Alpine job gives cargo a quoted path in each `--config` argument: the job script sits between
//! `sh -eu -c '` and a closing `'`, so a single quote inside the script would end it. Each `--config` word is run
//! through `sh` as the job runs it, and the value that cargo gets must be `patch.crates-io.ricemath-core.path="vendor/generated/num-core"`.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const MARKER: &str = "LIB_MUSL_IMAGE\" sh -eu -c '";
const EXPECTED: &str = "patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"";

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

/// Returns each `--config` word of the script as written, quotes and escapes kept.
fn config_words(script: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    for (at, _) in script.match_indices("--config ") {
        let rest = &script[at + "--config ".len()..];
        let mut chars = rest.char_indices();
        match chars.next() {
            Some((_, '"')) => {}
            _ => {
                return Err(
                    "a --config value of the Alpine script is not double-quoted".to_string()
                );
            }
        }
        let mut end = None;
        let mut escaped = false;
        for (i, c) in chars {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                end = Some(i + 1);
                break;
            }
        }
        let end = end.ok_or("a --config value of the Alpine script has no closing double quote")?;
        words.push(rest[..end].to_string());
    }
    if words.is_empty() {
        return Err("the Alpine script has no --config argument".to_string());
    }
    Ok(words)
}

#[test]
fn alpine_script_has_no_single_quote() -> Result<(), String> {
    let Some(text) = workflow()? else {
        return Ok(());
    };
    let script = alpine_script(&text)?;
    if script.contains('\'') {
        return Err(
            "the Alpine script holds a single quote, which ends its `sh -c` quote".to_string(),
        );
    }
    Ok(())
}

#[test]
fn alpine_config_values_reach_cargo_quoted() -> Result<(), String> {
    let Some(text) = workflow()? else {
        return Ok(());
    };
    let script = alpine_script(&text)?;
    let words = config_words(&script)?;
    if words.len() < 2 {
        return Err(format!(
            "expected a --config in both uses, found {}",
            words.len()
        ));
    }
    for word in words {
        // The job runs this word through `sh -c`; printf shows the value that cargo would get.
        let output = Command::new("sh")
            .arg("-c")
            .arg(format!("printf '%s' {word}"))
            .output()
            .map_err(|e| format!("sh could not run: {e}"))?;
        let got = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() || got != EXPECTED {
            return Err(format!(
                "--config {word} gives cargo `{got}`, not `{EXPECTED}`"
            ));
        }
    }
    Ok(())
}
