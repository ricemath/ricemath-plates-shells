#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the native library, verify Python signatures, core bits, and call details."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_plates_shells as plates
from ricemath_plates_shells import _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = [
    "circular_uniform",
    "annular_uniform",
    "annular_inner_load",
    "circular_point",
    "circular_patch",
    "cylinder_edge",
    "spherical_dome_weight",
    "spherical_dome_snow",
    "conical_roof_weight",
]


def verify(actual: object, expected: object) -> None:
    """Fail with both values while keeping checks independent of Python optimization."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits_and_errors(name: str, suffix: str) -> None:
    """When fixtures run, results preserve Rust bits and errors preserve C details."""
    rows = Path(os.environ["RICEMATH_PLATES_SHELLS_RESULTS"]).read_text().splitlines()
    valid, invalid = set(), 0
    function = getattr(plates, name + suffix)
    for row in rows:
        if not row.startswith("R\t"):
            continue
        _, precision, _, label, arguments, output, status, field = row.split("\t")
        if precision != ("f32" if suffix else "f64") or label.split("/")[0] != name:
            continue
        values = [struct.unpack(">d", bytes.fromhex(v))[0] for v in arguments.split(",")]
        params = list(inspect.signature(function).parameters)
        if params[0] == "plate":
            values[:3] = [plates.Plate(*values[:3])]
            if "edge" in params:
                values[1] = int(values[1])
        if name == "cylinder_edge":
            values[2:4] = [tuple(values[2:4])]
        if int(status):
            with pytest.raises(plates.InvalidInputError) as caught:
                function(*values)
            detail = _native.ErrorDetail()
            native_args = _native.arguments(name + suffix, values)
            result = getattr(_native.LIB, "rm_platesshells_" + name + suffix).argtypes[-2]._type_()
            code = getattr(_native.LIB, "rm_platesshells_" + name + suffix)(
                *native_args,
                ct.byref(result),
                ct.byref(detail),
            )
            error = caught.value
            verify(
                (error.status, error.name, error.reason, error.position),
                (code, field, detail.reason.decode(), (code >> 8) - 1 if code >> 8 else None),
            )
            verify((error.kind, error.kind_name), (1, "invalid_input"))
            invalid += 1
        else:
            result = function(*values)
            # Hex comes from one Rust core run; f32 results are packed back to their native bits.
            fmt = "<f" if suffix else "<d"
            expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in output.split(",")]
            verify(
                [struct.pack(fmt, v) for v in vars(result).values()],
                [struct.pack(fmt, v) for v in expected],
            )
            valid.add(arguments)
    verify(len(valid) > 1, expected=True)
    verify(bool(invalid), expected=True)


def test_public_stub_and_version() -> None:
    """When exports are inspected, stubs match signatures and the native version."""
    stub = ast.parse((ROOT / "python/ricemath_plates_shells/__init__.pyi").read_text())
    definitions = {
        node.name: node for node in stub.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for node in stub.body:
        if isinstance(node, ast.Assign):
            definitions[node.targets[0].id] = definitions[node.value.id]
    for name in plates.__all__:
        verify(name in definitions, expected=True)
        if inspect.isfunction(getattr(plates, name)):
            verify(
                list(inspect.signature(getattr(plates, name)).parameters),
                [arg.arg for arg in definitions[name].args.args],
            )
    verify(f'version = "{plates.__version__}"' in (ROOT / "Cargo.toml").read_text(), expected=True)


def test_missing_library() -> None:
    """When an explicit library is missing, import names both searched locations."""
    missing = str(ROOT / "target/no-such-library")
    process = subprocess.run(
        [sys.executable, "-c", "import ricemath_plates_shells"],
        env={**os.environ, "RICEMATH_PLATES_SHELLS_LIB": missing},
        capture_output=True,
        check=False,
        text=True,
    )
    verify(bool(process.returncode), expected=True)
    verify("LibraryNotFoundError" in process.stderr, expected=True)
    verify(missing in process.stderr, expected=True)
    verify("target/release" in process.stderr, expected=True)
