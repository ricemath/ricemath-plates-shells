# Copyright (c) 2026 Kevin J. Rice
"""Given the off-centre reference data, the Python functions agree and refuse bad input."""

import sys
from pathlib import Path

import pyrmathplatesshells as plates
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "circular_offcentre.tsv"
EPSILON = {"": sys.float_info.epsilon, "_f32": 2.0**-23}
FIELDS = ("w", "mr", "mt", "mrt")
MAX_F32_TERMS = 200
MIN_CHECKED = 200


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_given_reference_data_when_called_then_agrees_at_the_rust_tolerance(suffix: str) -> None:
    """Replay every reference row of one precision."""
    function = getattr(plates, "circular_offcentre" + suffix)
    checked = 0
    for line in DATA.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        f = line.split("\t")
        if f[0] != "circular_offcentre":
            continue
        a = [float(v) for v in f[3].split(",")]
        terms = int(a[8])
        if suffix and terms > MAX_F32_TERMS:
            continue
        edge = plates.Edge.Clamped if f[1] == "clamped" else plates.Edge.SimplySupported
        result = function(plates.Plate(*a[:3]), edge, a[3], a[4], a[5], (a[6], a[7]), terms)
        got = getattr(result, FIELDS[int(f[4])])
        bound = float(f[8]) * EPSILON[suffix] * float(f[7])
        if abs(got - float(f[6])) > bound:
            pytest.fail(line)
        checked += 1
    if checked <= MIN_CHECKED:
        pytest.fail(f"only {checked} rows checked")


def test_given_zero_terms_when_called_then_the_usual_error_is_raised() -> None:
    """Terms 0 raises ValueError that names terms."""
    with pytest.raises(ValueError, match="terms"):
        plates.circular_offcentre(
            plates.Plate(12.0, 1.0, 0.3),
            plates.Edge.Clamped,
            1.0,
            1.0,
            0.5,
            (0.5, 1.0),
            0,
        )
