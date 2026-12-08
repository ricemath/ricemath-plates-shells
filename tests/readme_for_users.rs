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
        intro.contains("calculates"),
        "the introduction tells what the crate calculates"
    );
}

// Given the README, when its headings are read, then Install, Example and Citations come in this order.
#[test]
fn readme_sections_are_in_order() -> Result<(), &'static str> {
    let install = heading_position("## Install").ok_or("missing ## Install")?;
    let example = heading_position("## Example").ok_or("missing ## Example")?;
    let citations =
        heading_position("## Citations and licence").ok_or("missing ## Citations and licence")?;
    assert!(install < example, "## Install must come before ## Example");
    assert!(
        example < citations,
        "## Example must come before ## Citations and licence"
    );
    let add = README
        .find("cargo add ricemath-plates-shells")
        .ok_or("missing cargo add")?;
    assert!(
        install < add && add < example,
        "cargo add must be in ## Install"
    );
    if let Some(languages) = heading_position("## Other languages") {
        assert!(
            example < languages,
            "## Other languages must come after ## Example"
        );
    }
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

// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn readme_lists_each_language_with_status_and_link() -> Result<(), &'static str> {
    let start = heading_position("## Other languages").ok_or("missing ## Other languages")?;
    let section = README.get(start..).ok_or("bad section start")?;
    let section = section
        .split("\n## ")
        .next()
        .ok_or("missing section body")?;
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
    ];
    let mut last = 0;
    for (header, document) in languages {
        let position = section
            .lines()
            .scan(0, |offset, line| {
                let here = *offset;
                *offset += line.len() + 1;
                Some((here, line))
            })
            .find(|(_, line)| *line == header)
            .map(|(here, _)| here)
            .ok_or("missing language header")?;
        assert!(last <= position, "{header} is out of order");
        last = position;
        let body = section.get(position + header.len()..).ok_or("bad body")?;
        let body = body.split("\n### ").next().ok_or("missing body")?;
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link to {document}"
        );
    }
    Ok(())
}
