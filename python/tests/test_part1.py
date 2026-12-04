#!/usr/bin/env python3
# Copyright (c) Kevin J. Rice
"""Given the native library, verify Python signatures, core bits, and call details."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

CHECK = TestCase()

import pytest
import ricemath_plates_shells as plates
from ricemath_plates_shells import _native

ROOT = Path(__file__).resolve().parents[2]
NAMES = (
    "circular_uniform",
    "annular_uniform",
    "annular_inner_load",
    "circular_point",
    "circular_patch",
    "cylinder_edge",
    "spherical_dome_weight",
    "spherical_dome_snow",
    "conical_roof_weight",
)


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
        if name == "cylinder_edge":
            values[2:4] = [tuple(values[2:4])]
        if int(status):
            with pytest.raises(plates.InvalidInputError) as caught:
                function(*values)
            detail = _native.ErrorDetail()
            native_args = _native.arguments(name + suffix, values)
            result = _native.RESULTS[
                "out5"
                if name.startswith(("circular", "annular"))
                else "out4"
                if name == "cylinder_edge"
                else "out2"
            ][bool(suffix)]()
            code = getattr(_native.LIB, "rm_platesshells_" + name + suffix)(
                *native_args, ct.byref(result), ct.byref(detail)
            )
            error = caught.value
            CHECK.assertEqual(
                (error.status, error.name, error.reason, error.position),
                (code, field, detail.reason.decode(), (code >> 8) - 1 if code >> 8 else None),
            )
            CHECK.assertEqual((error.kind, error.kind_name), (1, "invalid_input"))
            invalid += 1
        else:
            result = function(*values)
            # Hex comes from one Rust core run; f32 results are packed back to their native bits.
            fmt = "<f" if suffix else "<d"
            expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in output.split(",")]
            CHECK.assertEqual(
                [struct.pack(fmt, v) for v in vars(result).values()],
                [struct.pack(fmt, v) for v in expected],
            )
            valid.add(arguments)
    CHECK.assertGreater(len(valid), 1)
    CHECK.assertTrue(invalid)


def test_public_stub_and_version() -> None:
    """When exports are inspected, stubs match signatures and the native version."""
    stub = ast.parse((ROOT / "python/ricemath_plates_shells/__init__.pyi").read_text())
    definitions = {
        node.name: node for node in stub.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in plates.__all__:
        CHECK.assertIn(name, definitions)
        if inspect.isfunction(getattr(plates, name)):
            CHECK.assertEqual(
                list(inspect.signature(getattr(plates, name)).parameters),
                [arg.arg for arg in definitions[name].args.args],
            )
    CHECK.assertIn(f'version = "{plates.__version__}"', (ROOT / "Cargo.toml").read_text())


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
    CHECK.assertNotEqual(process.returncode, 0)
    CHECK.assertIn("LibraryNotFoundError", process.stderr)
    CHECK.assertIn(missing, process.stderr)
    CHECK.assertIn("target/release", process.stderr)
