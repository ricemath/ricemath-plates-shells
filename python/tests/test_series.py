# Copyright (c) 2026 Kevin J. Rice
"""Python checks of the series convergence helper (methods ST and A2) against closed forms."""

import math

import pyrmathplatesshells as plates


def expect(condition: object, message: str = "check failed") -> None:
    if not condition:
        raise AssertionError(message)


def test_geometric_series_st_and_aitken() -> None:
    # Sum of (1/2)^k = 2 (elementary identity); the Rust test uses the same reference.
    for method in (plates.series_sum_st, plates.series_sum_aitken):
        total, count = method(lambda k: 0.5**k, 200, 1e-12)
        expect(abs(total - 2.0) <= 1e-10, f"{method.__name__}: {total}")
        expect(1 <= count <= 200, f"{method.__name__}: count {count}")


def test_basel_series_st() -> None:
    # Sum of 1/j^2 over j >= 1 is pi^2/6 (Euler 1734); the term k is for j = k + 1.
    total, _ = plates.series_sum_st(lambda k: 1.0 / (k + 1) ** 2, 100000, 1e-9)
    expect(abs(total - math.pi**2 / 6) < 1e-4, f"Basel: {total}")


def test_leibniz_series_aitken() -> None:
    # Sum of (-1)^k/(2k+1) = pi/4 (Gregory-Leibniz); A2 accelerates this alternating series.
    total, _ = plates.series_sum_aitken(lambda k: (-1.0) ** k / (2 * k + 1), 1000, 1e-10)
    expect(abs(total - math.pi / 4) < 1e-8, f"Leibniz: {total}")


def test_term_exception_is_reraised() -> None:
    def bad(k: int) -> float:
        raise ValueError("term failed")

    for method in (plates.series_sum_st, plates.series_sum_aitken):
        try:
            method(bad, 10, 1e-9)
        except ValueError:
            continue
        raise AssertionError(f"{method.__name__} did not re-raise")


if __name__ == "__main__":
    test_geometric_series_st_and_aitken()
    test_basel_series_st()
    test_leibniz_series_aitken()
    test_term_exception_is_reraised()
