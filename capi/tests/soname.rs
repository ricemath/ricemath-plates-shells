//! Linux: the shared library carries its SONAME, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SHORT_NAME: &str = "libricemath_plates_shells_capi.so";

/// Builds the cdylib into the target folder of this test run, then returns its path.
/// The test binary is in `<target>/<profile>/deps`, so the profile is the parent of `deps`.
fn shared_library() -> Result<PathBuf, std::io::Error> {
    let exe = env::current_exe()?;
    let profile = exe
        .parent()
        .and_then(|deps| deps.parent())
        .ok_or_else(|| std::io::Error::other("no profile folder"))?
        .to_path_buf();
    let target = profile
        .parent()
        .ok_or_else(|| std::io::Error::other("no target folder"))?
        .to_path_buf();
    let mut build = Command::new(env!("CARGO"));
    build
        .args(["build", "--offline", "--locked", "-p", "ricemath-plates-shells-capi"])
        .env("CARGO_TARGET_DIR", &target);
    if profile.file_name().is_some_and(|name| name == "release") {
        build.arg("--release");
    }
    if !build.status()?.success() {
        return Err(std::io::Error::other("cargo build of the cdylib failed"));
    }
    let path = profile.join(SHORT_NAME);
    if path.is_file() {
        Ok(path)
    } else {
        Err(std::io::Error::other(format!("missing {}", path.display())))
    }
}

/// The list of `Library ...` entries of the dynamic section, as `readelf -d` prints them.
fn readelf_dynamic(path: &PathBuf) -> Result<String, std::io::Error> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err(std::io::Error::other("readelf -d failed"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn shared_library_has_soname_short_name() -> Result<(), std::io::Error> {
    let lib = shared_library()?;
    let text = readelf_dynamic(&lib)?;
    let soname = text
        .lines()
        .find_map(|line| line.split_once("Library soname: [").map(|(_, rest)| rest))
        .and_then(|rest| rest.strip_suffix(']'))
        .ok_or_else(|| std::io::Error::other("no SONAME"))?;
    assert_eq!(soname, SHORT_NAME);
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), std::io::Error> {
    let lib = shared_library()?;
    let dir = env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let source = dir.join("main.c");
    fs::write(&source, "int main(void) { return 0; }\n")?;
    let exe = dir.join("main");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()?;
    assert!(status.success(), "cc failed");
    let text = readelf_dynamic(&exe)?;
    let needed: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .collect();
    assert!(
        needed.iter().any(|line| line.ends_with(&format!("[{SHORT_NAME}]"))),
        "NEEDED list lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|line| !line.contains('/')),
        "NEEDED list has a folder: {needed:?}"
    );
    fs::remove_dir_all(&dir)?;
    Ok(())
}
