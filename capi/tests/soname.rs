//! Linux: the shared library carries its SONAME, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_plates_shells_capi.so";

/// The target folder: CARGO_TARGET_DIR, or the workspace `target/` folder.
fn target_base() -> PathBuf {
    match env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../target"),
    }
}

/// The places of the library, in the order of the search: the profile folder, the folder of the
/// target triple, then `release/` in the same two forms.
fn candidates(base: &Path, profile: &str, triple: Option<&str>) -> Vec<PathBuf> {
    let mut found = vec![base.join(profile).join(SHORT_NAME)];
    if let Some(t) = triple {
        found.push(base.join(t).join(profile).join(SHORT_NAME));
    }
    found.push(base.join("release").join(SHORT_NAME));
    if let Some(t) = triple {
        found.push(base.join(t).join("release").join(SHORT_NAME));
    }
    found
}

/// Builds the cdylib into the workspace target folder (on the build machine only), then returns
/// the first place of the library that exists. `None` means that the library is absent on a musl
/// system or on a system other than the build machine: the caller then ends the test.
fn shared_library() -> Result<Option<PathBuf>, std::io::Error> {
    let exe = env::current_exe()?;
    let profile_dir = exe
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| std::io::Error::other("no profile folder of the test"))?;
    let profile = profile_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("debug")
        .to_string();
    let base = target_base();
    let base = fs::canonicalize(&base).unwrap_or(base);
    // A test built for a target triple lies in target/<triple>/<profile>/deps.
    let triple = profile_dir
        .parent()
        .filter(|p| p.parent() == Some(base.as_path()))
        .and_then(Path::file_name)
        .and_then(|n| n.to_str())
        .map(str::to_string);
    let cross = triple.is_some();
    let musl = cfg!(target_env = "musl");
    if !cross {
        let mut build = Command::new(env!("CARGO"));
        build.args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-plates-shells-capi",
        ]);
        if profile == "release" {
            build.arg("--release");
        }
        let built = build.status().map(|s| s.success()).unwrap_or(false);
        if !built && !musl {
            return Err(std::io::Error::other("cargo build of the cdylib failed"));
        }
    }
    let found = candidates(&base, &profile, triple.as_deref())
        .into_iter()
        .find(|p| p.is_file());
    if found.is_some() || (!musl && !cross) {
        return found.map(Some).ok_or_else(|| {
            std::io::Error::other(format!("missing {SHORT_NAME} in {}", base.display()))
        });
    }
    println!("skipped: no shared library ({SHORT_NAME}) on this system (musl or not the build machine)");
    Ok(None)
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
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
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
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    let dir = env::temp_dir().join(format!("soname-link-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let source = dir.join("main.c");
    fs::write(&source, "int main(void) { return 0; }\n")?;
    let exe = dir.join("main");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        // The program uses no symbol of the library: keep the NEEDED entry that the linker would drop.
        .arg("-Wl,--no-as-needed")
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
        needed
            .iter()
            .any(|line| line.ends_with(&format!("[{SHORT_NAME}]"))),
        "NEEDED list lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|line| !line.contains('/')),
        "NEEDED list has a folder: {needed:?}"
    );
    fs::remove_dir_all(&dir)?;
    Ok(())
}
