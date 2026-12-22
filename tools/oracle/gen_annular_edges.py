"""Generate annular edge references by separate biharmonic expansions (not crate code).

Run python3 tools/oracle/gen_annular_edges.py --date YYYY-MM-DD.
An independent quadrature check integrates the radial plate equation and checks
load/edge-force equilibrium. No Rust code or binary is called.
"""

from __future__ import annotations

import argparse
import hashlib
import itertools
import pathlib
import platform
from collections.abc import Callable
from functools import partial
from typing import Any, TypeAlias

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
EDGES = ("ss", "clamped", "guided", "free")
# mpmath creates scalar and matrix classes at runtime and provides no static types.
MPFloat: TypeAlias = Any
Matrix: TypeAlias = Any
Scalar = Callable[[MPFloat], MPFloat]
Displacement = Callable[..., MPFloat]
State = Callable[[MPFloat], Matrix]


def basis(x: MPFloat) -> list[MPFloat]:
    """Homogeneous displacement functions, independently differentiated by mpmath."""
    return [mp.mpf(1), x**2, mp.log(x), x**2 * mp.log(x)]


def state(fun: Scalar, x: MPFloat, nu: MPFloat) -> Matrix:
    """Return displacement, slope, moments and radial Laplacian derivative."""
    slope = mp.diff(fun, x)
    curve = mp.diff(fun, x, 2)
    flux = mp.diff(fun, x, 3) + curve / x - slope / x**2
    return mp.matrix([fun(x), slope, -(curve + nu * slope / x), -(slope / x + nu * curve), flux])


def bc(edge: str, values: Matrix) -> list[MPFloat]:
    """Return the two edge constraints on a state."""
    indexes = {"ss": (0, 2), "clamped": (0, 1), "guided": (1, 4), "free": (2, 4)}
    return [values[i] for i in indexes[edge]]


def solve_matrix(equations: Callable[[list[MPFloat], int], Matrix], count: int) -> Matrix:
    """Solve the reference system using mpmath matrix operations."""
    zero = [mp.mpf(0)] * count
    rhs = -equations(zero, 1)
    columns = []
    for i in range(count):
        unit = zero.copy()
        unit[i] = mp.mpf(1)
        columns.append(equations(unit, 0))
    matrix = mp.matrix(count)
    for i in range(count):
        for j in range(count):
            matrix[i, j] = columns[j][i]
    return mp.lu_solve(matrix, rhs)


def solution(
    inner: str, outer: str, b: MPFloat, c: MPFloat | None, nu: MPFloat
) -> tuple[Displacement, State]:
    """Solve four (pressure) or eight (interior ring) independent coefficients."""
    interior = c is not None and b < c < 1
    count = 8 if interior else 4

    def part(x: MPFloat) -> MPFloat:
        return x**4 / 64 if c is None else mp.mpf(0)

    def equations(coeffs: list[MPFloat], forced: int) -> Matrix:
        def fun(x: MPFloat, offset: int = 0) -> MPFloat:
            return mp.fsum(
                v * z for v, z in zip(coeffs[offset : offset + 4], basis(x), strict=True)
            ) + forced * part(x)

        low = state(fun, b, nu)
        high = state(lambda x: fun(x, count - 4), mp.mpf(1), nu)
        result = bc(inner, low) + bc(outer, high)
        if c == b and inner in ("free", "guided"):
            result[1] -= forced / b
        if c == 1 and outer in ("free", "guided"):
            result[3] += forced
        if c is not None and interior:
            left = state(fun, c, nu)
            right = state(lambda x: fun(x, 4), c, nu)
            result += [right[i] - left[i] for i in (0, 1, 2)]
            result += [right[4] - left[4] - forced / c]
        return mp.matrix(result)

    coeffs = solve_matrix(equations, count)

    def displacement(x: MPFloat, *, right: bool = False) -> MPFloat:
        offset = 4 if interior and right else 0
        return mp.fsum(coeffs[offset + i] * v for i, v in enumerate(basis(x))) + part(x)

    def values(x: MPFloat) -> Matrix:
        out = state(lambda t: displacement(t, right=c is not None and interior and x >= c), x, nu)
        if c == x == 1:
            out[4] += 1  # outer-side shear convention
        return out

    return displacement, values


