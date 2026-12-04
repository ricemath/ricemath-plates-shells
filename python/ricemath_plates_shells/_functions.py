# Copyright (c) 2026 Kevin J. Rice
"""Immutable Python values and signature-preserving native call factory."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from . import _errors, _native

Edge = IntEnum("Edge", {"SimplySupported": 0, "Clamped": 1})
TYPES = {}
for _key, _name in {
    "plate": "Plate",
    "out5": "Result5",
    "out4": "Result4",
    "out2": "Result2",
}.items():
    _fields = [(field, float) for field in _native.FIELDS[_key].split()]
    TYPES[_key] = make_dataclass(_name, _fields, frozen=True, namespace={"__module__": __package__})


def factory(name: str, params: str, out: str) -> Callable:
    """Build a bound call with the Rust parameter names and owned C storage."""
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params.split()])
    precision = int(name.endswith("_f32"))

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = _native.arguments(name, tuple(bound.arguments.values()))
        result, detail = _native.RESULTS[out][precision](), _native.ErrorDetail()
        native = getattr(_native.LIB, "rm_platesshells_" + name)
        code = native(*values, ct.byref(result), ct.byref(detail))
        _errors.check(code, detail)
        return TYPES[out](*(getattr(result, field) for field in _native.FIELDS[out].split()))

    function.__name__, function.__doc__ = name, f"Compute {name}; consistent units and radians."
    function.__signature__ = signature
    function.__annotations__ = {
        p: {"plate": TYPES["plate"], "edge": Edge, "loads": tuple[float, float]}.get(p, float)
        for p in params.split()
    }
    function.__annotations__["return"] = TYPES[out]
    return function


FUNCTIONS = {
    name + suffix: factory(name + suffix, params, out)
    for name, params, out in _native.CALLS[:9]
    for suffix in ("", "_f32")
}
exports = list(FUNCTIONS) + [value.__name__ for value in TYPES.values()]
exports += ["Edge", "LibraryNotFoundError"]
exports += [name for name in vars(_errors) if name.endswith("Error")]
