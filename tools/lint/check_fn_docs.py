"""Public function docs check (standard library only): python3 -I tools/lint/check_fn_docs.py.

Reads src/**/*.rs. Each `pub fn` item (also `pub const fn`, `pub unsafe fn`) needs the rustdoc
sections `# Usage`, `# Examples` and `# See also` in the `///` block above it, and `# Errors`
when its return type is a `Result`. Prints `<file>:<line>: <name>: missing <sections>` per fault
and exits 1; else prints `fn docs: ok, <N> public functions` and exits 0.
"""

from __future__ import annotations

import pathlib
import re
import sys

FN_RE = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
SECTIONS = ("# Usage", "# Examples", "# See also")


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the `///` lines above the item at `index`, skipping attribute lines."""
    block: list[str] = []
    i = index - 1
    while i >= 0:
        text = lines[i].strip()
        if text.startswith("///"):
            block.append(text[3:].strip())
        elif not (text.startswith(("#[", "//"))):
            break
        i -= 1
    return block


def returns_result(lines: list[str], index: int) -> bool:
    """Tell whether the signature that starts at `index` returns a `Result`."""
    signature = ""
    for text in lines[index : index + 30]:
        signature += " " + text.strip()
        if "{" in text or text.rstrip().endswith(";"):
            break
    head = signature.split("->", 1)
    return len(head) == 2 and "Result" in head[1]


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Return the fault lines and the count of public functions under root/src."""
    faults: list[str] = []
    count = 0
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        for index, text in enumerate(lines):
            found = FN_RE.match(text)
            if not found:
                continue
            count += 1
            block = doc_block(lines, index)
            needed: list[str] = list(SECTIONS)
            if returns_result(lines, index):
                needed.append("# Errors")
            missing = [s for s in needed if s not in block]
            if missing:
                rel = path.relative_to(root)
                faults.append(f"{rel}:{index + 1}: {found.group(1)}: missing {', '.join(missing)}")
    return faults, count


def main() -> int:
    """Run the check on the repository that holds this script."""
    root = pathlib.Path(__file__).resolve().parents[2]
    faults, count = check(root)
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print(f"fn docs: ok, {count} public functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
