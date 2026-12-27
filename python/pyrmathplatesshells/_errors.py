# Copyright (c) 2026 Kevin J. Rice
"""Exceptions carrying the status and detail of one native call."""

import sys

from ._native import LIB, ErrorDetail


class PlatesShellsError(Exception):
    """Native failure with its argument position and optional numeric details."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None
    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy the caller-owned detail before its storage is released."""
        self.status = status
        self.kind = LIB.rm_platesshells_error_kind(status)
        self.kind_name = LIB.rm_platesshells_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        self.expected = detail.expected if detail.set & (1 << 0) else None
        self.found = detail.found if detail.set & (1 << 1) else None
        self.index = detail.index if detail.set & (1 << 2) else None
        self.expected_value = detail.expected_value if detail.set & (1 << 3) else None
        self.found_value = detail.found_value if detail.set & (1 << 4) else None
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason} (status {status})")


class InvalidInputError(PlatesShellsError, ValueError):
    """The native core refused an input."""


class NullPointerError(PlatesShellsError, ValueError):
    """A required native pointer was null."""


class PanicError(PlatesShellsError, ArithmeticError):
    """The native library caught a panic."""


class UnknownError(PlatesShellsError, ArithmeticError):
    """The native library returned an unknown failure."""


CTYPES_ERRORS = {1: InvalidInputError, 2: NullPointerError, 3: PanicError, 4: UnknownError}

try:
    from . import _native_pyo3 as native  # type: ignore[attr-defined]
except ImportError:
    native = None

ACTIVE = native or sys.modules[__name__]
ERRORS = native.ERRORS if native else CTYPES_ERRORS


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the matching exception unless the call succeeded."""
    if code:
        raise ERRORS.get(code & 255, ERRORS[4])(code, detail)
