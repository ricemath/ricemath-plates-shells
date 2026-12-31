"""Reject user pages that say a package is absent from a registry (--self-test: test).

A registry page stays online for ever, so a text that says "not on NuGet yet"
becomes untrue after a release and cannot be fixed later. Each install text
gives the install command instead.
"""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REGISTRY = r"(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)"
ABSENT = re.compile(
    r"(?:\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:the\s+)?" + REGISTRY
    + r"\b|\bno\s+package\s+(?:index|registry)\b|"
    + r"\bin\s+no\s+package\s+registry\b|"
    + r"\bno\s+package\s+registry\s+install\s+command\b)",
    re.IGNORECASE,
)
# Only user pages: the top README, the language READMEs and docs/.
# CHANGELOG files are a dated history and are not checked.
PAGES = ("README.md", "docs")


def files(root: Path) -> list[Path]:
    """Return the Markdown user pages under root, sorted."""
    found: list[Path] = []
    for target in PAGES:
        path = root / target
        if path.is_dir():
            found.extend(sorted(path.rglob("*.md")))
        elif path.is_file():
            found.append(path)
    found.extend(sorted(root.glob("*/README.md")))
    return found


def check(root: Path) -> list[str]:
    """Return one fault for each line of a user page that says a package is absent."""
    faults: list[str] = []
    for path in files(root):
        text = path.read_text(encoding="utf-8")
        for number, line in enumerate(text.splitlines(), 1):
            if ABSENT.search(line):
                faults.append(
                    f"{path.relative_to(root)}:{number}: says a package is absent from a registry"
                )
    return faults


def self_test() -> list[str]:
    """Check that absent-package sentences are caught and install text is not."""
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        (root / "docs").mkdir()
        (root / "csharp").mkdir()
        (root / "README.md").write_text(
            "The package is not on NuGet yet\n", encoding="utf-8"
        )
        (root / "docs" / "perl.md").write_text(
            "It was not yet on CPAN.\nNot in Maven Central.\n", encoding="utf-8"
        )
        (root / "csharp" / "README.md").write_text(
            "Not on the npm registry.\n", encoding="utf-8"
        )
        (root / "docs" / "ok.md").write_text(
            "dotnet add package NAME\nIf the registry does not have this version, "
            "build it from the source:\n",
            encoding="utf-8",
        )
        faults = check(root)
        names = [f.split(":", 1)[0] for f in faults]
        if len(faults) != 4 or "README.md" not in names or "csharp/README.md" not in names:
            return [f"self-test: expected 4 faults, got {faults}"]
        (root / "java" / "README.md").parent.mkdir(parents=True, exist_ok=True)
        (root / "java" / "README.md").write_text(
            "No package registry install command.\n", encoding="utf-8"
        )
        (root / "docs" / "c.md").write_text(
            "The library is in no package registry.\n", encoding="utf-8"
        )
        faults = check(root)
        if len(faults) != 6 or not any("java/README.md" in f for f in faults):
            return [f"self-test: expected generic registry absence forms, got {faults}"]
        if any(n.endswith("ok.md") for n in names):
            return ["self-test: install text was rejected"]
    return []


def main() -> None:
    """Run the check or its regression self-test."""
    if sys.argv[1:] not in ([], ["--self-test"]):
        sys.exit("usage: check_registry_absent.py [--self-test]")
    faults = self_test() if sys.argv[1:] == ["--self-test"] else check(ROOT)
    for fault in faults:
        print(f"check_registry_absent: {fault}")
    if faults:
        sys.exit(1)
    print("registry absence: ok")


if __name__ == "__main__":
    main()
