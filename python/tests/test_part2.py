#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given Rust core results, check Levy, membrane and Navier Python calls."""

import ctypes as ct
import inspect
import os
import struct
from pathlib import Path

import pytest
import ricemath_plates_shells as plates
from ricemath_plates_shells import _native

# Keep this contract independent of the native registry so a missing export fails the tests.
PARAMETERS = {
    "levy_simply_supported": "plate size q at terms",
    "levy_clamped": "plate size q at terms",
    "sphere_pressure": "p radius",
    "cylinder_pressure": "p radius",
    "cone_pressure": "p alpha r0",
    "ellipsoid_pressure": "p a b phi",
    "torus_pressure": "p a r0 phi",
    "navier_uniform": "plate size q at terms",
    "navier_patch": "plate size q patch at terms",
    "navier_point": "plate size p load at terms",
}
NAMES = tuple(PARAMETERS)


def verify(actual: object, expected: object) -> None:
    """Report unequal values without relying on Python assert statements."""
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


@pytest.fixture(scope="module")
def core_rows() -> list[list[str]]:
    """Read hex bit patterns emitted by one run of the Rust core in the gate."""
    return [
        row.split("\t")
        for row in Path(os.environ["RICEMATH_PLATES_SHELLS_RESULTS"]).read_text().splitlines()
        if row.startswith("R\t")
    ]


def inputs(params: list[str], arguments: str) -> list[object]:
    """Group the Rust scalar inputs using the public Rust parameter names."""
    scalars = iter(struct.unpack(">d", bytes.fromhex(v))[0] for v in arguments.split(","))
    values: list[object] = []
    for param in params:
        if param == "plate":
            value = plates.Plate(next(scalars), next(scalars), next(scalars))
        elif param in {"size", "at", "load", "patch"}:
            count = 4 if param == "patch" else 2
            value = tuple(next(scalars) for _ in range(count))
        elif param == "terms":
            value = int(next(scalars))
        else:
            value = next(scalars)
        values.append(value)
    verify(next(scalars, None), None)
    return values


def check_error(name: str, values: list[object], status: int, field: str) -> None:
    """Compare the Python exception with a separate, caller-owned native call."""
    native = getattr(_native.LIB, "rm_platesshells_" + name)
    converted = []
    for kind, value in zip(native.argtypes[:-2], values, strict=True):
        converted_value = value
        if isinstance(value, plates.Plate):
            converted_value = ct.byref(kind._type_(value.e, value.h, value.nu))
        elif isinstance(value, tuple):
            converted_value = (kind._type_ * len(value))(*value)
        converted.append(converted_value)
    result, detail = native.argtypes[-2]._type_(), _native.ErrorDetail()
    code = native(*converted, ct.byref(result), ct.byref(detail))
    verify(code, status)
    verify(detail.code, status)
    with pytest.raises(plates.InvalidInputError) as caught:
        getattr(plates, name)(*values)
    error = caught.value
    verify(
        (error.status, error.name, error.reason, error.position),
        (
            code,
            field,
            detail.reason.decode(),
            (code >> 8) - 1 if code >> 8 else None,
        ),
    )
    verify(error.name, detail.field.decode())
    verify((error.kind, error.kind_name), (1, "invalid_input"))


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits_and_errors(name: str, suffix: str, core_rows: list[list[str]]) -> None:
    """Given each export, valid calls match core bits and invalid calls match C details."""
    function = getattr(plates, name + suffix)
    params = PARAMETERS[name].split()
    verify(list(inspect.signature(function).parameters), params)
    verify(name + suffix in vars(plates)["__all__"], expected=True)
    precision = "f32" if suffix else "f64"
    valid, invalid = set(), 0
    for _, width, _, label, arguments, output, status, field in core_rows:
        if width != precision or label.split("/")[0] != name:
            continue
        values = inputs(params, arguments)
        if int(status):
            check_error(name + suffix, values, int(status), field)
            invalid += 1
            continue
        # Reversed keyword order must preserve the Rust argument order, including patch arrays.
        keywords = dict(reversed(list(zip(params, values, strict=True))))
        result = function(**keywords)
        verify(function(*values), result)
        # Hex is from one Rust core run; pack f32 with struct.pack("<f", v) to recover its bits.
        fmt = "<f" if suffix else "<d"
        expected = [struct.unpack(">d", bytes.fromhex(v))[0] for v in output.split(",")]
        verify(
            [struct.pack(fmt, v) for v in vars(result).values()],
            [struct.pack(fmt, v) for v in expected],
        )
        fields = ("w", "mx", "my", "mxy") if "plate" in params else ("n_meridian", "n_hoop")
        verify(tuple(vars(result)), fields)
        valid.add(arguments)
    verify(len(valid) > 1, expected=True)
    verify(bool(invalid), expected=True)
