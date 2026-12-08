#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the maturin build files and the installed wheel, verify that the wheel uses pyo3."""

import importlib
import importlib.machinery
import os
import re
import tomllib
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL_ENV = "RICEMATH_PLATES_SHELLS_WHEEL"
REQUIRE_ENV = "RICEMATH_PLATES_SHELLS_REQUIRE_PYO3"
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
PLATFORMS = {
    ("ubuntu-24.04", "x86_64"),
    ("ubuntu-24.04-arm", "aarch64"),
    ("macos-13", "x86_64"),
    ("macos-14", "arm64"),
    ("windows-2022", "AMD64"),
}
CTYPES_FILES = ("_native.py", "_functions.py", "_errors.py", "__init__.py", "py.typed")


def expect(condition: object, message: str = "check failed") -> None:
    """Fail the test with message unless condition is true."""
    if not condition:
        pytest.fail(message)


def wheel_path() -> Path:
    """Give the wheel that the gate installed; skip when no wheel step runs."""
    path = os.environ.get(WHEEL_ENV)
    if not path:
        expect(not os.environ.get(REQUIRE_ENV), f"{WHEEL_ENV} must name the installed wheel")
        pytest.skip(f"{WHEEL_ENV} is not set")
    return Path(path)


def test_maturin_build_settings() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    expect(project["build-system"]["build-backend"] == "maturin")
    maturin = project["tool"]["maturin"]
    expect(maturin["bindings"] == "pyo3")
    expect(maturin["module-name"] == "pyrmathplatesshells._native_pyo3")
    expect(any(f.startswith("pyo3/abi3") for f in maturin["features"]), "abi3 feature missing")
    manifest = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    pyo3 = manifest["dependencies"]["pyo3"]
    expect(pyo3["version"] == "=0.30.1")
    expect("abi3-py311" in pyo3["features"])


def test_workflow_builds_without_publish() -> None:
    """Given wheels.yml, when read, then maturin-action builds every platform, and only the publish job uploads."""
    text = WORKFLOW.read_text(encoding="utf-8")
    expect(re.search(r"^\s*- uses: PyO3/maturin-action@[0-9a-f]{40} ", text, re.MULTILINE))
    rows = set(re.findall(r"\{ os: ([\w.-]+), arch: (\w+),", text))
    expect(rows == PLATFORMS, f"platforms {sorted(rows)}")
    expect("secrets." not in text, "the workflow reads a secret")
    build, _, publish = text.partition("\n  publish:\n")
    expect(publish != "", "no publish job")
    for word in ("upload ", "twine"):
        lines = [line for line in build.splitlines() if not line.lstrip().startswith("#")]
        expect(not any(word in line.lower() for line in lines), f"build jobs have {word!r}")


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the call overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    expect("pyrmathplatesshells._native_pyo3" in text)
    expect(re.search(r"wheel uses the\s+compiled pyo3 module", text), "no wheel sentence")
    expect(re.search(r"^#+ .*call overhead", text, re.MULTILINE | re.IGNORECASE), "no note")


def test_wheel_holds_both_layers() -> None:
    """Given the installed wheel, when its file list is read, then it holds both layers."""
    names = zipfile.ZipFile(wheel_path()).namelist()
    native = [n for n in names if re.fullmatch(r"pyrmathplatesshells/_native_pyo3\..*(so|pyd)", n)]
    expect(len(native) == 1, f"pyo3 extension modules {native}")
    for name in CTYPES_FILES:
        expect(f"pyrmathplatesshells/{name}" in names, f"wheel does not hold {name}")
    expect(any(n.startswith("pyrmathplatesshells/_lib/") for n in names), "no C library")


def test_installed_wheel_uses_pyo3() -> None:
    """Given the wheel, when pyrmathplatesshells imports, then pyo3 is in use."""
    wheel_path()
    plates = importlib.import_module("pyrmathplatesshells")
    native = importlib.import_module("pyrmathplatesshells._native_pyo3")
    plates_file = plates.__file__
    if plates_file is None:
        pytest.fail("pyrmathplatesshells has no __file__")
    expect("wheel-venv" in Path(plates_file).parts, f"imported from {plates_file}")
    expect(isinstance(native.__loader__, importlib.machinery.ExtensionFileLoader))
    errors = importlib.import_module("pyrmathplatesshells._errors")
    expect(errors.native is native, "the package does not use the pyo3 module")
    expect(plates.InvalidInputError is native.InvalidInputError)
