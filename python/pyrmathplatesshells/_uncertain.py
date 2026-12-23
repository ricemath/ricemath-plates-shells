# Copyright (c) 2026 Kevin J. Rice
"""Numbers with an uncertainty: objects with `nominal` and `std_dev`, via the C _propagate calls."""

import ctypes as ct
import math
import warnings
from dataclasses import make_dataclass
from numbers import Real

from . import _errors, _native

PROPAGATED = frozenset(
    [
        "circular_uniform",
        "annular_uniform",
        "annular_inner_load",
        "circular_point",
        "circular_patch",
        "spherical_dome_weight",
        "spherical_dome_snow",
        "conical_roof_weight",
        "sphere_pressure",
        "cylinder_pressure",
        "cone_pressure",
        "ellipsoid_pressure",
        "torus_pressure",
    ],
)
SIZES = {"out5": 5, "out2": 2}
NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2


class NearLimitWarning(UserWarning):
    """An input is within 2 standard deviations of a limit or seam; the result is valid."""


def is_measured(value: object) -> bool:
    """Tell whether an object has the number attributes `nominal` and `std_dev`."""
    return not isinstance(value, Real) and hasattr(value, "nominal") and hasattr(value, "std_dev")


def has_measured(arguments: dict) -> bool:
    """Look for measured numbers; called only after the plain path found a non-number."""
    for value in arguments.values():
        if isinstance(value, (tuple, list)):
            if any(is_measured(item) for item in value):
                return True
        elif is_measured(value) or any(
            is_measured(getattr(value, n, None)) for n in ("e", "h", "nu")
        ):
            return True
    return False


def _flatten(arguments: dict) -> tuple[list, list, dict]:
    """Return input names, input objects and the other arguments, in the plain order."""
    names, objects, rest = [], [], {}
    for key, value in arguments.items():
        if key == "plate":
            for part in ("e", "h", "nu"):
                names.append(part)
                objects.append(getattr(value, part))
        elif key == "edge":
            rest[key] = value
        else:
            if isinstance(value, (tuple, list)):
                message = f"{key}: an uncertain number is not accepted in an array argument"
                raise TypeError(message)
            names.append(key)
            objects.append(value)
    return names, objects, rest


def _nominal(value: object) -> float:
    return float(value.nominal) if is_measured(value) else float(value)  # type: ignore[attr-defined]


def _std_dev(value: object) -> float:
    return float(value.std_dev) if is_measured(value) else 0.0  # type: ignore[attr-defined]


def _correlation(objects: list) -> object:
    """Build the correlation matrix when the type has a covariance function, else None."""
    count = len(objects)
    measured = [i for i, x in enumerate(objects) if is_measured(x) and _std_dev(x) > 0.0]
    matrix = [[1.0 if i == j else 0.0 for j in range(count)] for i in range(count)]
    linked = False
    for a in measured:
        for b in measured:
            if a < b and callable(getattr(objects[a], "covariance", None)):
                covariance = float(objects[a].covariance(objects[b]))
                rho = covariance / (_std_dev(objects[a]) * _std_dev(objects[b]))
                if rho != 0.0 and math.isfinite(rho):
                    matrix[a][b] = matrix[b][a] = rho
                    linked = True
    if not linked:
        return None
    return (ct.c_double * (count * count))(*(v for row in matrix for v in row))


def _error(code: int, detail: object) -> None:
    errors = _errors.ERRORS
    cls = errors.get(code & 255) or errors.get(1) or _errors.InvalidInputError
    raise cls(code, detail)


def _result_type(out: str) -> type:
    fields = [(f, object) for f in _native.FIELDS[out].split()] + [("unavailable", dict)]
    name = {"out5": "Uncertain5", "out2": "Uncertain2"}[out]
    return make_dataclass(name, fields, frozen=True, namespace={"__module__": __package__})


RESULT_TYPES = {out: _result_type(out) for out in SIZES}


def call(name: str, out: str, arguments: dict) -> object:
    """Run the _propagate function and build the result with the operators of the caller's objects."""
    if name not in PROPAGATED:
        message = f"{name}: an uncertain number is not accepted by this function"
        raise TypeError(message)
    names, objects, rest = _flatten(arguments)
    count, size = len(objects), SIZES[out]
    value = (ct.c_double * count)(*map(_nominal, objects))
    std_dev = (ct.c_double * count)(*map(_std_dev, objects))
    out_value, out_std, out_note = (
        (ct.c_double * size)(),
        (ct.c_double * size)(),
        (ct.c_int32 * size)(),
    )
    gradient = (ct.c_double * (size * count))()
    detail = _native.ErrorDetail()
    function = getattr(_native.LIB, "rm_platesshells_" + name + "_propagate")
    double_p = ct.POINTER(ct.c_double)
    function.restype = ct.c_int32
    function.argtypes = [
        *([ct.c_int32] if "edge" in rest else []),
        *[double_p] * 3,
        double_p,
        double_p,
        ct.POINTER(ct.c_int32),
        double_p,
        ct.POINTER(_native.ErrorDetail),
    ]
    head = [int(rest["edge"])] if "edge" in rest else []
    corr = _correlation(objects)
    code = function(
        *head,
        value,
        std_dev,
        corr,
        out_value,
        out_std,
        out_note,
        gradient,
        ct.byref(detail),
    )
    if code:
        _error(code, detail)
    unavailable, values = {}, []
    for k, field in enumerate(_native.FIELDS[out].split()):
        note = out_note[k]
        position = note >> 8
        if note & 255 == NOTE_UNAVAILABLE:
            where = names[position - 1] if position else "an input"
            unavailable[field] = f"jump across a seam near {where}; the output has no valid std_dev"
            values.append(None)
            continue
        if note & 255 == NOTE_NEAR_LIMIT and position:
            text = f"{name}: input {names[position - 1]} is near a limit; the result is valid"
            warnings.warn(NearLimitWarning(text), stacklevel=3)
        total = out_value[k]
        for i, x in enumerate(objects):
            if is_measured(x):
                total = total + gradient[k * count + i] * (x - x.nominal)
        values.append(total)
    return RESULT_TYPES[out](*values, unavailable)
