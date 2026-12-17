#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Keep the documents that the PyPI page links complete, linked and runnable."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pyrmathplatesshells as plates
import pytest

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-plates-shells/blob/main/"
RUNNABLE = ("python-install.md", "python-notes.md")


def read(name: str) -> str:
    """Read one document of docs/."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


def python_blocks(name: str) -> list[str]:
    """Give each python block of a document, without the blocks marked as not run."""
    blocks = re.findall(r"^```python\n(.*?)^```$", read(name), re.DOTALL | re.MULTILINE)
    return [block for block in blocks if block.split("\n", 1)[0] != "# not run"]


@pytest.mark.parametrize("name", NAMES)
def test_document_text_and_links(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = read(name)
    require(text.startswith("# "), f"{name}: no title")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        target = link.split("#", 1)[0]
        if target and "://" not in target:
            require((ROOT / "docs" / target).is_file(), f"{name}: broken link {link}")
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in text, f"{name} contains {banned!r}")


@pytest.mark.parametrize("name", RUNNABLE)
def test_python_blocks_run(name: str) -> None:
    """Given a document, when each python block runs, then it has no error."""
    blocks = python_blocks(name)
    require(bool(blocks), f"{name}: no python block")
    # The child imports the same package as this test.
    environment = os.environ | {"PYTHONPATH": str(Path(plates.__file__).resolve().parents[1])}
    for block in blocks:
        result = subprocess.run(  # Execute only repository examples with this interpreter.
            [sys.executable, "-"],
            input=block,
            cwd=ROOT,
            env=environment,
            capture_output=True,
            check=False,
            text=True,
            timeout=10,
        )
        require(result.returncode == 0, f"{name}:\n{block}\n{result.stderr}")


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the README, when read, then both link the documents."""
    with (ROOT / "python/pyproject.toml").open("rb") as stream:
        urls = tomllib.load(stream)["project"]["urls"]
    expected = {
        "Install": BASE + "docs/python-install.md",
        "Wheels": BASE + "docs/python-wheels.md",
        "Python notes": BASE + "docs/python-notes.md",
        "Changelog": BASE + "CHANGELOG.md",
    }
    for key, url in expected.items():
        require(urls.get(key) == url, f"wrong project URL {key}")
    readme = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for name in NAMES:
        require(f"({BASE}docs/{name})" in readme, f"README does not link {name}")
