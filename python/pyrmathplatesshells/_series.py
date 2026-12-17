# Copyright (c) 2026 Kevin J. Rice
"""Series convergence helper (ctypes): methods ST and A2 over a Python term function."""

import ctypes as ct
from collections.abc import Callable

from . import _errors, _native

TERM_FN = ct.CFUNCTYPE(ct.c_double, ct.c_uint32, ct.c_void_p)
SERIES_PROTOTYPES = {
    "rm_platesshells_series_sum_st": (
        [
            TERM_FN,
            ct.c_void_p,
            ct.c_uint32,
            ct.c_double,
            ct.POINTER(ct.c_double),
            ct.POINTER(ct.c_uint32),
            ct.POINTER(_native.ErrorDetail),
        ],
        ct.c_int32,
    ),
    "rm_platesshells_series_sum_aitken": (
        [
            TERM_FN,
            ct.c_void_p,
            ct.c_uint32,
            ct.c_double,
            ct.POINTER(ct.c_double),
            ct.POINTER(ct.c_uint32),
            ct.POINTER(_native.ErrorDetail),
        ],
        ct.c_int32,
    ),
}
for _name, (_args, _return) in SERIES_PROTOTYPES.items():
    _function = getattr(_native.LIB, _name)
    _function.argtypes, _function.restype = _args, _return


def _series(name: str, term: Callable[[int], float], max_terms: int, rel_tol: float) -> tuple:
    """Run a native series method; a Python exception in term is re-raised after the call."""
    failure: list[Exception] = []

    def callback(k: int, _ctx: int) -> float:
        try:
            return float(term(k))
        except Exception as error:
            # Kept for the re-raise after the native call: a C callback cannot carry an exception.
            failure.append(error)
            raise

    native = TERM_FN(callback)  # kept alive by this frame until the call returns
    total, count, detail = ct.c_double(), ct.c_uint32(), _native.ErrorDetail()
    status = getattr(_native.LIB, name)(
        native,
        None,
        max_terms,
        rel_tol,
        ct.byref(total),
        ct.byref(count),
        ct.byref(detail),
    )
    if failure:
        raise failure[0]
    _errors.check(status, detail)
    return total.value, count.value


def series_sum_st(term: Callable[[int], float], max_terms: int, rel_tol: float) -> tuple:
    """Sum term(k) from k = 0 by method ST, stopping when |term| <= rel_tol * |sum|.

    ST is not a divergence test. Returns (sum, terms used). Raises if no stop rule holds
    within max_terms terms.
    """
    return _series("rm_platesshells_series_sum_st", term, max_terms, rel_tol)


def series_sum_aitken(term: Callable[[int], float], max_terms: int, rel_tol: float) -> tuple:
    """Sum term(k) from k = 0 by method A2, Aitken delta-squared on the partial sums.

    Stops when two successive estimates agree to rel_tol. Needs max_terms >= 3.
    Returns (sum, terms used).
    """
    return _series("rm_platesshells_series_sum_aitken", term, max_terms, rel_tol)
