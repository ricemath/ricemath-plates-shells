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
fn readme_starts_with_crate_name_and_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-plates-shells"));
    let second = lines.by_ref().find(|line| !line.trim().is_empty());
    assert!(
        second.is_some_and(|line| line.starts_with("**Languages:**")),
        "the Languages line follows the title"
    );
    let intro = lines
        .skip_while(|line| line.trim().is_empty())
        .take_while(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        !intro.starts_with('#'),
        "an introduction must follow the title"
    );
    assert!(
        intro.contains("arithmetic of flat plates"),
        "the introduction tells what the crate calculates"
    );
}

// Given the README, when its headings are read, then they come in the planned order.
#[test]
fn readme_sections_are_in_order() -> Result<(), &'static str> {
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let here = heading_position(heading).ok_or("missing heading")?;
        assert!(last <= here, "{heading} is out of order");
        last = here;
    }
    let languages = README
        .find("**Languages:**")
        .ok_or("missing Languages line")?;
    let install = heading_position("## Install").ok_or("missing ## Install")?;
    assert!(
        languages < install,
        "the Languages line comes before Install"
    );
    let add = README
        .find("cargo add ricemath-plates-shells")
        .ok_or("missing cargo add")?;
    let quick = heading_position("## Quick start").ok_or("missing ## Quick start")?;
    assert!(
        install < add && add < quick,
        "cargo add must be in ## Install"
    );
    assert!(
        heading_position("## Other languages").is_none(),
        "## Other languages is replaced by the Languages line"
    );
    Ok(())
}

// Given the README, when the function sections are read, then each has the planned parts.
#[test]
fn readme_function_sections_have_all_parts() {
    let functions = README.split("\n## Functions\n").nth(1).unwrap_or_default();
    let functions = functions.split("\n## Errors\n").next().unwrap_or_default();
    let sections: Vec<&str> = functions.split("\n### `").skip(1).collect();
    assert_eq!(sections.len(), 20, "Plate::new and 19 functions");
    for section in sections {
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "{part} is missing in {section:.40}");
        }
    }
}

// Given the README, links are absolute or in-page except the checked local XLL guide.
#[test]
fn readme_links_are_absolute_or_in_page() {
    assert_eq!(
        README.matches("- [Excel XLL](docs/excel-xll.md)").count(),
        1
    );
    for part in README.split("](").skip(1) {
        let link = part.split(')').next().unwrap_or_default();
        assert!(
            link == "docs/excel-xll.md"
                || link.starts_with('#')
                || link.starts_with("https://github.com/ricemath/ricemath-plates-shells/")
                || link.starts_with("https://justanyone.com"),
            "link {link:?} is not absolute or the XLL guide"
        );
    }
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
