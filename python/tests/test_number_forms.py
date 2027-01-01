# Copyright (c) 2026 Kevin J. Rice
"""Number dispatch, checked conversion, and coverage of the number-form index."""

from fractions import Fraction

import pyrmathplatesshells as plates
import pytest


def test_integer_precision() -> None:
    """Given an unrepresentable integer, rounded and mixed forms refuse it."""
    for value in (2**53 + 1, Fraction(2**53 + 1)):
        with pytest.raises((ValueError, OverflowError)):
            plates.sphere_pressure(value, 2)
        with pytest.raises((ValueError, OverflowError)):
            plates.sphere_pressure(value, 2.0)


def test_fraction_inputs() -> None:
    """Given exact inputs, the rounded record agrees with the plain call."""
    if plates.sphere_pressure(Fraction(1, 3), 2) != plates.sphere_pressure(1 / 3, 2.0):
        pytest.fail("ratio and plain results differ")


@pytest.mark.parametrize("value", [True, False])
def test_bool_refused(value: object) -> None:
    """Given bool in a real argument, each spelling refuses it."""
    for name in ("sphere_pressure", "sphere_pressure_f32"):
        with pytest.raises(TypeError):
            getattr(plates, name)(value, 2.0)
