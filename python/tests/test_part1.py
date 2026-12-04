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
NAMES = tuple(row[0] for row in _native.CALLS[:9])


def verify(actual: object, expected: object) -> None:
    """Fail with both values while keeping checks independent of Python optimization."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits_and_errors(name: str, suffix: str) -> None:
    """When fixtures run, results preserve Rust bits and errors preserve C details."""
    valid, invalid = set(), 0
    function = getattr(plates, name + suffix)
    precision = "f32" if suffix else "f64"
    for row in Path(os.environ["RICEMATH_PLATES_SHELLS_RESULTS"]).read_text().splitlines():
        if not row.startswith(f"R\t{precision}\t"):
            continue
        _, _, _, label, arguments, output, status, field = row.split("\t")
        if label.split("/")[0] != name:
            continue
        scalars = [struct.unpack(">d", bytes.fromhex(v))[0] for v in arguments.split(",")]
        values: list[object] = scalars.copy()
        params = list(inspect.signature(function).parameters)
        if params[0] == "plate":
            values[:3] = [plates.Plate(*scalars[:3])]
            if "edge" in params:
                values[1] = int(scalars[3])
        if name == "cylinder_edge":
            values[2:4] = [tuple(values[2:4])]
        if int(status):
            with pytest.raises(plates.InvalidInputError) as caught:
                function(*values)
            detail = _native.ErrorDetail()
            native = getattr(_native.LIB, "rm_platesshells_" + name + suffix)
            result = native.argtypes[-2]._type_()
            inputs = _native.arguments(name + suffix, tuple(values))
            code = native(*inputs, ct.byref(result), ct.byref(detail))
            error = caught.value
            verify(
                (error.status, error.name, error.reason, error.position),
                (code, field, detail.reason.decode(), (code >> 8) - 1 if code >> 8 else None),
            )
            verify((error.kind, error.kind_name), (1, "invalid_input"))
            verify(native.restype, ct.c_int32)
            verify(
                (error.expected, error.found, error.index, error.expected_value, error.found_value),
                tuple(
                    getattr(detail, key) if detail.set & (1 << i) else None
                    for i, key in enumerate(
                        ("expected", "found", "index", "expected_value", "found_value"),
                    )
                ),
            )
            invalid += 1
        else:
            result = function(*values)
            # Hex comes from one Rust core run; f32 results are packed back to their native bits.
            fmt = "<f" if suffix else "<d"
            expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in output.split(",")]
            got = [struct.pack(fmt, v) for v in vars(result).values()]
            verify(got, [struct.pack(fmt, v) for v in expected])
            valid.add(arguments)
    verify(len(valid) > 1, expected=True)
    verify(bool(invalid), expected=True)


def test_public_stub_and_version() -> None:
    """When exports are inspected, stubs match signatures and the native version."""
    stub = ast.parse((ROOT / "python/ricemath_plates_shells/__init__.pyi").read_text())
    definitions: dict[str, ast.AST] = {
        node.name: node for node in stub.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for node in stub.body:
        if isinstance(node, ast.ImportFrom):
            definitions.update({alias.asname or alias.name: node for alias in node.names})
        if (
            isinstance(node, ast.Assign)
            and isinstance(node.targets[0], ast.Name)
            and node.targets[0].id.endswith("_f32")
            and isinstance(node.value, ast.Name)
        ):
            definitions[node.targets[0].id] = definitions[node.value.id]
    for name in plates.__all__:
        verify(name in definitions, expected=True)
        if inspect.isfunction(getattr(plates, name)):
            params = list(inspect.signature(getattr(plates, name)).parameters)
            definition = definitions[name]
            if not isinstance(definition, ast.FunctionDef):
                pytest.fail(f"Missing function stub for {name}")
            verify(params, [arg.arg for arg in definition.args.args])
            function = getattr(plates, name)
            verify(bool(function.__doc__), expected=True)
            verify(function.__signature__, inspect.signature(function))
    verify(f'version = "{plates.__version__}"' in (ROOT / "Cargo.toml").read_text(), expected=True)


def test_missing_library() -> None:
    """When an explicit library is missing, import names both searched locations."""
    missing = str(ROOT / "target/no-such-library")
    process = subprocess.run(
        [sys.executable, "-c", "import ricemath_plates_shells"],
        env=os.environ | {"RICEMATH_PLATES_SHELLS_LIB": missing},
        capture_output=True,
        check=False,
        text=True,
    )
    verify(bool(process.returncode), expected=True)
    for text in ("LibraryNotFoundError", missing, "target/release"):
        verify(text in process.stderr, expected=True)
