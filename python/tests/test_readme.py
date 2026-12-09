#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI page (python/README.md) runnable and written for Python users."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathplatesshells as plates
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
DESCRIPTION_LIMIT = 120


def test_example_prints_the_documented_output() -> None:
    """Given the README, when its first example runs, then it prints the block after it."""
    match = re.search(r"```python\n(.*?)```\n.*?```text\n(.*?)```", README, re.DOTALL)
    if match is None:
        message = "missing python block or output block"
        raise AssertionError(message)
    # The child imports the same package as this test.
    environment = os.environ | {"PYTHONPATH": str(Path(plates.__file__).resolve().parents[1])}
    result = subprocess.run(  # Execute only the README example with this interpreter.
        [sys.executable, "-"],
        input=match[1],
        cwd=ROOT,
        env=environment,
        capture_output=True,
        check=True,
        text=True,
        timeout=10,
    )
    require(result.stdout == match[2], f"README example output differs:\n{result.stdout}")
    require(not result.stderr, result.stderr)


def test_sections_and_public_names() -> None:
    """Given the README, when read, then it has each section in order and each public name."""
    require(README.startswith("# pyrmathplatesshells\n"), "wrong first line")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    require(headings == expected, f"wrong sections: {headings}")
    require("pip install pyrmathplatesshells\n" in README, "missing pip command")
    for name in plates.__all__:
        require(f"`{name.removesuffix('_f32')}`" in README, f"missing name {name}")


def test_readme_text_and_links() -> None:
    """Given the README, when searched, then links are absolute and no work text occurs."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    require(bool(links), "no links")
    for link in links:
        require(link.startswith("https://"), f"link is not absolute: {link}")
    require(re.search(r"^\[[^\]]+\]:|href=|src=", README, re.MULTILINE) is None, "other link form")
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in README, f"README contains {banned!r}")


def test_pyproject_uses_the_readme() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    with (ROOT / "python/pyproject.toml").open("rb") as stream:
        project = tomllib.load(stream)["project"]
    require(project["readme"] == "README.md", "readme is not README.md")
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    keys = {"Homepage", "Documentation", "Repository", "Issues"}
    require(keys <= set(project["urls"]), "missing project URL")
