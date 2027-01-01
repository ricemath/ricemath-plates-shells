#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Keep the PyPI page (python/README.md) runnable and written for Python users."""

import ast
import os
import re
import runpy
import subprocess
import sys
import textwrap
import tomllib
from pathlib import Path

import pyrmathplatesshells as plates

from .test_replay import require

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text(encoding="utf-8")
DESCRIPTION_LIMIT = 120
MIN_EXAMPLES = 20


def blocks() -> list[tuple[str, str]]:
    """Return the fenced blocks of the README as (language, dedented text), in page order."""
    found = re.findall(r"^( *)```(\w+)\n(.*?)^\1```$", README, re.DOTALL | re.MULTILINE)
    return [(lang, textwrap.dedent(body)) for _, lang, body in found]


def test_examples_print_the_documented_output() -> None:
    """Given the README, when each Python example runs, then it prints the block after it."""
    found = blocks()
    # The child imports the same package as this test.
    environment = os.environ | {"PYTHONPATH": str(Path(plates.__file__).resolve().parents[1])}
    ran = 0
    for index, (lang, code) in enumerate(found):
        if lang != "python":
            continue
        following = found[index + 1] if index + 1 < len(found) else ("", "")
        expected = following[1] if following[0] == "text" else ""
        result = subprocess.run(  # Execute only the README example with this interpreter.
            [sys.executable, "-"],
            input=code,
            cwd=ROOT,
            env=environment,
            capture_output=True,
            check=True,
            text=True,
            timeout=10,
        )
        require(result.stdout == expected, f"example output differs:\n{result.stdout}")
        require(not result.stderr, result.stderr)
        ran += 1
    require(ran >= MIN_EXAMPLES, f"too few examples ran: {ran}")


def test_sections_and_public_names() -> None:
    """Given the README, when read, then it has each section in order and each public name."""
    require(README.startswith("# pyrmathplatesshells\n"), "wrong first line")
    headings = re.findall(r"^## (.+)$", README, re.MULTILINE)
    expected = [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Uncertainty",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    require(headings == expected, f"wrong sections: {headings}")
    require("pip install pyrmathplatesshells\n" in README, "missing pip command")
    parts = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
    for name in plates.__all__:
        require(f"`{name.removesuffix('_f32')}`" in README, f"missing name {name}")
        if name.endswith("_f32") or not name.islower():
            continue
        section = README.partition(f"\n### `{name}`\n")[2].partition("\n##")[0]
        require(bool(section), f"no section for {name}")
        for part in parts:
            require(f"**{part}:**" in section, f"{name}: missing {part}")


def test_readme_text_and_links() -> None:
    """Given the README, when searched, then links are absolute and no work text occurs."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    require(bool(links), "no links")
    for link in links:
        require(link.startswith(("https://", "#")), f"link is not absolute: {link}")
    require(re.search(r"^\[[^\]]+\]:|href=|src=", README, re.MULTILINE) is None, "other link form")
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in README, f"README contains {banned!r}")


def test_pyproject_uses_the_readme() -> None:
    """Given pyproject.toml, when read, then it names the README and the project links."""
    with (ROOT / "python/pyproject.toml").open("rb") as stream:
        project = tomllib.load(stream)["project"]
    require(project["readme"] == "README.md", "readme is not README.md")
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
    keys = {"Homepage", "Documentation", "Repository", "Issues", "Changelog"}
    require(keys <= set(project["urls"]), "missing project URL")
    base = "https://github.com/ricemath/ricemath-plates-shells"
    expected = {
        "Homepage": base,
        "Documentation": base + "/blob/main/docs/python.md",
        "Repository": base,
        "Issues": base + "/issues",
        "Changelog": base + "/blob/main/CHANGELOG.md",
    }
    for key, url in expected.items():
        require(project["urls"][key] == url, f"wrong {key} URL")
    require(bool(project["keywords"]), "missing search keywords")
    classifiers = project["classifiers"]
    require(any(c.startswith("Intended Audience ::") for c in classifiers), "missing audience")
    require(any(c.startswith("Topic ::") for c in classifiers), "missing topic")
    require("Programming Language :: Python :: 3.11" in classifiers, "missing Python version")
    require(not any(c.startswith("License ::") for c in classifiers), "use the licence expression")


def test_plate_limits_and_error_guidance() -> None:
    """Given the page, when inputs fail, then users can find exact limits and corrections."""
    require("-1 < nu <= 0.5" in README, "Poisson limit must exclude -1")
    require("Plate stores inputs without checking them" in README, "explain plate validation")
    require("TypeError" in README, "explain wrong argument types")
    require("4294967295" in README, "state the term-count upper limit")
    require("LibraryNotFoundError has no detail attributes" in README, "qualify error attributes")


def test_signatures_and_function_examples() -> None:
    """Given the public stubs, when compared, then every function has its call and example."""
    stub = ast.parse((ROOT / "python/pyrmathplatesshells/__init__.pyi").read_text(encoding="utf-8"))
    seen: set[str] = set()
    for node in stub.body:
        if not isinstance(node, ast.FunctionDef) or node.name.endswith("_f32"):
            continue
        if node.name in seen:  # the later overloads are for uncertain numbers
            continue
        seen.add(node.name)
        section = README.partition(f"\n### `{node.name}`\n")[2].partition("\n##")[0]
        signature = (
            ast.unparse(node)
            .split("def ", 1)[1]
            .split(":\n", 1)[0]
            .replace("_Real", "float")
            .replace("_F", "float")
        )
        signature = "def " + signature
        require(f"`{signature}`" in section, f"signature differs: {node.name}")
        require(f"plates.{node.name}(" in section, f"no example for {node.name}")
        for argument in node.args.args:
            require(f"| `{argument.arg}` |" in section, f"no input row: {node.name}.{argument.arg}")


def test_page_footer_and_reference_words() -> None:
    """Given the page, when checked, then its footer and plain words match the shared page rules."""
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    reference = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    require(README.splitlines()[2] == checker["LANGUAGES"], "Languages line differs")
    require(README.rstrip().endswith(checker["FOOTER"]), "footer must end the page")
    names = [checker["norm"](name) for name in checker["crate_functions"](ROOT)]
    ref = {
        key: checker["plain"](body) for key, body in checker["sections"](reference, names).items()
    }
    require(not checker["check_page"]("python/README.md", README, names, ref), "page check failed")
