# Copyright (c) 2026 Kevin J. Rice
"""Uncertain numbers: a small affine test class, the reference table, warnings and plain calls."""

import itertools
import math
import sys
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pyrmathplatesshells as plates
import pytest
from pyrmathplatesshells import _native, _uncertain

ROOT = Path(__file__).resolve().parents[2]
MIN_CHECKED = 20
COUNTER = itertools.count()


def ensure(condition: object) -> None:
    """Fail the test when the condition is false."""
    if not condition:
        raise AssertionError


CALLS = {name: (params, out) for name, params, out in _native.CALLS}


class Affine:
    """First-order number: nominal plus coefficients on independent unit sources."""

    def __init__(
        self,
        nominal: float,
        std_dev: float = 0.0,
        terms: dict | None = None,
    ) -> None:
        """Make an independent input, or a derived number from terms."""
        self.nominal = nominal
        self.terms = terms if terms is not None else {next(COUNTER): std_dev}

    @property
    def std_dev(self) -> float:
        """Standard deviation of the sum of independent sources."""
        return math.sqrt(sum(c * c for c in self.terms.values()))

    def covariance(self, other: "Affine") -> float:
        """Covariance through shared sources."""
        return sum(c * other.terms.get(k, 0.0) for k, c in self.terms.items())

    def __add__(self, other: "Affine | float") -> "Affine":
        """Sum."""
        o = other if isinstance(other, Affine) else Affine(float(other), terms={})
        keys = self.terms.keys() | o.terms.keys()
        terms = {k: self.terms.get(k, 0.0) + o.terms.get(k, 0.0) for k in keys}
        return Affine(self.nominal + o.nominal, terms=terms)

    __radd__ = __add__

    def __neg__(self) -> "Affine":
        """Negation."""
        return Affine(-self.nominal, terms={k: -c for k, c in self.terms.items()})

    def __sub__(self, other: "Affine | float") -> "Affine":
        """Difference."""
        return self + (-other if isinstance(other, Affine) else -float(other))

    def __mul__(self, other: float) -> "Affine":
        """Product with a plain number."""
        return Affine(
            self.nominal * other,
            terms={k: c * other for k, c in self.terms.items()},
        )

    __rmul__ = __mul__


def table() -> list[dict]:
    """Read the reference table."""
    text = (ROOT / "tests/data/uncertain_reference.tsv").read_text("utf-8").splitlines()
    lines = [line.split("\t") for line in text if not line.startswith("#")]
    return [dict(zip(lines[0], row, strict=True)) for row in lines[1:]]


def invoke(row: dict, make: Callable[[float, float], object]) -> object:
    """Call the function of a table row with numbers made by `make(value, std_dev)`."""
    args = [float(x) for x in row["args"].split(",")]
    sds = [float(x) for x in row["std_devs"].split(",")]
    inputs = [make(a, s) for a, s in zip(args, sds, strict=True)]
    names = CALLS[row["function"]][0].split()
    call = {}
    if names[0] == "plate":
        call["plate"] = plates.Plate(*inputs[:3])
        inputs, names = inputs[3:], names[1:]
    if "edge" in names:
        call["edge"] = (
            plates.Edge.Clamped if row["method"] == "clamped" else plates.Edge.SimplySupported
        )
        names.remove("edge")
    call.update(zip(names, inputs, strict=True))
    return getattr(plates, row["function"])(**call)


def test_plain_numbers_keep_type_and_do_not_import_the_uncertain_package() -> None:
    """Given plain numbers, when a function runs, then the type is float and nothing is imported."""
    result = plates.sphere_pressure(2.0, 3.0)
    ensure(type(result.n_hoop) is float)
    ensure("pyrmathuncertain" not in sys.modules)
    ensure(result.n_hoop == plates.sphere_pressure(Affine(2.0).nominal, 3.0).n_hoop)


def test_reference_table_std_dev_and_value_bits() -> None:
    """Given the reference rows, when called with uncertain inputs, then std_dev matches."""
    checked = 0
    for row in table():
        if row["function"] not in _uncertain.PROPAGATED:
            continue
        plain = invoke(row, lambda a, _s: a)
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            measured = invoke(row, Affine)
        field = _native.FIELDS[CALLS[row["function"]][1]].split()[int(row["index"])]
        value = getattr(measured, field)
        if value is None:
            ensure(field in measured.unavailable)
            continue
        ensure(value.nominal == getattr(plain, field))
        ensure(
            value.std_dev == pytest.approx(float(row["std_dev"]), rel=1e-6, abs=1e-12),
        )
        checked += 1
    ensure(checked > MIN_CHECKED)


def test_same_input_in_two_calls_keeps_the_correlation() -> None:
    """Given one input in two calls, when subtracted, then the std_dev is the combined one."""
    x = Affine(3.0, 0.01)
    first, second = plates.sphere_pressure(2.0, x), plates.sphere_pressure(2.0, x)
    ensure((first.n_hoop - second.n_hoop).std_dev == 0.0)
    third = plates.sphere_pressure(2.0, Affine(3.0, 0.01))
    ensure((first.n_hoop - third.n_hoop).std_dev > 0.0)


def test_error_near_limit_warning_and_bad_std_dev() -> None:
    """Given invalid input or a limit, then an error names the input and a warning names it too."""
    with pytest.raises(plates.InvalidInputError) as caught:
        plates.sphere_pressure(2.0, Affine(-3.0, 0.01))
    ensure(caught.value.name == "radius")
    with pytest.raises(plates.InvalidInputError) as caught:
        plates.sphere_pressure(2.0, Affine(3.0, math.nan))
    ensure("std_dev" in str(caught.value))
    with pytest.warns(plates.NearLimitWarning, match="radius"):
        result = plates.sphere_pressure(2.0, Affine(0.01, 0.01))
    ensure(result.unavailable == {})


def test_arrays_refuse_uncertain_numbers() -> None:
    """Given an uncertain number in an array argument, then a type error is raised."""
    navier: Any = plates.navier_uniform
    with pytest.raises(TypeError):
        navier(
            plates.Plate(1.0, 1.0, 0.3),
            (Affine(1.0, 0.1), 1.0),
            1.0,
            (0.5, 0.5),
            5,
        )
