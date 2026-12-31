//! Page test: every C example of docs/c-api.md is compiled and run, and its output is compared with the page.
#![cfg(test)]

mod tool_present;

use core::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const LIB: &str = "libricemath_plates_shells_capi.a";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Find the static library of the C interface; build it when it is missing.
fn library(root: &Path) -> PathBuf {
    let target =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    for profile in ["release", "debug"] {
        let path = target.join(profile).join(LIB);
        if path.exists() {
            return path;
        }
    }
    let status = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-plates-shells-capi",
        ])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success(), "cargo build failed");
    let path = target.join("release").join(LIB);
    assert!(path.exists(), "no static library at {}", path.display());
    path
}

/// Return the pairs (c code, expected output) of the function sections and of the error example.
fn examples(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = page;
    while let Some(i) = rest.find("```c\n") {
        let after = &rest[i + 5..];
        let end = after.find("\n```").unwrap();
        let code = &after[..end];
        let tail = &after[end + 4..];
        rest = tail;
        if !code.contains("printf(") {
            continue;
        }
        let text = tail.trim_start().strip_prefix("```text\n").unwrap();
        let stop = text.find("\n```").unwrap();
        out.push((code.to_string(), text[..stop].to_string()));
    }
    out
}

#[test]
#[cfg(unix)]
fn c_examples_of_the_page_print_the_text_of_the_page() {
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let functions = page.split("\n## Functions\n").nth(1).unwrap();
    let section = functions.split("\n## Number types\n").next().unwrap();
    let mut pairs = examples(section);
    let number_types = page.split("\n## Number types\n").nth(1).unwrap();
    pairs.extend(examples(
        number_types.split("\n## Threads\n").next().unwrap(),
    ));
    assert!(
        pairs.len() >= 20,
        "19 functions and one failed call, found {}",
        pairs.len()
    );
    let mut program = String::from(
        "#include <stdio.h>\n#include \"ricemath_platesshells.h\"\nint main(void) {\n",
    );
    let mut expected = Vec::new();
    for (code, out) in &pairs {
        let _ = writeln!(program, "{{\n{code}\n}}");
        expected.extend(out.lines().map(str::to_string));
    }
    program.push_str("  return 0;\n}\n");
    let dir = std::env::temp_dir().join(format!("capi-page-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let source = dir.join("page.c");
    let binary = dir.join("page");
    fs::write(&source, program).unwrap();
    let lib = library(&root);
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("capi/include"))
        .arg(&source)
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&binary).output().unwrap();
    assert!(run.status.success());
    let got: Vec<String> = String::from_utf8_lossy(&run.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(got, expected);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_page_lists_each_numeric_function_of_the_header() {
    let root = root();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_platesshells.h")).unwrap();
    for line in header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_platesshells_"))
    {
        let name = line["int32_t ".len()..].split('(').next().unwrap();
        if name.ends_with("_f32")
            || name.ends_with("_ratio")
            || name.ends_with("_i64")
            || name == "rm_platesshells_error_kind"
        {
            continue;
        }
        let short = &name["rm_platesshells_".len()..];
        assert!(
            page.contains(&format!("\n### `{short}`\n")),
            "no section for {name}"
        );
        assert!(
            page.contains(line),
            "the declaration of {name} is not on the page"
        );
    }
}
