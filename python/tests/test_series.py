#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Series convergence helper through ctypes: closed-form values, errors and callback exceptions."""

import math

import pyrmathplatesshells as plates
import pytest


def test_st_geometric_series_matches_closed_form() -> None:
    """Given the geometric series with r = 1/2, when ST runs, then the sum is 2."""
    total, count = plates.series_sum_st(lambda k: 0.5**k, 200, 1e-12)
    assert math.isclose(total, 2.0, rel_tol=1e-10)
    assert 1 <= count <= 200


def test_aitken_alternating_leibniz_matches_pi_over_four() -> None:
    """Given the Leibniz series, when A2 runs, then the sum is pi/4 within the tolerance."""
    total, count = plates.series_sum_aitken(lambda k: (-1) ** k / (2 * k + 1), 1000, 1e-10)
    assert math.isclose(total, math.pi / 4, rel_tol=1e-8)
    assert count >= 3


def test_aitken_needs_three_terms() -> None:
    """Given max_terms = 2, when A2 runs, then the call raises the native invalid-input error."""
    with pytest.raises(plates.PlatesShellsError):
        plates.series_sum_aitken(lambda k: 0.5**k, 2, 1e-12)


def test_term_exception_is_reraised() -> None:
    """Given a term that raises, when ST runs, then the same exception reaches the caller."""

    def bad(k: int) -> float:
        if k == 3:
            message = "term failed"
            raise KeyError(message)
        return 1.0

    with pytest.raises(KeyError):
        plates.series_sum_st(bad, 10, 1e-12)


def test_st_harmonic_series_has_no_stop_rule_within_bound() -> None:
    """Given the harmonic series, when ST runs with few terms, then no stop rule holds and it raises."""
    with pytest.raises(plates.PlatesShellsError):
        plates.series_sum_st(lambda k: 1.0 / (k + 1), 50, 1e-12)
