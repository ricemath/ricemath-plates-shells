#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, compare names, signatures, errors and buffers."""

import importlib.util
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from test_pyo3 import NATIVE, PACKAGE, ROOT, expect, needs_native, run_python

FORMS = 38  # 19 functions, each with an f64 and an f32 form
MIN_SUCCESSES = 30  # the sample inputs are valid for nearly every form

COMMON = """
import array, inspect, json, math
import pyrmplatesshells as p
from pyrmplatesshells import _functions, _native, _native_pyo3 as n
plate = p.Plate(200e9, 0.01, 0.3)
values = {"edge": p.Edge.Clamped, "a": 1.0, "b": 0.4, "q": 1e4, "p": 1e3, "r": 0.5, "c": 0.3,
          "radius": 2.0, "loads": (10.0, 5.0), "x": 0.1, "g": 1e3, "s": 2.0, "phi": 0.5,
          "alpha": 0.5, "r0": 3.0, "size": (2.0, 1.0), "at": (1.0, 0.5), "terms": 9,
          "load": (1.0, 0.5), "patch": (1.0, 0.5, 0.4, 0.2), "plate": plate}
def call(f, args):
    try:
        r = f(**args)
        return ["ok", type(r).__qualname__, type(r).__module__,
                [repr(getattr(r, k)) for k in r.__dataclass_fields__]]
    except Exception as e:
        return ["error", type(e).__qualname__, str(e), getattr(e, "position", None)]
def params(name):
    return inspect.signature(_functions.FUNCTIONS[name]).parameters
"""

NAMES = (
    COMMON
    + """
out = {"ctypes": sorted(_functions.FUNCTIONS),
       "pyo3": sorted(k for k, v in vars(n).items() if callable(v) and not isinstance(v, type)
                      and not k.startswith("_")
                      and k not in ("raise_status", "raise_invalid_input"))}
out["sig"] = {}
for name, f in _functions.FUNCTIONS.items():
    s = [inspect.signature(f), inspect.signature(getattr(n, name))]
    out["sig"][name] = [[(q.name, str(q.kind), repr(q.default)) for q in x.parameters.values()]
                        for x in s]
out["calls"] = {}
for name, f in _functions.FUNCTIONS.items():
    good = {k: values[k] for k in params(name)}
    bad = dict(good)
    if "plate" in bad:
        bad["plate"] = p.Plate(-1.0, 0.01, 0.3)
    else:
        bad = {k: math.nan for k in bad}
    out["calls"][name] = [call(f, good), call(getattr(n, name), good),
                          call(f, bad), call(getattr(n, name), bad)]
print(json.dumps(out))
"""
)


def copy_package(path: Path) -> Path:
    """Copy the package with the built pyo3 module into path."""
    package = path / "pyrmplatesshells"
    shutil.copytree(PACKAGE, package, ignore=shutil.ignore_patterns("__pycache__"))
    shutil.copy(str(NATIVE), package / "_native_pyo3.abi3.so")
    return path


@pytest.fixture
def native_copy(tmp_path: Path) -> Path:
    """Give the package with the built pyo3 module in a temporary folder."""
    return copy_package(tmp_path)


@pytest.fixture(scope="module")
def parity(tmp_path_factory: pytest.TempPathFactory) -> dict:
    """Run the comparison script once in a fresh interpreter with the built module."""
    if not NATIVE:
        pytest.skip("RICEMATH_PLATES_SHELLS_PYO3 is not set")
    return run_python(copy_package(tmp_path_factory.mktemp("parity")), NAMES)


def test_same_public_names(parity: dict) -> None:
    """When the public names are compared, each name exists in both layers."""
    expect(len(parity["ctypes"]) == FORMS)
    expect(parity["ctypes"] == parity["pyo3"], str(set(parity["ctypes"]) ^ set(parity["pyo3"])))


