# Copyright (c) 2026 Kevin J. Rice
"""Plate, Levy, Navier and shell membrane mechanics; units are caller-defined."""

from . import _errors, _functions, _native
from ._functions import exports as __all__

# The error classes of the pyo3 module when it is built, else those of the ctypes layer.
_active = _errors.ACTIVE
globals().update({name: getattr(_active, name) for name in __all__ if hasattr(_active, name)})
globals().update({value.__name__: value for value in _functions.TYPES.values()})
globals().update(_functions.FUNCTIONS)
Edge = _functions.Edge
from ._series import series_sum_aitken, series_sum_st  # noqa: E402
LibraryNotFoundError = _native.LibraryNotFoundError
__version__ = _native.LIB.rm_platesshells_version().decode()
