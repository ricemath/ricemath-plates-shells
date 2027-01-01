# Copyright (c) 2026 Kevin J. Rice
"""Checked real input dispatch without importing an optional numerical package."""

import math
import sys
from fractions import Fraction
from typing import cast

from ._forms_generated import FORMS

CONTROL = frozenset(("edge", "edges", "terms"))
Real = float | int | Fraction


def leaves(value: object) -> tuple:
    """Collect the real fields of an already normalized argument."""
    if hasattr(value, "e"):
        return tuple(getattr(value, field) for field in ("e", "h", "nu"))
    return tuple(value) if isinstance(value, (tuple, list)) else (value,)


def plain(value: Real) -> float:
    """Refuse integer rounding, including a Fraction whose denominator is one."""
    if isinstance(value, (str, bytes, bytearray)):
        message = "a real input must be a number"
        raise TypeError(message)
    converted = float(value)
    integer = isinstance(value, int) or (isinstance(value, Fraction) and value.denominator == 1)
    if integer and (not math.isfinite(converted) or int(converted) != value):
        message = "integer cannot be represented exactly as a float"
        raise ValueError(message)
    return converted


def convert(value: object, mode: str) -> object:
    """Preserve records and arrays while checking each scalar before C conversion."""
    if hasattr(value, "e"):
        return type(value)(*(convert(v, mode) for v in leaves(value)))
    if isinstance(value, tuple):
        return tuple(convert(v, mode) for v in value)
    scalar = cast("Real", value)
    if mode == "ratio":
        return Fraction(scalar)
    converted = plain(scalar)
    if (
        mode == "f32"
        and math.isfinite(converted)
        and abs(converted) > float.fromhex("0x1.fffffep127")
    ):
        message = "real input exceeds the range of f32"
        raise ValueError(message)
    return converted


def select(name: str, arguments: dict) -> tuple[str, dict]:
    """Choose a table-backed form using every real field, excluding control arguments."""
    base = name.removesuffix("_f32")
    values = tuple(
        v for key, value in arguments.items() if key not in CONTROL for v in leaves(value)
    )
    reject_bool(arguments)
    numpy = sys.modules.get("numpy")
    single = getattr(numpy, "float32", type(None))
    all_single = bool(values) and all(isinstance(value, single) for value in values)
    exact = any(isinstance(value, (int, Fraction)) for value in values)
    mode = "f32" if name.endswith("_f32") or all_single else "plain"
    if (
        mode == "plain"
        and exact
        and not any(isinstance(value, (float, single)) for value in values)
    ):
        mode = "ratio"
    if mode != "plain" and mode not in FORMS[base]:
        message = f"{base}: the {mode} form is unavailable; see Number types"
        raise TypeError(message)
    converted = {
        key: value if key in CONTROL else convert(value, mode) for key, value in arguments.items()
    }
    return base + ("" if mode == "plain" else "_" + mode), converted


def reject_bool(arguments: dict) -> None:
    """Refuse boolean real fields before either measured or plain dispatch."""
    if any(
        isinstance(v, bool)
        for key, value in arguments.items()
        if key not in CONTROL
        for v in leaves(value)
    ):
        message = "bool is not a real input"
        raise TypeError(message)
