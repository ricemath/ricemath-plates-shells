"""Tests of tools/bibliography.py on a small sample (standard library only).

Run: python3 -I tests/bibliography/test_bibliography.py
"""

import sys
import tempfile
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent.parent / "tools"))
import importlib

b = importlib.import_module("bibliography")

SRC = """/// Add one.
pub fn add<T>(x: T) -> T {
    x
}
/// Twice.
pub fn add_u<T>(x: T) -> T {
    x
}
"""
WORKS = (
    '[brent1973]\nkind = "paper"\nauthors = ["Brent, R."]\ntitle = "T"\nyear = 1973\n'
    'checked = "no"\n'
)
FUNCS = (
    '["add"]\nkind = "definition"\nmethod = "docs/methods/m.md#add"\nrefs = []\n\n'
    '["add_u"]\nkind = "same-as"\nof = "add"\n'
)
METHOD = "# M\n\n## add\n\n**Definition.** One more.\n"
BOOK = '{ work = "brent1973", locator = "missing", read = "none", role = "formula" }'
GAP_FUNCS = FUNCS.replace('kind = "definition"', 'kind = "textbook"').replace(
    "refs = []", f"refs = [{BOOK}]", 1
)
FUNCS_FILE = "docs/bibliography/functions.toml"
GAPS_FILE = "docs/missing-citations.txt"
FIRST_FILE = "docs/bibliography/first-gaps.txt"


def sample(over: dict | None = None) -> Path:
    """Make a clean sample repository, then apply the changes of `over`."""
    tmp = Path(tempfile.mkdtemp())
    files = {
        "src/m.rs": SRC,
        "docs/bibliography/modules.txt": "m\n",
        "docs/bibliography/works.toml": WORKS,
        FUNCS_FILE: FUNCS,
        FIRST_FILE: "",
        GAPS_FILE: "",
        "docs/methods/m.md": METHOD,
    }
    for step in (files, over or {}):
        for rel, text in step.items():
            (tmp / rel).parent.mkdir(parents=True, exist_ok=True)
            (tmp / rel).write_text(text, encoding="utf-8")
        if step is files:
            b.main(["--root", str(tmp), "--write"])
    return tmp


def errs(root: Path) -> str:
    """Return the faults of --check as one text."""
    return "\n".join(b.check(root))


def test_reference_fields_preserve_unread_locator() -> None:
    """Given an unread work, when rustdoc is generated, then explicit fields keep that limit."""
    text = "\n".join(
        b.refs_block(
            tomllib.loads(WORKS),
            tomllib.loads(GAP_FUNCS),
            {"add": "unread formula"},
            "add",
            "",
        )
    )
    assert "Source: Brent, R., T (1973)." in text
    assert "Locator: missing; read: none" in text
    assert "formula is not yet traced" in text
    assert "Status: open gap: unread formula" in text


def test_sample_is_clean() -> None:
    """Given a complete sample, when the check runs, then it finds no fault."""
    assert b.check(sample()) == []


def test_new_function_without_entry_fails_and_is_named() -> None:
    """Given a new public function with no entry, when the check runs, then it names it."""
    root = sample()
    with (root / "src/m.rs").open("a", encoding="utf-8") as f:
        f.write("pub fn fresh() {}\n")
    assert "fresh: no entry" in errs(root)


def test_incomplete_function_must_be_in_gap_list() -> None:
    """Given a read none ref and no derivation, when the check runs, then the gap list is needed."""
    text = errs(sample({FUNCS_FILE: GAP_FUNCS}))
    assert "add: is not complete" in text
    assert "add_u: is not complete" in text


def test_gap_name_not_in_first_gaps_fails() -> None:
    """Given a gap that is not in first-gaps.txt, when the check runs, then it fails."""
    root = sample({FUNCS_FILE: GAP_FUNCS, GAPS_FILE: "add\tno text\nadd_u\tsame\n"})
    assert "add: not in docs/bibliography/first-gaps.txt" in errs(root)


def test_complete_function_in_gap_list_fails() -> None:
    """Given a complete function in the gap list, when the check runs, then it fails."""
    root = sample({GAPS_FILE: "add\twrong\n", FIRST_FILE: "add\n"})
    assert "add: is complete" in errs(root)


def test_name_not_in_src_fails() -> None:
    """Given a gap name that is not in src, when the check runs, then it fails."""
    root = sample({GAPS_FILE: "ghost\twhy\n", FIRST_FILE: "ghost\n"})
    assert "ghost: gap name does not exist" in errs(root)


def test_ref_to_unknown_work_fails() -> None:
    """Given a ref to a work that is not in works.toml, when the check runs, then it fails."""
    ref = '{ work = "nobody", locator = "p 1", read = "direct", role = "formula" }'
    funcs = FUNCS.replace("refs = []", f"refs = [{ref}]", 1)
    assert "work nobody" in errs(sample({FUNCS_FILE: funcs}))


def test_missing_heading_fails() -> None:
    """Given a method heading that is missing, when the check runs, then it fails."""
    assert "method heading missing" in errs(sample({"docs/methods/m.md": "# M\n"}))


def test_via_without_work_and_direct_without_locator_fail() -> None:
    """Given a via ref with no via key or a read ref with no locator, then the check fails."""
    via = BOOK.replace('read = "none"', 'read = "via"')
    funcs = GAP_FUNCS.replace(BOOK, via)
    text = errs(sample({FUNCS_FILE: funcs}))
    assert "has read via but no via work key" in text
    assert "needs a locator" in text


def test_edited_generated_file_fails() -> None:
    """Given a generated file edited by hand, when the check runs, then it fails."""
    root = sample()
    path = root / "src/m.rs"
    text = path.read_text(encoding="utf-8").replace("/// # References", "/// # Changed")
    path.write_text(text, encoding="utf-8")
    assert "src/m.rs: differs" in errs(root)


def test_check_writes_the_made_files_and_does_not_compare_them() -> None:
    """Given a changed works.bib, when the check runs, then it writes the file again."""
    root = sample()
    bib = root / "docs/bibliography/works.bib"
    bib.write_text("changed\n", encoding="utf-8")
    assert b.check(root) == []
    assert bib.read_text(encoding="utf-8").startswith("% Made by")


def test_spec_read_above_register_fails() -> None:
    """Given a spec read value above the register, when the check runs, then it fails."""
    spec = (
        'citations:\n  - source: "B"\n    work: brent1973\n'
        '    locator: "p 1"\n    read: direct\n'
    )
    assert "says more than the register" in errs(sample({"spec/m.yaml": spec}))


def main() -> int:
    """Run each test function and report."""
    tests = [(n, f) for n, f in sorted(globals().items()) if n.startswith("test_")]
    for name, fn in tests:
        fn()
        print(f"ok {name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
