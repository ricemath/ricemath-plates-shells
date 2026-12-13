//! Checks that README.md (the crates.io page) is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given the README, when read, then the crate name is the title and an introduction follows it.
#[test]
fn readme_starts_with_crate_name_and_description() -> Result<(), &'static str> {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-plates-shells"));
    let languages = lines.find(|line| line.starts_with("**Languages:**"));
    assert!(languages.is_some(), "missing Languages line");
    let install = heading_position("## Install").ok_or("missing Install")?;
    let intro = README
        .split("## Install")
        .next()
        .ok_or("missing introduction")?;
    assert!(intro.contains("This library does the arithmetic of flat plates and thin shells."));
    assert!(
        README
            .find("**Languages:**")
            .is_some_and(|pos| pos < install)
    );
    Ok(())
}

// Given the README, when its headings are read, then the user sections occur in the required order.
#[test]
fn readme_sections_are_in_order() -> Result<(), &'static str> {
    let mut previous = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let position = heading_position(heading).ok_or("missing user section")?;
        assert!(previous < position, "{heading} is out of order");
        previous = position;
    }
    assert!(README.contains("cargo add ricemath-plates-shells"));
    Ok(())
}

// Given the README, when searched, then it has no text about the work on the repository.
#[test]
fn readme_has_no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

// Given the public API, when the README is read, then each function has a complete linked section.
#[test]
fn every_function_has_a_complete_section() -> Result<(), &'static str> {
    let source = include_str!("../src/lib.rs");
    let mut names = vec!["Plate::new"];
    for export in source.split("pub use ").skip(1) {
        let export = export.split(';').next().ok_or("missing export end")?;
        if let Some((_, items)) = export.split_once("::") {
            let items = items.trim().trim_start_matches('{');
            for name in items.trim_end_matches('}').split(',').map(str::trim) {
                if name.chars().next().is_some_and(char::is_lowercase) {
                    names.push(name);
                }
            }
        }
    }
    for name in names {
        let header = format!("### `{name}`\n");
        let section = README
            .split(&header)
            .nth(1)
            .ok_or("missing function section")?
            .split("\n##")
            .next()
            .ok_or("missing function body")?;
        for part in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
            "| Name | Type | Unit | Meaning | Limits |",
        ] {
            assert!(section.contains(part), "{name} lacks {part}");
        }
        let anchor = name.to_lowercase().replace(':', "");
        assert!(
            README.contains(&format!("](#{anchor})")),
            "{name} has no index link"
        );
        assert!(
            section.contains("```rust\n"),
            "{name} has no runnable example"
        );
    }
    Ok(())
}

// Given the README, when its end is read, then dated releases, help and the standard footer exist.
#[test]
fn readme_has_releases_help_and_footer() {
    for text in [
        "0.1.1 (2026-12-08)",
        "0.1.0 (2026-12-08)",
        "CHANGELOG.md)",
        "https://github.com/ricemath/ricemath-plates-shells/issues",
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice.",
        "MIT licence",
        "Apache Licence 2.0",
    ] {
        assert!(README.contains(text), "missing {text}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("## Other languages"));
    assert!(!README.contains("not yet published"));
}
