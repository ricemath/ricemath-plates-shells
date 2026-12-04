# Copyright (c) Kevin J. Rice
"""Plate and shell mechanics over the native C library; units are caller-defined."""

from . import _errors, _functions, _native

_ERRORS = (
    "PlatesShellsError",
    "InvalidInputError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
)
globals().update({name: getattr(_errors, name) for name in _ERRORS})
globals().update({value.__name__: value for value in _functions.TYPES.values()})
globals().update(_functions.FUNCTIONS)
Edge = _functions.Edge
LibraryNotFoundError = _native.LibraryNotFoundError
__all__ = list(
    (
        *_ERRORS,
        "LibraryNotFoundError",
        "Edge",
        "Plate",
        "Result5",
        "Result4",
        "Result2",
        *_functions.FUNCTIONS,
    )
)
__version__ = _native.LIB.rm_platesshells_version().decode()
