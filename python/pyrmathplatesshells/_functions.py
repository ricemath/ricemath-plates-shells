# Copyright (c) 2026 Kevin J. Rice
"""Immutable Python values and signature-preserving native call factory."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from typing import Final

from . import _errors, _native, _uncertain

Edge: Final[type[IntEnum]] = IntEnum("Edge", {"SimplySupported": 0, "Clamped": 1})
AnnularEdge: Final[type[IntEnum]] = IntEnum(
    "AnnularEdge",
    {"SimplySupported": 0, "Clamped": 1, "Guided": 2, "Free": 3},
)
LevyEdge: Final[type[IntEnum]] = IntEnum(
    "LevyEdge",
    {"SimplySupported": 0, "Clamped": 1, "Free": 2},
)
TYPES = {}
_names = {
    "plate": "Plate",
    "out5": "Result5",
    "out4": "Result4",
    "out2": "Result2",
    "outm": "RectangularResult",
    "outo": "OffcentreResult",
}
for _key, _name in _names.items():
    _fields = [(field, float) for field in _native.FIELDS[_key].split()]
    TYPES[_key] = make_dataclass(_name, _fields, frozen=True, namespace={"__module__": __package__})


VECTORS = {"edges": 2, "load_at": 2, "loads": 2, "size": 2, "at": 2, "load": 2, "patch": 4}


def vector(value: object, name: str, count: int) -> tuple:
    """Read count numbers from a tuple, a list or a C-contiguous buffer, as the pyo3 module does."""
    view = memoryview(value) if not isinstance(value, (tuple, list)) else None  # type: ignore[arg-type]
    if view is not None and not view.c_contiguous:
        message = f"{name}: the buffer is not contiguous"
        raise TypeError(message)
    values = tuple(value if view is None else view.tolist())  # type: ignore[arg-type]
    if len(values) != count:
        message = f"{name}: expected {count} values, found {len(values)}"
        raise ValueError(message)
    return values


PLAIN = frozenset((int, float, Edge, AnnularEdge, LevyEdge))


def factory(name: str, params: str, out: str) -> Callable:
    """Build a bound call with the Rust parameter names and owned C storage."""
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params.split()])
    result_type = _native.RESULTS[out][name.endswith("_f32")]

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        if any(type(v) not in PLAIN for v in bound.arguments.values()) and _uncertain.has_measured(
            bound.arguments,
        ):
            if name.endswith("_f32"):
                message = f"{name}: an uncertain number is not accepted by the _f32 function"
                raise TypeError(message)
            return _uncertain.call(name, out, dict(bound.arguments))
        for key, count in VECTORS.items():
            if key in bound.arguments:
                bound.arguments[key] = vector(bound.arguments[key], key, count)
        if name.removesuffix("_f32") == "levy_edges_hydrostatic":
            bound.arguments["q"] = vector(bound.arguments["q"], "q", 2)
        if "patch" in bound.arguments:
            xi, eta, u, v = bound.arguments["patch"]
            scalar = ct.c_float if name.endswith("_f32") else ct.c_double
            bound.arguments["patch"] = (scalar * 4)(xi, eta, u, v)
        values = _native.arguments(name, tuple(bound.arguments.values()))
        result, detail = result_type(), _native.ErrorDetail()
        native = getattr(_native.LIB, "rm_platesshells_" + name)
        _errors.check(native(*values, ct.byref(result), ct.byref(detail)), detail)
        return TYPES[out](*(getattr(result, field) for field in _native.FIELDS[out].split()))

    function.__name__, function.__doc__ = name, f"Compute {name}; consistent units and radians."
    function.__signature__ = signature
    annotations = {
        "plate": TYPES["plate"],
        "edge": Edge,
        "terms": int,
        "patch": tuple[float, float, float, float],
        **dict.fromkeys(("loads", "size", "at", "load"), tuple[float, float]),
    }
    function.__annotations__ = {p: annotations.get(p, float) for p in params.split()}
    function.__annotations__["return"] = TYPES[out]
    return function


FUNCTIONS = {
    name + suffix: factory(name + suffix, params, out)
    for name, params, out in _native.CALLS
    for suffix in ("", "_f32")
}
exports = list(FUNCTIONS) + [value.__name__ for value in TYPES.values()]
exports += ["AnnularEdge", "LevyEdge", "Edge", "LibraryNotFoundError", "NearLimitWarning"]
exports += [name for name in vars(_errors) if name.endswith("Error")]
