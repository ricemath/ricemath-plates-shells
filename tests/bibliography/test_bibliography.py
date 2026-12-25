"""Tests of tools/bibliography.py on a small sample (standard library only)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent.parent / "tools"))
import bibliography as b  # noqa: E402

SRC = """/// Add one.
pub fn add<T>(x: T) -> T {
    x
}
/// Twice.
pub fn add_u<T>(x: T) -> T {
    x
}
"""
WORKS = '[brent1973]\nkind = "paper"\nauthors = ["Brent, R."]\ntitle = "T"\nyear = 1973\nchecked = "no"\n'
FUNCS = (
    '["add"]\nkind = "definition"\nmethod = "docs/methods/m.md#add"\nrefs = []\n\n'
    '["add_u"]\nkind = "same-as"\nof = "add"\n'
)
METHOD = "# M\n\n## add\n\n**Definition.** One more.\n"


def sample(**over):
    """Make a sample repository in a temporary folder and return its path."""
    tmp = Path(tempfile.mkdtemp())
    files = {
        "src/m.rs": SRC,
        "docs/bibliography/modules.txt": "m\n",
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/bibliography/first-gaps.txt": "",
        "docs/missing-citations.txt": "",
        "docs/methods/m.md": METHOD,
    }
    for step in (files, over):
        for rel, text in step.items():
            (tmp / rel).parent.mkdir(parents=True, exist_ok=True)
            (tmp / rel).write_text(text, encoding="utf-8")
        if step is files:
            b.main(["--root", str(tmp), "--write"])
    return tmp


class Check(unittest.TestCase):
    """Each failure of --check, on the sample."""

    def errs(self, root):
        return "\n".join(b.check(root))

    def test_sample_is_clean(self):
        self.assertEqual(b.check(sample()), [])

    def test_new_function_without_entry_fails_and_is_named(self):
        root = sample()
        with (root / "src/m.rs").open("a", encoding="utf-8") as f:
            f.write("pub fn fresh() {}\n")
        self.assertIn("fresh: no entry", self.errs(root))

    def test_incomplete_function_must_be_in_gap_list(self):
        funcs = FUNCS.replace('kind = "definition"', 'kind = "textbook"').replace(
            "refs = []",
            'refs = [{ work = "brent1973", locator = "missing", read = "none", role = "formula" }]',
            1,
        )
        root = sample(**{"docs/bibliography/functions.toml": funcs})
        self.assertIn("add: is not complete", self.errs(root))
        self.assertIn("add_u: is not complete", self.errs(root))

    def test_gap_name_not_in_first_gaps_fails(self):
        funcs = FUNCS.replace('kind = "definition"', 'kind = "textbook"').replace(
            "refs = []",
            'refs = [{ work = "brent1973", locator = "missing", read = "none", role = "formula" }]',
            1,
        )
        root = sample(
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "add\tno text\nadd_u\tsame\n",
            }
        )
        self.assertIn("add: not in docs/bibliography/first-gaps.txt", self.errs(root))

    def test_complete_function_in_gap_list_fails(self):
        root = sample(
            **{
                "docs/missing-citations.txt": "add\twrong\n",
                "docs/bibliography/first-gaps.txt": "add\n",
            }
        )
        self.assertIn("add: is complete", self.errs(root))

    def test_name_not_in_src_fails(self):
        root = sample(
            **{
                "docs/missing-citations.txt": "ghost\twhy\n",
                "docs/bibliography/first-gaps.txt": "ghost\n",
            }
        )
        self.assertIn("ghost: gap name does not exist", self.errs(root))

    def test_ref_to_unknown_work_fails(self):
        funcs = FUNCS.replace(
            "refs = []",
            'refs = [{ work = "nobody", locator = "p 1", read = "direct", role = "formula" }]',
            1,
        )
        root = sample(**{"docs/bibliography/functions.toml": funcs})
        self.assertIn("work nobody", self.errs(root))

    def test_missing_heading_fails(self):
        root = sample(**{"docs/methods/m.md": "# M\n"})
        self.assertIn("method heading missing", self.errs(root))

    def test_via_without_work_and_direct_without_locator_fail(self):
        ref = '{ work = "brent1973", locator = "missing", read = "via", role = "formula" }'
        funcs = FUNCS.replace('kind = "definition"', 'kind = "textbook"').replace(
            "refs = []", f"refs = [{ref}]", 1
        )
        text = self.errs(sample(**{"docs/bibliography/functions.toml": funcs}))
        self.assertIn("has read via but no via work key", text)
        self.assertIn("needs a locator", text)

    def test_edited_generated_file_fails(self):
        root = sample()
        (root / "docs/bibliography/works.bib").write_text("changed\n", encoding="utf-8")
        self.assertIn("works.bib: differs", self.errs(root))

    def test_spec_read_above_register_fails(self):
        spec = 'citations:\n  - source: "B"\n    work: brent1973\n    locator: "p 1"\n    read: direct\n'
        root = sample(**{"spec/m.yaml": spec})
        self.assertIn("says more than the register", self.errs(root))


if __name__ == "__main__":
    unittest.main()
