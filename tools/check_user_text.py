"""Fail when text a user reads has work-plan words (--self-test: test).

Checked: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/,
docs/guide/, docs/validation/, the citation fields of spec/ (source, via,
read, locator, note) and the doc comments of src/.
Not checked: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ and docs/sources/.
"""

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry has a reason.
WORK_NOTES = {
    "docs/release-checklist-0.1.md": "release checklist for the maintainer; no page links to it",
}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bPLATES(?:-[A-Z0-9]+){3,}\b")
ROW_PREFIX = re.compile(r"\b(?:Row|task|Task) `?PLATES-")
CITE_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note):\s*(.*)$")
DOC_COMMENT = re.compile(r"^\s*(//!|///)")
FENCE = re.compile(r"^\s*(```|~~~)")


def problems(line):
    found = []
    if PLAN_ROW.search(line):
        found.append("plan row")
    if TASK_NAME.search(line):
        found.append("task name")
    if ROW_PREFIX.search(line):
        found.append("Row/task before a task name")
    return found


def scan_lines(path, rel, lines, pick=None):
    """Yield (file, line number, reason) for each bad line; pick filters lines to check."""
    bad = []
    in_fence = False
    for no, raw in enumerate(lines, 1):
        if path.suffix == ".md":
            if FENCE.match(raw):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
        text = raw
        if pick is not None:
            text = pick(raw)
            if text is None:
                continue
        for reason in problems(text):
            bad.append((rel, no, reason))
    return bad


def pick_cite(raw):
    m = CITE_FIELD.match(raw)
    return m.group(2) if m else None


def pick_doc(raw):
    return raw if DOC_COMMENT.match(raw) else None


def targets(root):
    """Return (path, rel, kind) for each checked file."""
    def globbed(pattern, kind, skip=()):
        return [
            (p, p.relative_to(root).as_posix(), kind)
            for p in sorted(root.glob(pattern))
            if p.relative_to(root).as_posix() not in skip
        ]

    top = [
        (root / name, name, "md")
        for name in ("README.md", "CHANGELOG.md")
        if (root / name).is_file()
    ]
    pages = [
        item
        for d in ("docs/pages", "docs/guide", "docs/validation")
        if (root / d).is_dir()
        for item in globbed(f"{d}/**/*.md", "md")
    ]
    return (
        top
        + globbed("*/README.md", "md")
        + globbed("docs/*.md", "md", skip=WORK_NOTES)
        + pages
        + globbed("spec/*.yaml", "cite")
        + globbed("src/**/*.rs", "doc")
    )


def check(root):
    bad = []
    for path, rel, kind in targets(root):
        lines = path.read_text(encoding="utf-8").splitlines()
        if kind == "md":
            bad += scan_lines(path, rel, lines)
        elif kind == "cite":
            bad += scan_lines(path, rel, lines, pick=pick_cite)
        else:
            bad += scan_lines(path, rel, lines, pick=pick_doc)
    return bad


def self_test():
    cases = [
        ("see the plan row for this", ["plan row"]),
        ("from plan rows 3 and 4", ["plan row"]),
        ("task PLATES-LEVY-EDGES-LOADS-RS", ["task name", "Row/task before a task name"]),
        ("the name PLATES-PAGES only", []),
        ("Row `PLATES-LEVY-EDGES-LOADS-RS` writes", ["task name", "Row/task before a task name"]),
        ("RM-ADD-OK is a COBOL name", []),
        ("Timoshenko (book; not on this machine)", []),
    ]
    for text, want in cases:
        got = problems(text)
        if got != want:
            print(f"self-test FAILED: {text!r}: got {got}, want {want}")
            return 1
    # A COBOL name in a checked file must pass; a plan row in a checked file must fail.
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "docs").mkdir()
        (root / "docs" / "a.md").write_text(
            "Good: RM-ADD-OK here.\n\n```\nplan row inside code\n```\n", encoding="utf-8")
        (root / "docs" / "b.md").write_text("Bad: the plan row names it.\n", encoding="utf-8")
        got = check(root)
        if got != [("docs/b.md", 1, "plan row")]:
            print(f"self-test FAILED: fixture check gave {got}")
            return 1
    print("check_user_text self-test: ok")
    return 0


def main():
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    bad = check(ROOT)
    for rel, no, reason in bad:
        print(f"{rel}:{no}: {reason}")
    if bad:
        print(f"check_user_text: {len(bad)} line(s) with work-plan words")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
