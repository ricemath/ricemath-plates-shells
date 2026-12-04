# Copyright (c) 2026 Kevin J. Rice
"""Plate and shell mechanics over the native C library; units are caller-defined."""

from . import _errors, _functions, _native

_ERRORS = [
    "PlatesShellsError",
    "InvalidInputError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
]
globals().update({name: getattr(_errors, name) for name in _ERRORS})
globals().update({value.__name__: value for value in _functions.TYPES.values()})
globals().update(_functions.FUNCTIONS)
Edge = _functions.Edge
LibraryNotFoundError = _native.LibraryNotFoundError
__all__ = ["Edge", "InvalidInputError", "LibraryNotFoundError", "NullPointerError", "PanicError", "Plate", "PlatesShellsError", "Result2", "Result4", "Result5", "UnknownError", "annular_inner_load", "annular_inner_load_f32", "annular_uniform", "annular_uniform_f32", "circular_patch", "circular_patch_f32", "circular_point", "circular_point_f32", "circular_uniform", "circular_uniform_f32", "conical_roof_weight", "conical_roof_weight_f32", "cylinder_edge", "cylinder_edge_f32", "spherical_dome_snow", "spherical_dome_snow_f32", "spherical_dome_weight", "spherical_dome_weight_f32"]
__version__ = _native.LIB.rm_platesshells_version().decode()
