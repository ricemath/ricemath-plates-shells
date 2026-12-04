# Copyright (c) 2026 Kevin J. Rice
"""Exceptions carrying the status and detail of one native call."""

from ._native import LIB, ErrorDetail


class PlatesShellsError(Exception):
    """Native failure with its argument position and optional numeric details."""

    expected: int | None
    found: int | None
    index: int | None
    expected_value: float | None
    found_value: float | None

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy the caller-owned detail before its storage is released."""
        self.status, self.kind = status, LIB.rm_platesshells_error_kind(status)
        self.kind_name = LIB.rm_platesshells_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            setattr(self, name, getattr(detail, name) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason} (status {status})")


class InvalidInputError(PlatesShellsError, ValueError):
    """The native core refused an input."""


class NullPointerError(PlatesShellsError, ValueError):
    """A required native pointer was null."""


class PanicError(PlatesShellsError, ArithmeticError):
    """The native library caught a panic."""


class UnknownError(PlatesShellsError, ArithmeticError):
    """The native library returned an unknown failure."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the matching exception unless the call succeeded."""
    if code:
        errors = {1: InvalidInputError, 2: NullPointerError, 3: PanicError, 4: UnknownError}
        raise errors.get(code & 255, UnknownError)(code, detail)
