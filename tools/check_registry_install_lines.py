"""Reject pip/npm install commands pinned to the placeholder version 0.0.0."""

from __future__ import annotations

import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PIP_INSTALL = re.compile(r"\b(?:pip|python(?:\d+(?:\.\d+)?)? -m pip)\s+install\b")
NPM_INSTALL = re.compile(r"\bnpm\s+install\b")
VERSION = re.compile(r"\b\d+\.\d+\.\d+\b")
PAGES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
    "docs",
)


def check(root: Path) -> list[str]:
    """Return pip/npm install lines that pin a package to 0.0.0."""
    faults = []
    paths = []
    for target in PAGES:
        path = root / target
        if path.is_dir():
            paths.extend(sorted(path.rglob("*.md")))
        elif path.is_file():
            paths.append(path)
    for path in paths:
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if (PIP_INSTALL.search(line) or NPM_INSTALL.search(line)) and VERSION.search(line):
                faults.append(
                    f"{path.relative_to(root)}:{number}: install line names a version"
                )
    return faults


def self_test() -> list[str]:
    """Verify that both pip and npm placeholder pins are rejected."""
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        (root / "docs").mkdir()
        (root / "README.md").write_text(
            "pip install package==0.0.0\npip install package (version 0.1.1)\n",
            encoding="utf-8",
        )
        (root / "docs" / "install.md").write_text(
            "npm install @scope/package@0.0.0\n", encoding="utf-8"
        )
        faults = check(root)
        if len(faults) != 3:
            return ["self-test: pip and npm version mentions were not all rejected"]
    return []


def main() -> None:
    """Run the check or its regression self-test."""
    faults = self_test() if sys.argv[1:] == ["--self-test"] else check(ROOT)
    if sys.argv[1:] not in ([], ["--self-test"]):
        sys.exit("usage: check_registry_install_lines.py [--self-test]")
    for fault in faults:
        print(f"check_registry_install_lines: {fault}")
    if faults:
        sys.exit(1)
    print("registry install lines: ok")


if __name__ == "__main__":
    main()
