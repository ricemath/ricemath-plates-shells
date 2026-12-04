# Copyright (c) 2026 Kevin J. Rice
"""Plate and shell mechanics over the native C library; units are caller-defined."""

from . import _errors, _functions, _native
from ._functions import EXPORTS as __all__

globals().update({name: getattr(_errors, name) for name in __all__ if hasattr(_errors, name)})
globals().update({value.__name__: value for value in _functions.TYPES.values()})
globals().update(_functions.FUNCTIONS)
Edge = _functions.Edge
LibraryNotFoundError = _native.LibraryNotFoundError
__version__ = _native.LIB.rm_platesshells_version().decode()
