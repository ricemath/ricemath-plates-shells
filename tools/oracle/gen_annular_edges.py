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

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
EDGES = ("ss", "clamped", "guided", "free")
mp.mp.dps = 60
Scalar = Callable[[mp.mpf], mp.mpf]
Displacement = Callable[..., mp.mpf]
State = Callable[[mp.mpf], mp.matrix]


def basis(x: mp.mpf) -> list[mp.mpf]:
    """Homogeneous displacement functions, independently differentiated by mpmath."""
    return [mp.mpf(1), x**2, mp.log(x), x**2 * mp.log(x)]


def state(fun: Scalar, x: mp.mpf, nu: mp.mpf) -> mp.matrix:
    """Return displacement, slope, moments and radial Laplacian derivative."""
    slope = mp.diff(fun, x)
    curve = mp.diff(fun, x, 2)
    flux = mp.diff(fun, x, 3) + curve / x - slope / x**2
    return mp.matrix([fun(x), slope, -(curve + nu * slope / x), -(slope / x + nu * curve), flux])


def bc(edge: str, values: mp.matrix) -> list[mp.mpf]:
    """Return the two edge constraints on a state."""
    indexes = {"ss": (0, 2), "clamped": (0, 1), "guided": (1, 4), "free": (2, 4)}
    return [values[i] for i in indexes[edge]]


def solve_matrix(equations: Callable[[list[mp.mpf], int], mp.matrix], count: int) -> mp.matrix:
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
    inner: str, outer: str, b: mp.mpf, c: mp.mpf | None, nu: mp.mpf
) -> tuple[Displacement, State]:
    """Solve four (pressure) or eight (interior ring) independent coefficients."""
    interior = c is not None and b < c < 1
    count = 8 if interior else 4

    def part(x: mp.mpf) -> mp.mpf:
        return x**4 / 64 if c is None else mp.mpf(0)

    def equations(coeffs: list[mp.mpf], forced: int) -> mp.matrix:
        def fun(x: mp.mpf, offset: int = 0) -> mp.mpf:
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
        if interior:
            left = state(fun, c, nu)
            right = state(lambda x: fun(x, 4), c, nu)
            result += [right[i] - left[i] for i in (0, 1, 2)]
            result += [right[4] - left[4] - forced / c]
        return mp.matrix(result)

    coeffs = solve_matrix(equations, count)

    def displacement(x: mp.mpf, *, right: bool = False) -> mp.mpf:
        offset = 4 if interior and right else 0
        return mp.fsum(coeffs[offset + i] * v for i, v in enumerate(basis(x))) + part(x)

    def values(x: mp.mpf) -> mp.matrix:
        out = state(lambda t: displacement(t, right=interior and x >= c), x, nu)
        if c == 1 and x == 1:
            out[4] += 1  # outer-side shear convention
        return out

    return displacement, values


def check_integrals(
    displacement: Displacement, values: State, b: mp.mpf, c: mp.mpf | None, nu: mp.mpf
) -> None:
    """Numerically integrate each radial field equation, separately on each side."""
    knots = [b, c, mp.mpf(1)] if c is not None and b < c < 1 else [b, mp.mpf(1)]
    for lo, hi in itertools.pairwise(knots):
        right = c is not None and lo == c
        fun = partial(displacement, right=right)
        start, end = state(fun, lo, nu), state(fun, hi, nu)

        def lap(x: mp.mpf, fun: Scalar = fun) -> mp.mpf:
            return mp.diff(fun, x, 2) + mp.diff(fun, x) / x

        def flux(x: mp.mpf, fun: Scalar = fun) -> mp.mpf:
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


def generate(dtype: type[np.float64 | np.float32], date: str) -> None:
    """Write a reference file for inputs rounded to one IEEE type."""
    rows = ["function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    for inner in EDGES:
        for outer in EDGES:
            if inner in EDGES[2:] and outer in EDGES[2:]:
                continue
            for hole in (0.01, 0.3, 0.99):
                for poisson in (0.0, 0.3, 0.49):
                    for kind in ("uniform", "ring", "inner", "outer"):
                        args = [
                            float(dtype(v))
                            for v in (
                                12,
                                1,
                                poisson,
                                1,
                                hole,
                                -2 if poisson == 0 else 3,
                                (hole + 1) / 2
                                if kind == "ring"
                                else hole
                                if kind == "inner"
                                else 1,
                                (hole + 1) / 2,
                            )
                        ]
                        e, h, nu, _a, b, load, c, r = map(mp.mpf, args)
                        d = e * h**3 / (12 * (1 - nu**2))
                        ring = None if kind == "uniform" else c
                        fun, vals = solution(inner, outer, b, ring, nu)
                        # Check every boundary combination by quadrature once per float type.
                        if hole == 0.3 and poisson == 0.3:
                            check_integrals(fun, vals, b, ring, nu)
                        factor = load / d if ring is None else load / (2 * mp.pi * d)
                        for radius in (b, r, c, mp.mpf(1)):
                            current = args.copy()
                            current[-1] = float(radius)
                            out = vals(radius)
                            physical = [
                                factor * out[0],
                                factor * out[1],
                                d * factor * out[2],
                                d * factor * out[3],
                                -d * factor * out[4],
                            ]
                            scales = [
                                abs(factor),
                                abs(factor),
                                abs(d * factor),
                                abs(d * factor),
                                abs(d * factor / b),
                            ]
                            for i, (value, scale) in enumerate(zip(physical, scales, strict=True)):
                                rows.append(
                                    "\t".join(
                                        [
                                            "annular_uniform_edges"
                                            if ring is None
                                            else "annular_ring",
                                            f"{inner},{outer}",
                                            kind,
                                            ",".join(map(repr, current)),
                                            str(i),
                                            "-",
                                            repr(float(value)),
                                            repr(float(scale)),
                                            "8192",
                                            "-",
                                        ]
                                    )
                                )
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
    for dtype in (np.float64, np.float32):
        generate(dtype, args.date)


if __name__ == "__main__":
    main()
