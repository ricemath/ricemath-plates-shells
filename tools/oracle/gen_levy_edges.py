"""Reference values for src/levy_edges.rs (mpmath; shares no code with the crate).

For each Fourier term the ordinary differential equation Y'''' - 2 Y'' + Y = rho is solved
directly in the basis cosh, sinh, v cosh, v sinh (v measured from the centre of each region)
with mpmath.lu_solve at 100 digits. The crate uses a different (exponential, edge-local) basis.
Checks in the generator, for the terms m <= 5: the equilibrium of load and edge forces
([Y''' - 2 Y'] over the strip plus the integral of Y (mpmath.quad) equals the load). The
generator stops when a check fails.

Usage: python3 tools/oracle/gen_levy_edges.py > tests/data/levy_edges.tsv
"""

import datetime as dt
import hashlib
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any, TypeAlias

import mpmath
from mpmath import mpf

EDGES = ["ss", "clamped", "free"]
E, H, NU, A = 12.0, 1.0, 0.3, 2.0
TERMS = (1, 5, 21)
POINTS = ((0.5, 0.0), (0.15, -0.3), (0.85, 0.5))  # x, y as fractions of a and b
LOADS = ((0.35, 0.2), (0.75, -0.1))  # xi, eta as fractions of a and b

# mpmath creates scalar classes at runtime and provides no static types.
MPFloat: TypeAlias = Any
Profile = Callable[[MPFloat], list[MPFloat]]


def basis(v: MPFloat) -> list[list[MPFloat]]:
    """Return the four basis functions with their derivatives 0 to 3 at v."""
    c, s = mpmath.cosh(v), mpmath.sinh(v)
    return [
        [c, s, c, s],
        [s, c, s, c],
        [v * c, c + v * s, 2 * s + v * c, 3 * c + v * s],
        [v * s, s + v * c, 2 * c + v * s, 3 * s + v * c],
    ]  # [function][derivative 0..3]


def cond(kind: str, i: int, d: list[MPFloat], nu: MPFloat) -> MPFloat:
    """Return edge condition i of an edge of the given kind for derivatives d."""
    if kind == "ss":
        return d[0] if i == 0 else d[2]
    if kind == "clamped":
        return d[0] if i == 0 else d[1]
    return d[2] - nu * d[0] if i == 0 else d[3] - (2 - nu) * d[1]


def solve_single(
    kinds: tuple[str, str], t: MPFloat, nu: MPFloat, rlo: MPFloat, rhi: MPFloat
) -> Profile:
    """Return u -> [Y, Y', Y'', Y'''] on -t..t for a load linear in u."""
    slope = (rhi - rlo) / (2 * t)

    def part(u: MPFloat) -> list[MPFloat]:
        return [rlo + slope * (u + t), slope, mpf(0), mpf(0)]

    mat = mpmath.zeros(4, 4)
    rhs = mpmath.zeros(4, 1)
    for e, (kind, u) in enumerate(((kinds[0], -t), (kinds[1], t))):
        bs = basis(u)
        for i in range(2):
            for k in range(4):
                mat[2 * e + i, k] = cond(kind, i, bs[k], nu)
            rhs[2 * e + i] = -cond(kind, i, part(u), nu)
    c = mpmath.lu_solve(mat, rhs)

    def y(u: MPFloat) -> list[MPFloat]:
        bs = basis(u)
        return [part(u)[o] + sum(c[k] * bs[k][o] for k in range(4)) for o in range(4)]

    return y


def solve_line(kinds: tuple[str, str], t: MPFloat, nu: MPFloat, ue: MPFloat) -> Profile:
    """Return Y for a unit line load at ue (jump of Y''' is +1): two regions, centred bases."""
    lo_mid, hi_mid = (-t + ue) / 2, (ue + t) / 2
    mat = mpmath.zeros(8, 8)
    rhs = mpmath.zeros(8, 1)
    for i in range(2):
        bs = basis(-t - lo_mid)
        for k in range(4):
            mat[i, k] = cond(kinds[0], i, bs[k], nu)
        bs = basis(t - hi_mid)
        for k in range(4):
            mat[2 + i, 4 + k] = cond(kinds[1], i, bs[k], nu)
    b1, b2 = basis(ue - lo_mid), basis(ue - hi_mid)
    for o in range(4):
        for k in range(4):
            mat[4 + o, k] = -b1[k][o]
            mat[4 + o, 4 + k] = b2[k][o]
    rhs[7] = 1
    c = mpmath.lu_solve(mat, rhs)

    def y(u: MPFloat) -> list[MPFloat]:
        if u <= ue:
            bs, off = basis(u - lo_mid), 0
        else:
            bs, off = basis(u - hi_mid), 4
        return [sum(c[off + k] * bs[k][o] for k in range(4)) for o in range(4)]

    return y


def equilibrium(y: Profile, t: MPFloat, load: MPFloat, knots: list[MPFloat]) -> MPFloat:
    """Integral of the ODE over the strip: [Y''' - 2 Y'] + integral of Y equals the load."""
    lo, hi = y(-t), y(t)
    edge = (hi[3] - 2 * hi[1]) - (lo[3] - 2 * lo[1])
    got = edge + mpmath.quad(lambda u: y(u)[0], [-t, *knots, t])
    return abs(got - load) / (abs(load) + 1)


def case_args(func: str, b_f: float, lf: tuple[float, float]) -> list[float]:
    """Return the crate arguments of one case."""
    if func == "uniform":
        return [E, H, NU, A, b_f, 3.0]
    if func == "hydrostatic":
        return [E, H, NU, A, b_f, 0.5, 2.5]
    return [E, H, NU, A, b_f, 2.0, lf[0] * A, lf[1] * b_f]


