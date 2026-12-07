#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given C failure statuses, verify Python exception classes and copied details."""

import ctypes as ct

import pytest
import ricemath_plates_shells as plates
from ricemath_plates_shells import _errors, _native


@pytest.mark.parametrize(
    ("kind", "kind_name", "error_class"),
    [
        (1, "invalid_input", plates.InvalidInputError),
        (2, "null_pointer", plates.NullPointerError),
        (3, "panic", plates.PanicError),
        (4, "unknown_error", plates.UnknownError),
    ],
)
@pytest.mark.parametrize("position", [None, 0, 3])
def test_status_class_and_details(
    kind: int,
    kind_name: str,
    error_class: type[plates.PlatesShellsError],
    position: int | None,
) -> None:
    """When a status is mapped, its class, kind, field, reason and position survive."""
    code = kind if position is None else kind | ((position + 1) << 8)
    detail = _native.ErrorDetail(code=code, field=b"out", reason=b"native failure")
    with pytest.raises(error_class) as caught:
        _errors.check(code, detail)
    error = caught.value
    # The exception must own its detail after the caller reuses the C buffer.
    ct.memset(ct.byref(detail), 0, ct.sizeof(detail))
    actual = (
        type(error),
        error.status,
        error.kind,
        error.kind_name,
        error.name,
        error.reason,
        error.position,
    )
    expected = (error_class, code, kind, kind_name, "out", "native failure", position)
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def test_success_does_not_raise() -> None:
    """Given status zero, when mapped, then even a stale detail raises no error."""
    _errors.check(0, _native.ErrorDetail(code=3, reason=b"stale failure"))
