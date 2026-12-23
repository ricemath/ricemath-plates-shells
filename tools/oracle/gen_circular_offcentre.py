"""Generate off-centre circular point-load references (not crate code).

Run python3 tools/oracle/gen_circular_offcentre.py --date YYYY-MM-DD.
Each Fourier mode of the plate equation is solved by a general linear system for the six
coefficients (two inside the load radius, four outside), with mpmath at high precision and
power or power-log basis functions. The conditions are the edge, continuity of
value, slope and curvature, and the unit jump of the shear derivative at the load radius.
An equilibrium check (edge reaction of the axisymmetric mode against the load) runs for
every mode zero. No Rust code or binary is called.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import platform
from typing import Any, TypeAlias

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]
MPFloat: TypeAlias = Any
Term: TypeAlias = tuple[int, int]  # x**p * ln(x)**q


def deriv(term: Term, order: int, x: MPFloat) -> MPFloat:
    """Return the derivative of order `order` of x**p ln(x)**q at x, by recursion."""
    parts: list[tuple[MPFloat, int, int]] = [(mp.mpf(1), term[0], term[1])]
    for _ in range(order):
        nxt: list[tuple[MPFloat, int, int]] = []
        for coef, p, q in parts:
            if p != 0:
                nxt.append((coef * p, p - 1, q))
            if q:
                nxt.append((coef * q, p - 1, q - 1))
        parts = nxt
    return mp.fsum(c * x**p * (mp.log(x) ** q if q else 1) for c, p, q in parts)


def basis(n: int) -> tuple[list[Term], list[Term]]:
    """Return the inner and outer basis of mode n."""
    inner = [(n, 0), (n + 2, 0)]
    if n == 0:
        return inner, [*inner, (0, 1), (2, 1)]
    if n == 1:
        return inner, [*inner, (-1, 0), (1, 1)]
    return inner, [*inner, (-n, 0), (2 - n, 0)]


def dk(terms: list[Term], coefs: list[MPFloat], k: int, x: MPFloat) -> MPFloat:
    """Return the k-th derivative at x of the combination `coefs` of `terms`."""
    return mp.fsum(c * deriv(t, k, x) for c, t in zip(coefs, terms, strict=True))


def shear(terms: list[Term], coefs: list[MPFloat], n: int, x: MPFloat) -> MPFloat:
    """Return d/dx of the mode Laplacian, for the combination `coefs` of `terms`."""

    def d(k: int) -> MPFloat:
        return dk(terms, coefs, k, x)

    return d(3) + d(2) / x - (1 + n * n) * d(1) / x**2 + 2 * n * n * d(0) / x**3


def mode(n: int, edge: str, nu: MPFloat, xi: MPFloat, x: MPFloat) -> list[MPFloat]:
    """Return u, u', u'' of mode n at x for unit jump of the shear derivative at xi."""
    digits = 80 + int(2 * n * float(mp.log10(1 / xi))) + n // 4
    with mp.workdps(digits):
        xi, x, nu = mp.mpf(xi), mp.mpf(x), mp.mpf(nu)
        inner, outer = basis(n)
        rows: list[list[MPFloat]] = []
        rhs: list[MPFloat] = []
        one = mp.mpf(1)

        def column(k: int, at: MPFloat, side: str) -> list[MPFloat]:
            terms = inner if side == "in" else outer
            return [deriv(t, k, at) for t in terms]

        # Unknown order: inner(2), outer(4).
        for k in range(3):
            left = column(k, xi, "in")
            right = column(k, xi, "out")
            rows.append([-v for v in left] + right)
            rhs.append(mp.mpf(0))
        jump_in = [shear([t], [one], n, xi) for t in inner]
        jump_out = [shear([t], [one], n, xi) for t in outer]
        rows.append([-v for v in jump_in] + jump_out)
        rhs.append(one / xi)
        edge_out = [mp.mpf(0)] * 2
        d0 = column(0, one, "out")
        d1 = column(1, one, "out")
        d2 = column(2, one, "out")
        rows.append(edge_out + d0)
        rhs.append(mp.mpf(0))
        if edge == "clamped":
            rows.append(edge_out + d1)
        else:
            rows.append(edge_out + [b + nu * a for a, b in zip(d1, d2, strict=True)])
        rhs.append(mp.mpf(0))
        sol = mp.lu_solve(mp.matrix(rows), mp.matrix(rhs))
        coefs_in = [sol[i] for i in range(2)]
        coefs_out = [sol[i] for i in range(2, 6)]
        if n == 0:
            terms_edge = deriv_sum(outer, coefs_out, one)
            assert abs(terms_edge - 1) < mp.mpf(10) ** -40, terms_edge
        use_in = x < xi
        terms = inner if use_in else outer
        coefs = coefs_in if use_in else coefs_out
        return [
            mp.fsum(c * deriv(t, k, x) for c, t in zip(coefs, terms, strict=True)) for k in range(3)
        ]


