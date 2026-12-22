# Copyright (c) 2026 Kevin J. Rice
"""Given expanded plate loads, replay the independent reference tables and reject invalid input."""

from pathlib import Path

import pyrmathplatesshells as p
import pytest

ROOT = Path(__file__).resolve().parents[2]
EDGE = {"ss": 0, "clamped": 1, "guided": 2, "free": 3}


def reference_rows(*, annular: bool, f32: bool) -> None:
    """Replay annular tables for both types or the Levy binary64 table."""
    name = "annular_edges" + ("_f32" if f32 else "") if annular else "levy_edges"
    rows = (ROOT / "tests" / "data" / (name + ".tsv")).read_text().splitlines()
    for line in rows:
        if line.startswith(("#", "function")):
            continue
        f = line.split("\t")
        a = [float(x) for x in f[3].split(",")]
        plate = p.Plate(*a[:3])
        if annular:
            edges = tuple(EDGE[x] for x in f[1].split(","))
            args = [plate, edges, *a[3:6]]
            if f[0] == "annular_ring":
                args.append(a[6])
            args.append(a[7])
            function = f[0] + ("_f32" if f32 else "")
            index, expected = int(f[4]), float(f[6])
            bound = float(f[8]) * (2**-23 if f32 else 2**-52) * float(f[7])
        else:
            edges = tuple(2 if x == "free" else EDGE[x] for x in f[1:3])
            args = [plate, edges, tuple(a[3:5]), tuple(a[5:7]) if f[0] == "hydrostatic" else a[5]]
            if f[0] == "point":
                args.append(tuple(a[6:8]))
            args += [(float(f[4]), float(f[5])), int(f[6])]
            function = "levy_edges_" + f[0]
            index, expected = int(f[7]), float(f[8])
            bound = 1e-10 * float(f[9])
        result = getattr(p, function)(*args)
        got = getattr(result, list(result.__dataclass_fields__)[index])
        if abs(got - expected) > bound:
            pytest.fail(f"{line}: {got}")


@pytest.mark.parametrize(("annular", "f32"), [(True, False), (True, True), (False, False)])
def test_reference_tables(*, annular: bool, f32: bool) -> None:
    """Given each independent row, the bound of the Rust reference test holds."""
    reference_rows(annular=annular, f32=f32)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_each_load(suffix: str) -> None:
    """Given each load, an invalid argument raises a native input error."""
    plate = p.Plate(12, 1, 0.3)
    cases = [
        ("annular_uniform_edges", [plate, (1, 3), -1, 0.2, 1, 0.5]),
        ("annular_ring", [plate, (1, 3), 1, 0.2, 1, 2, 0.5]),
        ("levy_edges_uniform", [plate, (1, 2), (2, 3), 1, (1, 0), 0]),
        ("levy_edges_hydrostatic", [plate, (1, 2), (2, 3), (1, float("nan")), (1, 0), 1]),
        ("levy_edges_point", [plate, (1, 2), (2, 3), 1, (3, 0), (1, 0), 1]),
    ]
    for name, args in cases:
        with pytest.raises(p.InvalidInputError):
            getattr(p, name + suffix)(*args)
