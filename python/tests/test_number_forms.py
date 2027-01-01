# Copyright (c) 2026 Kevin J. Rice
"""Number dispatch, checked conversion, and coverage of the number-form index."""

import csv
import subprocess
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

import pyrmathplatesshells as plates
import pytest
from pyrmathplatesshells import _native
from pyrmathplatesshells._forms_generated import EXAMPLES, FORMS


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


def check(condition: object, message: str = "number form mismatch") -> None:
    """Raise a useful failure without optimization-dependent assertions."""
    if not condition:
        pytest.fail(message)


def arguments(name: str, cast: Callable) -> dict:
    """Use generated index literals and apply a representation to every real field."""

    def convert(value: object) -> object:
        if isinstance(value, tuple):
            return tuple(convert(v) for v in value)
        return cast(value)

    params = next(params for n, params, _ in _native.CALLS if n == name)
    result = {}
    for key, value in zip(params.split(), EXAMPLES[name], strict=True):
        if key in ("terms", "edge", "edges"):
            result[key] = int(value) if key != "edges" else tuple(int(v) for v in value)
        else:
            converted = convert(value)
            result[key] = plates.Plate(*converted) if key == "plate" else converted
    return result


@pytest.mark.parametrize("name", FORMS)
def test_index_examples(name: str) -> None:
    """Given each index example, all its available representations match plain or f32."""
    numpy = pytest.importorskip("numpy")
    function = getattr(plates, name)
    plain = function(**arguments(name, float))
    check(
        function(**arguments(name, numpy.float32))
        == getattr(plates, name + "_f32")(**arguments(name, float)),
    )
    if "ratio" in FORMS[name]:
        check(function(**arguments(name, lambda v: Fraction(str(v)))) == plain)
        # Scale decimals to integral values to keep the example's geometry valid.
        integers = arguments(name, lambda v: int(v * 10))
        floats = arguments(name, lambda v: float(int(v * 10)))
        if "plate" in integers:
            integers["plate"] = plates.Plate(12, 1, 0)
            floats["plate"] = plates.Plate(12.0, 1.0, 0.0)
        check(function(**integers) == function(**floats))


@pytest.mark.parametrize("name", [n for n in FORMS if "ratio" in FORMS[n]])
def test_each_rounded_form_refuses_big_integer(name: str) -> None:
    """Given 2^53+1 in any rounded form, conversion fails before mechanics."""
    values = arguments(name, lambda v: Fraction(str(v)))
    key = next(k for k, v in values.items() if isinstance(v, Fraction))
    values[key] = 2**53 + 1
    with pytest.raises((ValueError, OverflowError)):
        getattr(plates, name)(**values)


def test_zero_denominator() -> None:
    """Given a zero denominator, Python refuses the ratio before native conversion."""
    with pytest.raises(ZeroDivisionError):
        plates.sphere_pressure(Fraction(1, 0), 2)


@pytest.mark.parametrize("name", FORMS)
def test_f32_range(name: str) -> None:
    """Given a finite value above f32 range, every f32 spelling refuses overflow."""
    values = arguments(name, float)
    if name == "levy_edges_hydrostatic":
        values["q"] = (0.0, 2.0**128)
    else:
        key = next(k for k, v in values.items() if isinstance(v, float))
        values[key] = 2.0**128
    with pytest.raises(ValueError, match="range of f32"):
        getattr(plates, name + "_f32")(**values)


def test_table_coverage() -> None:
    """Given the index, every form is bound or has a technical reason on the page."""
    root = Path(__file__).resolve().parents[2]
    page = (root / "python/README.md").read_text().split("## Number types\n")[1].split("\n## ")[0]
    reasons = {
        cells[1].strip(" `"): set(cells[2].strip().split(", "))
        for line in page.splitlines()
        if line.startswith("| `")
        for cells in [line.split("|")]
        if cells[3].strip()
    }
    rows = csv.DictReader((root / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t")
    for row in rows:
        name = row["function"]
        for form in ("f32", "ratio", "integer"):
            if row[form] == "-":
                check(form not in FORMS.get(name, ()), f"{name}: unexpected {form}")
            elif form not in FORMS.get(name, ()):
                check(form in reasons.get(name, set()), f"{name}: undocumented {form}")
    check(set(FORMS) == {name for name, _, _ in _native.CALLS})


def test_nested_inputs_and_bounds() -> None:
    """Given records or arrays, bool and integer checks cover their real fields."""
    values = arguments("circular_uniform", float)
    values["plate"] = plates.Plate(e=12, h=1, nu=True)
    with pytest.raises(TypeError, match="bool"):
        plates.circular_uniform(**values)
    values = arguments("navier_uniform", float)
    values["size"] = (2**53 + 1, 1.0)
    with pytest.raises(ValueError, match="integer"):
        plates.navier_uniform(**values)
    with pytest.raises(OverflowError, match="64-bit"):
        plates.sphere_pressure(Fraction(1, 2**64), Fraction(2))


def test_import_does_not_load_numpy() -> None:
    """Given an interpreter without numpy, importing the package does not load numpy."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; import pyrmathplatesshells; print('numpy' in sys.modules)",
        ],
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    check(result.stdout == "False\n")