def deriv_sum(terms: list[Term], coefs: list[MPFloat], x: MPFloat) -> MPFloat:
    """Return u''' + u'' - u' at x (edge reaction of mode zero, n = 0)."""

    return dk(terms, coefs, 3, x) + dk(terms, coefs, 2, x) - dk(terms, coefs, 1, x)


def series(
    edge: str, nu: MPFloat, geo: tuple[MPFloat, MPFloat], theta: list[MPFloat], count: int
) -> list[list[MPFloat]]:
    """Return [w, mr, mt, mrt] (unit load factors) for each angle."""
    xi, x = geo
    states = [mode(n, edge, nu, xi, x) for n in range(count + 1)]
    with mp.workdps(60):
        xx = mp.mpf(x)
        out = []
        for th in theta:
            sums = [mp.mpf(0)] * 4
            last = mp.mpf(0)
            for n, (u, d1, d2) in enumerate(states):
                e = 1 if n == 0 else 2
                hoop = d1 / xx - n * n * u / xx**2
                cs, sn = mp.cos(n * th), mp.sin(n * th)
                parts = [
                    e * u * cs,
                    e * (d2 + nu * hoop) * cs,
                    e * (hoop + nu * d2) * cs,
                    e * n * (u / xx**2 - d1 / xx) * sn,
                ]
                sums = [s + p for s, p in zip(sums, parts, strict=True)]
                last = max(abs(p) for p in parts) if n > count - 20 else last
            assert last < mp.mpf("1e-28"), last
            out.append(sums)
        return out


def count_for(xi: float, x: float) -> int:
    """Return the number of modes after which the terms are below 1e-34."""
    rate = max(min(xi, x) / max(xi, x), xi * x)
    return int(36 / -math.log10(rate)) + 30


def rows_for(edge: str, nu: float, xi: float, x: float) -> list[str]:
    """Format the four results at three angles for one geometry."""
    thetas = [0.7, 2.0, 3.0]
    count = count_for(xi, x)
    young, height = 12.0, 1.0
    d = young * height**3 / (12 * (1 - mp.mpf(nu) ** 2))
    with mp.workdps(60):
        sums = series(edge, mp.mpf(nu), (mp.mpf(xi), mp.mpf(x)), [mp.mpf(t) for t in thetas], count)
        out = []
        for th, s in zip(thetas, sums, strict=True):
            w = s[0] / (2 * mp.pi * d)
            mr, mt = -s[1] / (2 * mp.pi), -s[2] / (2 * mp.pi)
            mrt = -(1 - mp.mpf(nu)) * s[3] / (2 * mp.pi)
            scales = [1 / (2 * mp.pi * d)] + [1 / (2 * mp.pi)] * 3
            args = ",".join(map(repr, [young, height, nu, 1.0, 1.0, xi, x, th, count]))
            for i, (v, sc) in enumerate(zip([w, mr, mt, mrt], scales, strict=True)):
                out.append(
                    "\t".join(
                        [
                            "circular_offcentre",
                            edge,
                            f"c{xi}_r{x}",
                            args,
                            str(i),
                            "-",
                            repr(float(v)),
                            repr(float(sc)),
                            "65536",
                            "-",
                        ]
                    )
                )
    return out


def main() -> None:
    """Write tests/data/circular_offcentre.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    rows = ["function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    geometry = [(0.5, 0.25), (0.5, 0.9), (0.3, 0.6), (0.8, 0.5), (0.1, 0.9), (0.8, 0.95)]
    for edge in ("ss", "clamped"):
        for nu in (0.0, 0.3, 0.49):
            for xi, x in geometry:
                rows.extend(rows_for(edge, nu, xi, x))
    body = "\n".join(rows) + "\n"
    source = pathlib.Path(__file__)
    header = (
        f"# generator: tools/oracle/gen_circular_offcentre.py version 1; date {date}; "
        "precision 60+\n"
        f"# Python {platform.python_version()}; mpmath {mp.__version__}\n"
        "# bound: abs(y-o) <= 65536 * eps(type) * scale; partial sums to 1e-28 of the last terms\n"
        f"# source-sha256: {hashlib.sha256(source.read_bytes()).hexdigest()}\n"
        f"# body-sha256: {hashlib.sha256(body.encode()).hexdigest()}\n"
    )
    target = ROOT / "tests" / "data" / "circular_offcentre.tsv"
    target.write_text(header + body, encoding="utf-8")
    print(f"{target.relative_to(ROOT)}: {len(rows) - 1} rows")


if __name__ == "__main__":
    main()
