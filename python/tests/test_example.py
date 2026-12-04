#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""The Python example, the document block and the C example block agree."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_plates_shells as plates
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
BLOCK = r"<!-- expected output of {} -->\s*```text\n(.*?)```"


def block(document: str, marker: str) -> str:
    """Return the text block after a marker of a document."""
    text = (ROOT / document).read_text("utf-8")
    found = re.search(BLOCK.format(re.escape(marker)), text, re.DOTALL)
    require(found is not None, f"{document}: no block for {marker}")
    return found.group(1) if found else ""


def test_example_output_matches_documents() -> None:
    """Given the example, when run, then output equals the python and C blocks."""
    environment = {**os.environ, "PYTHONPATH": str(ROOT / "python")}
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        capture_output=True,
        check=False,
        cwd=ROOT,
        env=environment,
        text=True,
        timeout=60,
    )
    require(run.returncode == 0, f"example failed: {run.stderr}")
    documented = block("docs/python.md", "python/examples/example.py")
    require(bool(documented.strip()), "empty python block")
    require(run.stdout == documented, "example output differs from docs/python.md")
    require(documented == block("docs/c-api.md", "capi/examples/example.c"), "differs from C")


def test_api_table_names_every_export() -> None:
    """Given docs/python.md, when read, then the API table names every name of __all__."""
    text = (ROOT / "docs/python.md").read_text("utf-8")
    missing = [name for name in plates.__all__ if f"`{name}`" not in text]
    require(not missing, f"names missing from docs/python.md: {missing}")
