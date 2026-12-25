#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the pyo3 package python/pyo3, verify its manifest, error classes and import order."""

import json
import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyrmathplatesshells"
MANIFEST = ROOT / "python" / "pyo3" / "Cargo.toml"
NATIVE = os.environ.get("RICEMATH_PLATES_SHELLS_PYO3")
needs_native = pytest.mark.skipif(not NATIVE, reason="RICEMATH_PLATES_SHELLS_PYO3 is not set")


def run_python(path: Path, code: str) -> dict:
    """Run code in a fresh interpreter with path first on sys.path and give its JSON output."""
    env = os.environ | {"PYTHONPATH": str(path), "PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        env=env,
        check=False,
        timeout=50,
    )
    expect(done.returncode == 0, done.stderr)
    return json.loads(done.stdout)


def expect(condition: object, message: str = "check failed") -> None:
    """Fail the test with message unless condition is true."""
    if not condition:
        pytest.fail(message)


def copy_native(folder: Path) -> Path:
    """Copy the package with the built pyo3 module into folder and give folder."""
    expect(NATIVE)
    shutil.copytree(
        PACKAGE,
        folder / "pyrmathplatesshells",
        ignore=shutil.ignore_patterns("__pycache__"),
    )
    shutil.copy(str(NATIVE), folder / "pyrmathplatesshells" / "_native_pyo3.abi3.so")
    return folder


@pytest.fixture
def with_native(tmp_path: Path) -> Path:
    """Copy the package with the built pyo3 module into a temporary folder."""
    return copy_native(tmp_path)


def test_pyo3_package_builds_outside_the_workspace() -> None:
    """When cargo metadata runs at the root, python/pyo3 is not a workspace member."""
    done = subprocess.run(
        ["/usr/bin/env", "cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
        capture_output=True,
        text=True,
        cwd=ROOT,
        check=True,
        timeout=50,
    )
    metadata = json.loads(done.stdout)
    members = [p["manifest_path"] for p in metadata["packages"]]
    expect(all("python/pyo3" not in Path(m).as_posix() for m in members))
    expect((MANIFEST.parent / "Cargo.lock").is_file())
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    expect("python/pyo3" in root["workspace"]["exclude"])


def test_pyo3_manifest_is_pinned_and_abi3() -> None:
    """When python/pyo3/Cargo.toml is parsed, pyo3 is pinned with abi3 and the crate is a cdylib."""
    manifest = tomllib.loads(MANIFEST.read_text())
    pyo3 = manifest["dependencies"]["pyo3"]
    expect(pyo3["version"].startswith("="))
    expect(set(pyo3["features"]) == {"extension-module"})
    expect(manifest["features"]["default"] == ["abi3"])
    expect(manifest["features"]["abi3"] == ["pyo3/abi3-py311"])
    expect(manifest["features"]["free-threaded"] == [])
    expect(manifest["lib"]["crate-type"] == ["cdylib"])
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    expect(manifest["lints"] == {"workspace": True})
    expect(manifest["workspace"]["lints"] == root["lints"])


CLASSES = """
import json
import pyrmathplatesshells
from pyrmathplatesshells import _errors, _native, _native_pyo3 as n
names = ["PlatesShellsError", "InvalidInputError", "NullPointerError", "PanicError", "UnknownError"]
out = {}
for name in names:
    for side, mod in (("ctypes", _errors), ("pyo3", n)):
        cls = getattr(mod, name)
        out[side + name] = [cls.__name__, [b.__name__ for b in cls.__mro__],
                            sorted(getattr(cls, "__annotations__", {}))]
out["ctypes_status"] = {k: v.__name__ for k, v in _errors.CTYPES_ERRORS.items()}
out["pyo3_status"] = {k: v.__name__ for k, v in n.ERRORS.items()}
d = _native.ErrorDetail(code=1, field=b"e", reason=b"x", set=1, expected=7)
e = n.InvalidInputError(1, d)
out["fields"] = [e.status, e.kind, e.kind_name, e.name, e.reason, e.position, e.expected, e.found]
c = _errors.InvalidInputError(1, d)
out["ctypes_fields"] = [
    c.status, c.kind, c.kind_name, c.name, c.reason, c.position, c.expected, c.found,
]
print(json.dumps(out))
"""


@needs_native
def test_error_classes_match_the_ctypes_layer(with_native: Path) -> None:
    """When each class is compared, name, bases, fields and status number are equal."""
    out = run_python(with_native, CLASSES)
    for name in (
        "PlatesShellsError",
        "InvalidInputError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
    ):
        expect(out["ctypes" + name] == out["pyo3" + name])
    expect(out["ctypes_status"] == out["pyo3_status"])
    expect(out["fields"] == out["ctypes_fields"])


STATUSES = (1, 2, 3, 4, 5, 255, 257, 513, 770, 1028)
STATUS = f"""
STATUSES = {STATUSES!r}
import json
from pyrmathplatesshells import _errors, _native, _native_pyo3 as n
out = []
for status in STATUSES:
    d = _native.ErrorDetail(code=status, field=b"nu", reason=b"must be in range")
    try:
        c = _errors.CTYPES_ERRORS.get(status & 255, _errors.UnknownError)(status, d)
        n.raise_status(status, "nu", "must be in range")
    except n.PlatesShellsError as e:
        names = [type(c).__name__, type(e).__name__]
        out.append([status, *names, str(c), str(e), c.position, e.position])
try:
    n.raise_invalid_input("nu", "must be in range", [["e"], ["h"], ["nu"]])
except n.InvalidInputError as e:
    d = _native.ErrorDetail(code=e.status, field=b"nu", reason=b"must be in range")
    c = _errors.InvalidInputError(e.status, d)
    names = [type(c).__name__, type(e).__name__]
    out.append([e.status, *names, str(c), str(e), c.position, e.position])
print(json.dumps(out))
"""


@needs_native
def test_status_maps_to_the_same_error_class(with_native: Path) -> None:
    """When the pyo3 module raises for a C status, class and message equal the ctypes ones."""
    out = run_python(with_native, STATUS)
    expect(len(out) == len(STATUSES) + 1)
    for _status, c_class, n_class, c_text, n_text, c_pos, n_pos in out:
        expect((c_class, c_text, c_pos) == (n_class, n_text, n_pos))
    expect(out[-1][0] == 3 * 256 + 1)


IMPORT = """
import json
import pyrmathplatesshells as p
from pyrmathplatesshells import _errors
print(json.dumps([getattr(_errors.native, "__name__", None), p.InvalidInputError.__module__,
                  _errors.ACTIVE.__name__]))
"""


def test_fallback_to_ctypes(tmp_path: Path) -> None:
    """When the pyo3 module is absent, the ctypes layer is in use."""
    shutil.copytree(
        PACKAGE,
        tmp_path / "pyrmathplatesshells",
        ignore=shutil.ignore_patterns("__pycache__", "*.so"),
    )
    expect(
        run_python(tmp_path, IMPORT)
        == [
            None,
            "pyrmathplatesshells._errors",
            "pyrmathplatesshells._errors",
        ],
    )


@needs_native
def test_pyo3_module_preferred(with_native: Path) -> None:
    """When the pyo3 module is built, pyrmathplatesshells._native_pyo3 is the module in use."""
    name = "pyrmathplatesshells._native_pyo3"
    expect(run_python(with_native, IMPORT) == [name, name, name])
