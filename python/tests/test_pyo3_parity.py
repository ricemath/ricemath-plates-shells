#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, compare names, signatures, errors and buffers."""

import importlib.util
import re
import subprocess
import sys
from pathlib import Path

import pytest
from test_pyo3 import NATIVE, ROOT, expect, run_python
from test_pyo3 import with_native as copy_native

FORMS = 38  # 19 functions, each with an f64 and an f32 form
MIN_SUCCESSES = 30  # the sample inputs are valid for nearly every form

SCRIPT = """
import array, inspect, json, math
import pyrmplatesshells as p
from pyrmplatesshells import _functions, _native_pyo3 as n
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
def both(name, args):
    return [call(_functions.FUNCTIONS[name], args), call(getattr(n, name), args)]
out = {"ctypes": sorted(_functions.FUNCTIONS), "sig": {}, "calls": {}, "buffers": []}
out["pyo3"] = sorted(k for k, v in vars(n).items() if callable(v) and not isinstance(v, type)
                     and not k.startswith("_") and k not in ("raise_status", "raise_invalid_input"))
for name, f in _functions.FUNCTIONS.items():
    out["sig"][name] = [[(q.name, str(q.kind), repr(q.default)) for q in
                         inspect.signature(x).parameters.values()] for x in (f, getattr(n, name))]
    good = {k: values[k] for k in inspect.signature(f).parameters}
    bad = dict(good, plate=p.Plate(-1.0, 0.01, 0.3)) if "plate" in good else {
        k: math.nan for k in good}
    out["calls"][name] = both(name, good) + both(name, bad)
args = {k: values[k] for k in inspect.signature(n.navier_point).parameters}
for label, size in [("array", array.array("d", [2.0, 1.0])),
                    ("bytes", memoryview(array.array("d", [2.0, 1.0]).tobytes()).cast("d")),
                    ("strided", memoryview(array.array("d", [2.0, 9.0, 1.0, 9.0]))[::2]),
                    ("short", array.array("d", [2.0])), ("list", [2.0, 1.0])]:
    out["buffers"].append([label, *both("navier_point", dict(args, size=size))])
f32 = dict(args, size=array.array("f", [2.0, 1.0]), load=array.array("f", [1.0, 0.5]))
out["buffers"].append(["f32", *both("navier_point_f32", f32)])
print(json.dumps(out))
"""


@pytest.fixture(scope="module")
def native(tmp_path_factory: pytest.TempPathFactory) -> Path:
    """Give the package with the built pyo3 module in a temporary folder."""
    if not NATIVE:
        pytest.skip("RICEMATH_PLATES_SHELLS_PYO3 is not set")
    return copy_native.__wrapped__(tmp_path_factory.mktemp("parity"))


@pytest.fixture(scope="module")
def parity(native: Path) -> dict:
    """Run the comparison script once in a fresh interpreter with the built module."""
    return run_python(native, SCRIPT)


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


def test_buffer_protocol_inputs(parity: dict) -> None:
    """When buffers are passed, contiguous ones work and a strided one raises the ctypes class."""
    for label, ctypes_result, pyo3_result in parity["buffers"]:
        expect(ctypes_result == pyo3_result, f"{label}: {ctypes_result} != {pyo3_result}")
        expected = {"strided": "TypeError", "short": "ValueError"}.get(label)
        expect(ctypes_result[1] == expected if expected else ctypes_result[0] == "ok", label)


def test_no_unsafe_and_no_numpy() -> None:
    """When python/pyo3 is searched, there is no unsafe block and no numpy dependency."""
    package = ROOT / "python" / "pyo3"
    for source in (package / "src").rglob("*.rs"):
        expect(not re.search(r"\bunsafe\b", source.read_text()), str(source))
    for name in ("Cargo.toml", "Cargo.lock"):
        expect("numpy" not in (package / name).read_text(), name)


def test_stubs_match(native: Path) -> None:
    """When mypy.stubtest checks the stubs against the pyo3 module, there is no error."""
    if importlib.util.find_spec("mypy") is None:
        pytest.skip("mypy is not installed")
    command = [sys.executable, "-m", "mypy.stubtest", "pyrmplatesshells._native_pyo3"]
    env = {"PYTHONPATH": str(native), "MYPYPATH": str(native), "PATH": "/usr/bin"}
    done = subprocess.run(  # noqa: S603  (fixed command, no shell)
        command, capture_output=True, text=True, cwd=native, env=env, check=False, timeout=55
    )
    expect(done.returncode == 0, done.stdout + done.stderr)
