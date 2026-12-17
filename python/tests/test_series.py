#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Python checks of the series convergence helper (methods ST and A2) against closed forms."""

import math

import pyrmathplatesshells as plates

GEOMETRIC_TOL = 1e-10
GEOMETRIC_MAX_TERMS = 200
BASEL_TOL = 1e-4
BASEL_MAX_TERMS = 100000
LEIBNIZ_TOL = 1e-8
LEIBNIZ_MAX_TERMS = 1000
TERM_ERROR = "term failed"


def expect(condition: object, message: str = "check failed") -> None:
    """Raise AssertionError with message when condition is false."""
    if not condition:
        raise AssertionError(message)


def test_geometric_series_st_and_aitken() -> None:
    """Sum of (1/2)^k is 2 for both methods, with a count inside the limit."""
    # Sum of (1/2)^k = 2 (elementary identity); the Rust test uses the same reference.
    for method in (plates.series_sum_st, plates.series_sum_aitken):
        total, count = method(lambda k: 0.5**k, GEOMETRIC_MAX_TERMS, 1e-12)
        expect(abs(total - 2.0) <= GEOMETRIC_TOL, f"{method.__name__}: {total}")
        expect(1 <= count <= GEOMETRIC_MAX_TERMS, f"{method.__name__}: count {count}")


def test_basel_series_st() -> None:
    """Method ST sums the Basel series to pi^2/6 within BASEL_TOL."""
    # Sum of 1/j^2 over j >= 1 is pi^2/6 (Euler 1734); the term k is for j = k + 1.
    total, _ = plates.series_sum_st(lambda k: 1.0 / (k + 1) ** 2, BASEL_MAX_TERMS, 1e-9)
    expect(abs(total - math.pi**2 / 6) < BASEL_TOL, f"Basel: {total}")


def test_leibniz_series_aitken() -> None:
    """Method A2 sums the Leibniz series to pi/4 within LEIBNIZ_TOL."""
    # Sum of (-1)^k/(2k+1) = pi/4 (Gregory-Leibniz); A2 accelerates this alternating series.
    total, _ = plates.series_sum_aitken(
        lambda k: (-1.0) ** k / (2 * k + 1), LEIBNIZ_MAX_TERMS, 1e-10
    )
    expect(abs(total - math.pi / 4) < LEIBNIZ_TOL, f"Leibniz: {total}")


def test_term_exception_is_reraised() -> None:
    """A Python exception raised by term propagates out of both methods."""

    def bad(_k: int) -> float:
        raise ValueError(TERM_ERROR)

    for method in (plates.series_sum_st, plates.series_sum_aitken):
        try:
            method(bad, 10, 1e-9)
        except ValueError:
            continue
        message = f"{method.__name__} did not re-raise"
        raise AssertionError(message)


if __name__ == "__main__":
    test_geometric_series_st_and_aitken()
    test_basel_series_st()
    test_leibniz_series_aitken()
    test_term_exception_is_reraised()