def test_same_signatures(parity: dict) -> None:
    """When inspect.signature of both forms is compared, names, kinds and defaults are equal."""
    for name, (ctypes_sig, pyo3_sig) in parity["sig"].items():
        expect(ctypes_sig == pyo3_sig, f"{name}: {ctypes_sig} != {pyo3_sig}")


def test_same_error_classes(parity: dict) -> None:
    """When an invalid input goes through both layers, error class and message are equal."""
    for name, (_, _, ctypes_bad, pyo3_bad) in parity["calls"].items():
        expect(ctypes_bad[0] == "error", f"{name}: {ctypes_bad}")
        expect(ctypes_bad == pyo3_bad, f"{name}: {ctypes_bad} != {pyo3_bad}")


def test_f64_and_f32_forms(parity: dict) -> None:
    """When both forms are called, the result type and the values equal those of ctypes."""
    successes = 0
    for name, (ctypes_good, pyo3_good, _, _) in parity["calls"].items():
        expect(ctypes_good == pyo3_good, f"{name}: {ctypes_good} != {pyo3_good}")
        successes += ctypes_good[0] == "ok"
        expect(name.removesuffix("_f32") + "_f32" in parity["pyo3"])
    expect(successes >= MIN_SUCCESSES, f"only {successes} calls succeeded")


BUFFERS = (
    COMMON
    + """
out = []
args = {k: values[k] for k in params("navier_point")}
cases = [("array", array.array("d", [2.0, 1.0])),
         ("bytes", memoryview(array.array("d", [2.0, 1.0]).tobytes()).cast("d")),
         ("strided", memoryview(array.array("d", [2.0, 9.0, 1.0, 9.0]))[::2]),
         ("short", array.array("d", [2.0])),
         ("list", [2.0, 1.0])]
for label, size in cases:
    a = dict(args, size=size)
    out.append([label, call(_functions.FUNCTIONS["navier_point"], a), call(n.navier_point, a)])
a = dict(args, size=array.array("f", [2.0, 1.0]), load=array.array("f", [1.0, 0.5]))
out.append(["f32", call(_functions.FUNCTIONS["navier_point_f32"], a), call(n.navier_point_f32, a)])
print(json.dumps(out))
"""
)


@needs_native
def test_buffer_protocol_inputs(native_copy: Path) -> None:
    """When buffers are passed, contiguous ones work and a strided one raises the ctypes class."""
    out = run_python(native_copy, BUFFERS)
    for label, ctypes_result, pyo3_result in out:
        expect(ctypes_result == pyo3_result, f"{label}: {ctypes_result} != {pyo3_result}")
        expected = {"strided": "TypeError", "short": "ValueError"}.get(label)
        expect(ctypes_result[1] == expected if expected else ctypes_result[0] == "ok", label)


def test_no_unsafe_and_no_numpy() -> None:
    """When python/pyo3 is searched, there is no unsafe block and no numpy dependency."""
    package = ROOT / "python" / "pyo3"
    for source in (package / "src").rglob("*.rs"):
        expect(not re.search(r"\bunsafe\b", source.read_text()), str(source))
    manifest = (package / "Cargo.toml").read_text()
    expect("numpy" not in manifest)
    expect("numpy" not in (package / "Cargo.lock").read_text())


@needs_native
def test_stubs_match(native_copy: Path) -> None:
    """When mypy.stubtest checks the stubs against the pyo3 module, there is no error."""
    if importlib.util.find_spec("mypy") is None:
        pytest.skip("mypy is not installed")
    done = subprocess.run(
        [sys.executable, "-m", "mypy.stubtest", "pyrmplatesshells._native_pyo3"],
        capture_output=True,
        text=True,
        cwd=native_copy,
        env={"PYTHONPATH": str(native_copy), "MYPYPATH": str(native_copy), "PATH": "/usr/bin"},
        check=False,
        timeout=55,
    )
    expect(done.returncode == 0, done.stdout + done.stderr)
