//! Offline checks for C archive packaging and release permissions.

use std::fs;
use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn workflow() -> Result<String, std::io::Error> {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
}

fn valid(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let pinned = text
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- uses:")
                .or_else(|| line.trim().strip_prefix("uses:"))
        })
        .all(|action| {
            action.split_once('@').is_some_and(|(_, tail)| {
                tail.split_whitespace().next().is_some_and(|sha| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            })
        });
    pinned
        && build.contains("tags: ['v*', 'c-v*']")
        && build.contains("  workflow_dispatch:\n")
        && build.contains("permissions:\n  contents: read\n")
        && build.contains("fail-fast: false")
        && TARGETS.iter().all(|target| build.contains(target))
        && build.contains("cargo build --offline --locked --release")
        && build.contains("ricemath_platesshells.h")
        && build.contains("LICENSE-MIT LICENSE-APACHE NOTICE")
        && release
            .lines()
            .filter(|line| line.starts_with("    if:"))
            .eq([RELEASE_IF])
        && release.contains("    needs: build\n")
        && release.contains("    permissions:\n      contents: write\n")
        && release.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release.contains("sha256sum -c SHA256SUMS.txt")
        && release.contains("gh release upload")
        && !build.contains("gh release")
        && !build.contains("contents: write")
}

#[test]
fn tag_pushes_build_five_targets_and_release_verified_archives() -> Result<(), std::io::Error> {
    assert!(valid(&workflow()?));
    Ok(())
}

#[test]
fn manual_release_and_missing_action_pin_are_rejected() -> Result<(), std::io::Error> {
    let text = workflow()?;
    assert!(valid(&text));
    for condition in [
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!valid(&text.replace(RELEASE_IF, condition)));
    }
    for line in text
        .lines()
        .filter(|line| line.trim().starts_with("- uses:"))
    {
        let Some((action, _)) = line.split_once('@') else {
            return Err(std::io::Error::other("missing action pin"));
        };
        assert!(!valid(&text.replace(line, &format!("{action}@main"))));
    }
    Ok(())
}

#[test]
fn page_explains_prebuilt_archives_and_checksum_verification() -> Result<(), std::io::Error> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-plates-shells/releases",
        "ricemath-plates-shells-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(text.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn matrix_has_ten_entries_with_levels_flags_and_count() -> Result<(), std::io::Error> {
    let text = workflow()?;
    let (build, release) = text
        .split_once("\n  release:\n")
        .ok_or_else(|| std::io::Error::other("no release job"))?;
    let entries = build.matches("            level: ").count();
    assert_eq!(entries, 10);
    assert_eq!(build.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(build.matches(&format!("level: {level}")).count(), 2);
    }
    assert!(build.contains("target: aarch64-pc-windows-msvc"));
    assert!(build.contains("os: windows-11-arm"));
    assert!(build.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(build.contains("RICEMATH_PLATES_SHELLS_LIB"));
    assert!(build.contains("built and not run"));
    assert!(release.contains("-eq 10"));
    assert!(!release.contains("-eq 5"));
    Ok(())
}

#[test]
fn page_lists_archive_table_with_normal_archive_first() -> Result<(), std::io::Error> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))?;
    let normal = text
        .find("| Normal (recommended)")
        .ok_or_else(|| std::io::Error::other("no normal row"))?;
    let v3 = text
        .find("-x86-64-v3")
        .ok_or_else(|| std::io::Error::other("no v3"))?;
    assert!(normal < v3);
    for required in [
        "aarch64-pc-windows-msvc",
        "x86-64-v4",
        "/lib64/ld-linux-x86-64.so.2 --help",
    ] {
        assert!(text.contains(required), "missing {required}");
    }
    Ok(())
}
