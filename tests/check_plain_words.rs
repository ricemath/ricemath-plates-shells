//! Checks the group explanations and the plain words checker's fault detection.

use std::fs;
use std::path::Path;
use std::process::Command;

// Given the group page, when read, then every named group has short plain sentences.
#[test]
fn given_group_page_when_read_then_all_thirteen_texts_are_short() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        return;
    }
    let text = fs::read_to_string(root.join("docs/pages/plain-words/part-1.md")).unwrap();
    let groups = [
        "uncertain",
        "circular",
        "convergence",
        "annular",
        "annular_edges",
        "batch",
        "circular_load",
        "dome",
        "levy",
        "levy_edges",
        "membrane",
        "navier",
        "plate",
    ];
    let sections: Vec<_> = text.split("\n### ").skip(1).collect();
    assert_eq!(sections.len(), groups.len());
    for (section, group) in sections.iter().zip(groups) {
        let (heading, body) = section.split_once('\n').unwrap();
        assert_eq!(heading, group);
        let paragraph = body.trim().strip_prefix("**In plain words:** ").unwrap();
        assert!(paragraph.split_whitespace().count() <= 45, "{group}");
        assert!(!paragraph.contains("\n\n"), "{group}");
        assert!((1..=3).contains(&paragraph.matches('.').count()), "{group}");
        assert!(
            ["Tells ", "Gives ", "Finds ", "Counts ", "Answers "]
                .iter()
                .any(|verb| paragraph.starts_with(verb)),
            "{group}"
        );
        assert!(
            paragraph
                .chars()
                .all(|c| c.is_alphabetic() || c.is_whitespace() || ",.'-".contains(c)),
            "{group}"
        );
    }
}

// Given the checker and repository, when run, then its fault tests and current texts pass.
#[test]
fn given_checker_when_run_then_fault_detection_and_repository_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