def check_integrals(
    displacement: Displacement, values: State, b: MPFloat, c: MPFloat | None, nu: MPFloat
) -> None:
    """Numerically integrate each radial field equation, separately on each side."""
    knots = [b, c, mp.mpf(1)] if c is not None and b < c < 1 else [b, mp.mpf(1)]
    for lo, hi in itertools.pairwise(knots):
        right = c is not None and lo == c
        fun = partial(displacement, right=right)
        start, end = state(fun, lo, nu), state(fun, hi, nu)

        def lap(x: MPFloat, fun: Scalar = fun) -> MPFloat:
            return mp.diff(fun, x, 2) + mp.diff(fun, x) / x

        def flux(x: MPFloat, fun: Scalar = fun) -> MPFloat:
            return state(fun, x, nu)[4]

        checks = [
            end[0] - start[0] - mp.quad(lambda x, fun=fun: mp.diff(fun, x), [lo, hi]),
            hi * end[1] - lo * start[1] - mp.quad(lambda x, lap=lap: x * lap(x), [lo, hi]),
            lap(hi) - lap(lo) - mp.quad(flux, [lo, hi]),
            hi * end[4] - lo * start[4] - (mp.quad(lambda x: x, [lo, hi]) if c is None else 0),
        ]
        assert max(abs(v) for v in checks) < mp.mpf("1e-48")
    low, high = values(b)[4], values(mp.mpf(1))[4]
    total = (1 - b * b) / 2 if c is None else 1
    if c == b:
        low -= 1 / b  # reaction only, remove the applied inner-edge force
    assert abs(high - b * low - total) < mp.mpf("1e-48")


def case_args(
    dtype: type[np.float64 | np.float32], hole: float, poisson: float, kind: str
) -> list[float]:
    """Round material, load and sample radii to the requested IEEE type."""
    c = (hole + 1) / 2 if kind == "ring" else hole if kind == "inner" else 1
    return [
        float(dtype(v))
        for v in (12, 1, poisson, 1, hole, -2 if poisson == 0 else 3, c, (hole + 1) / 2)
    ]


def case_rows(inner: str, outer: str, kind: str, args: list[float], *, check: bool) -> list[str]:
    """Solve one load case and format its four sampling radii."""
    e, h, nu, _a, b, load, c, r = map(MPFloat, args)
    d = e * h**3 / (12 * (1 - nu**2))
    ring = None if kind == "uniform" else c
    fun, vals = solution(inner, outer, b, ring, nu)
    if check:
        check_integrals(fun, vals, b, ring, nu)
    factor = load / d if ring is None else load / (2 * mp.pi * d)
    scales = [abs(factor), abs(factor), abs(d * factor), abs(d * factor), abs(d * factor / b)]
    rows = []
    for radius in (b, r, c, mp.mpf(1)):
        current = args.copy()
        current[-1] = float(radius)
        out = vals(radius)
        physical = [
            factor * out[0], factor * out[1], d * factor * out[2],
            d * factor * out[3], -d * factor * out[4],
        ]
        for i, (value, scale) in enumerate(zip(physical, scales, strict=True)):
            rows.append(
                "\t".join(
                    [
                        "annular_uniform_edges" if ring is None else "annular_ring",
                        f"{inner},{outer}", kind, ",".join(map(repr, current)), str(i),
                        "-", repr(float(value)), repr(float(scale)), "8192", "-",
                    ]
                )
            )
    return rows


def generate(dtype: type[np.float64 | np.float32], date: str) -> None:
    """Write a reference file for inputs rounded to one IEEE type."""
    rows = ["function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    cases = itertools.product(EDGES, EDGES, (0.01, 0.3, 0.99), (0.0, 0.3, 0.49),
                              ("uniform", "ring", "inner", "outer"))
    for inner, outer, hole, poisson, kind in cases:
        if inner in EDGES[2:] and outer in EDGES[2:]:
            continue
        args = case_args(dtype, hole, poisson, kind)
        # Check every boundary combination by quadrature once per float type.
        rows.extend(case_rows(inner, outer, kind, args, check=hole == poisson == 0.3))
    body = "\n".join(rows) + "\n"
    source = pathlib.Path(__file__)
    header = (
        f"# generator: tools/oracle/gen_annular_edges.py version 1; date {date}; precision 60\n"
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}\n"
        "# bound: abs(y-o) <= 8192 * eps(type) * scale; binary64 work; "
        "includes thin-ring cancellation\n"
        f"# source-sha256: {hashlib.sha256(source.read_bytes()).hexdigest()}\n"
        f"# body-sha256: {hashlib.sha256(body.encode()).hexdigest()}\n"
    )
    suffix = "_f32" if dtype is np.float32 else ""
    target = ROOT / "tests" / "data" / f"annular_edges{suffix}.tsv"
    target.write_text(header + body, encoding="utf-8")
    print(
        f"{target.relative_to(ROOT)}: {len(rows) - 1} rows; integration/equilibrium checks passed"
    )


def main() -> None:
    """Generate both float input sets with a reproducible date argument."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(dtype, args.date)


if __name__ == "__main__":
    main()