def term_profile(
    func: str, edges: tuple[str, str], args: list[float], m: int, d: MPFloat
) -> tuple[Profile, MPFloat, MPFloat, MPFloat, list[MPFloat]]:
    """Return the profile, the w and moment factors, the load and the knots of term m."""
    nu, a, b = mpf(NU), mpf(A), mpf(args[4])
    lam = mpmath.pi * m / a
    t = lam * b / 2
    if func == "point":
        xi, eta = mpf(args[6]), mpf(args[7])
        pm = 2 * mpf(args[5]) * mpmath.sin(lam * xi) / a
        yfn = solve_line(edges, t, nu, lam * eta)
        return yfn, pm / (d * lam**3), pm / lam, mpf(1), [lam * eta]
    rlo = mpf(args[5])
    rhi = rlo if func == "uniform" else mpf(args[6])
    yfn = solve_single(edges, t, nu, rlo, rhi)
    mfac = 4 / (m * mpmath.pi) / lam**2
    return yfn, mfac / (d * lam**2), mfac, (rlo + rhi) * t, []


def run_case(
    func: str, edges: tuple[str, str], args: list[float], worst: MPFloat
) -> tuple[list[tuple[str, ...]], MPFloat]:
    """Sum the series of one case and return its rows and the largest equilibrium difference."""
    nu, a, b = mpf(NU), mpf(A), mpf(args[4])
    d = mpf(E) * mpf(H) ** 3 / (12 * (1 - nu * nu))
    pts = [(mpf(xf) * a, mpf(yf) * b) for xf, yf in POINTS]
    acc = [[mpf(0)] * 4 for _ in pts]
    acca = [[mpf(0)] * 4 for _ in pts]
    snap = {}
    for m in range(1, max(TERMS) + 1):
        if func != "point" and m % 2 == 0:
            continue
        lam = mpmath.pi * m / a
        yfn, wfac, mfac, load, knots = term_profile(func, edges, args, m, d)
        if m <= 5:
            worst = max(worst, equilibrium(yfn, lam * b / 2, load, knots))
            if worst > mpf(10) ** -30:
                sys.exit(f"equilibrium check failed: {func} {edges} m={m}")
        for p, (x, y) in enumerate(pts):
            y0, y1, y2, _ = yfn(lam * y)
            sx, cx = mpmath.sin(lam * x), mpmath.cos(lam * x)
            term = [
                wfac * y0 * sx,
                mfac * (y0 - nu * y2) * sx,
                mfac * (nu * y0 - y2) * sx,
                -(1 - nu) * mfac * y1 * cx,
            ]
            for i in range(4):
                acc[p][i] += term[i]
                acca[p][i] += abs(term[i])
        if m in TERMS:
            snap[m] = ([r.copy() for r in acc], [r.copy() for r in acca])
    # A dimensional load scale remains nonzero at symmetry axes and supported edges,
    # where the exact component and every evaluated series term can both vanish.
    force = (
        abs(mpf(args[5]))
        if func == "point"
        else max(abs(mpf(v)) for v in args[5:]) * a**2
    )
    scales = [force * a**2 / d, force, force, force]
    argtext = ",".join(repr(v) for v in args)
    rows = []
    for k in TERMS:
        for p, (x, y) in enumerate(pts):
            rows.extend(
                (
                    func,
                    edges[0],
                    edges[1],
                    argtext,
                    repr(float(x)),
                    repr(float(y)),
                    str(k),
                    str(i),
                    repr(float(snap[k][0][p][i])),
                    repr(float(max(snap[k][1][p][i], scales[i]))),
                )
                for i in range(4)
            )
    return rows, worst


def main() -> None:
    """Write the reference table to standard output."""
    rows: list[tuple[str, ...]] = []
    worst = mpf(0)
    for func in ("uniform", "hydrostatic", "point"):
        for lo in EDGES:
            for hi in EDGES:
                for b_f in (3.0, 1.0):
                    for lf in ((0.0, 0.0),) if func != "point" else LOADS:
                        args = case_args(func, b_f, lf)
                        case_rows, worst = run_case(func, (lo, hi), args, worst)
                        rows.extend(case_rows)
    body = "".join("\t".join(r) + "\n" for r in rows)
    w = sys.stdout.write
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    w(
        f"# generator: tools/oracle/gen_levy_edges.py 1.1; mpmath {mpmath.__version__}; "
        f"date {today}; precision 100 digits\n"
    )
    w(
        "# columns: function lo hi args x y terms index o scale. lo, hi: the edge at "
        "y = -b/2 and y = +b/2 (ss, clamped, free)\n"
    )
    w(
        "# args: uniform e,h,nu,a,b,q; hydrostatic e,h,nu,a,b,q_lo,q_hi; "
        "point e,h,nu,a,b,p,xi,eta. index 0 to 3: w, mx, my, mxy\n"
    )
    w(
        "# o: the partial sum (odd m <= terms; all m <= terms for point) as the nearest "
        "float64; scale: max(sum of absolute terms, dimensional load scale)\n"
    )
    w(
        "# check: |y - o| <= 1e-10 * scale (f64). largest equilibrium difference "
        f"(terms m <= 5): {mpmath.nstr(worst, 3)}\n"
    )
    w(f"# source-sha256: {hashlib.sha256(Path(__file__).read_bytes()).hexdigest()}\n")
    w(f"# body-sha256: {hashlib.sha256(body.encode()).hexdigest()}\n")
    w(body)


with mpmath.workdps(100):
    main()
