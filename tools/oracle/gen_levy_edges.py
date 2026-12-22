#!/usr/bin/env python3
"""Reference values for src/levy_edges.rs (mpmath; shares no code with the crate).

For each Fourier term the ordinary differential equation Y'''' - 2 Y'' + Y = rho is solved
directly in the basis cosh, sinh, v cosh, v sinh (v measured from the centre of each region)
with mpmath.lu_solve at 100 digits. The crate uses a different (exponential, edge-local) basis.
Checks in the generator, for the terms m <= 5: the equilibrium of load and edge forces
([Y''' - 2 Y'] over the strip plus the integral of Y (mpmath.quad) equals the load). The
generator stops when a check fails.

Usage: python3 tools/oracle/gen_levy_edges.py > tests/data/levy_edges.tsv
"""
import sys
import datetime
import mpmath
from mpmath import mp, mpf

mp.dps = 100
EDGES = ["ss", "clamped", "free"]
E, H, NU, A = 12.0, 1.0, 0.3, 2.0
TERMS = (1, 5, 21)
POINTS = ((1.0, 0.0), (0.3, -0.3), (1.7, 0.5))  # x, y as fractions of a and b
LOADS = ((0.7, 0.2), (1.5, -0.1))  # xi, eta as fractions of a and b


def basis(v):
    c, s = mpmath.cosh(v), mpmath.sinh(v)
    return [
        [c, s, c, s],
        [s, c, s, c],
        [v * c, c + v * s, 2 * s + v * c, 3 * c + v * s],
        [v * s, s + v * c, 2 * c + v * s, 3 * s + v * c],
    ]  # [function][derivative 0..3]


def cond(kind, i, d, nu):
    if kind == "ss":
        return d[0] if i == 0 else d[2]
    if kind == "clamped":
        return d[0] if i == 0 else d[1]
    return d[2] - nu * d[0] if i == 0 else d[3] - (2 - nu) * d[1]


def solve_single(kinds, t, nu, rlo, rhi):
    """Y on -t..t for a load linear in u: returns u -> [Y, Y', Y'', Y''']."""
    slope = (rhi - rlo) / (2 * t)

    def part(u):
        return [rlo + slope * (u + t), slope, mpf(0), mpf(0)]

    M = mpmath.zeros(4, 4)
    b = mpmath.zeros(4, 1)
    for e, (kind, u) in enumerate(((kinds[0], -t), (kinds[1], t))):
        bs = basis(u)
        for i in range(2):
            for k in range(4):
                M[2 * e + i, k] = cond(kind, i, bs[k], nu)
            b[2 * e + i] = -cond(kind, i, part(u), nu)
    c = mpmath.lu_solve(M, b)

    def y(u):
        bs = basis(u)
        return [part(u)[o] + sum(c[k] * bs[k][o] for k in range(4)) for o in range(4)]

    return y


def solve_line(kinds, t, nu, ue):
    """Y for a unit line load at ue (jump of Y''' is +1): two regions, centred bases."""
    lo_mid, hi_mid = (-t + ue) / 2, (ue + t) / 2
    M = mpmath.zeros(8, 8)
    b = mpmath.zeros(8, 1)
    for i in range(2):
        bs = basis(-t - lo_mid)
        for k in range(4):
            M[i, k] = cond(kinds[0], i, bs[k], nu)
        bs = basis(t - hi_mid)
        for k in range(4):
            M[2 + i, 4 + k] = cond(kinds[1], i, bs[k], nu)
    b1, b2 = basis(ue - lo_mid), basis(ue - hi_mid)
    for o in range(4):
        for k in range(4):
            M[4 + o, k] = -b1[k][o]
            M[4 + o, 4 + k] = b2[k][o]
    b[7] = 1
    c = mpmath.lu_solve(M, b)

    def y(u):
        if u <= ue:
            bs, off = basis(u - lo_mid), 0
        else:
            bs, off = basis(u - hi_mid), 4
        return [sum(c[off + k] * bs[k][o] for k in range(4)) for o in range(4)]

    return y


def equilibrium(y, t, load, knots):
    """Integral of the ODE over the strip: [Y''' - 2 Y'] + integral of Y equals the load."""
    lo, hi = y(-t), y(t)
    got = (hi[3] - 2 * hi[1]) - (lo[3] - 2 * lo[1]) + mpmath.quad(lambda u: y(u)[0], [-t] + knots + [t])
    return abs(got - load) / (abs(load) + 1)


def main():
    nu = mpf(NU)
    d = mpf(E) * mpf(H) ** 3 / (12 * (1 - nu * nu))
    pi = mpmath.pi
    a = mpf(A)
    rows = []
    worst = mpf(0)
    for func in ("uniform", "hydrostatic", "point"):
        for lo in EDGES:
            for hi in EDGES:
                for b_f in (3.0, 1.0):
                    b = mpf(b_f)
                    for lf in (((None, None),) if func != "point" else LOADS):
                        if func == "uniform":
                            args = [E, H, NU, A, b_f, 3.0]
                        elif func == "hydrostatic":
                            args = [E, H, NU, A, b_f, 0.5, 2.5]
                        else:
                            args = [E, H, NU, A, b_f, 2.0, lf[0] * A, lf[1] * b_f]
                        pts = [(mpf(xf) * a, mpf(yf) * b) for xf, yf in POINTS]
                        acc = [[mpf(0)] * 4 for _ in pts]
                        acca = [[mpf(0)] * 4 for _ in pts]
                        snap = {}
                        for m in range(1, max(TERMS) + 1):
                            if func != "point" and m % 2 == 0:
                                continue
                            lam = pi * m / a
                            t = lam * b / 2
                            if func == "point":
                                xi, eta = mpf(args[6]), mpf(args[7])
                                pm = 2 * mpf(args[5]) * mpmath.sin(lam * xi) / a
                                yfn = solve_line((lo, hi), t, nu, lam * eta)
                                wfac, mfac = pm / (d * lam**3), pm / lam
                                load = mpf(1)
                                knots = [lam * eta]
                            else:
                                rlo = mpf(args[5])
                                rhi = rlo if func == "uniform" else mpf(args[6])
                                yfn = solve_single((lo, hi), t, nu, rlo, rhi)
                                mfac = 4 / (m * pi) / lam**2
                                wfac = mfac / (d * lam**2)
                                load = (rlo + rhi) * t
                                knots = []
                            if m <= 5:
                                worst = max(worst, equilibrium(yfn, t, load, knots))
                                if worst > mpf(10) ** -30:
                                    sys.exit("equilibrium check failed: %s %s %s m=%d" % (func, lo, hi, m))
                            for p, (x, y) in enumerate(pts):
                                y0, y1, y2, _ = yfn(lam * y)
                                sx, cx = mpmath.sin(lam * x), mpmath.cos(lam * x)
                                term = [wfac * y0 * sx, mfac * (y0 - nu * y2) * sx,
                                        mfac * (nu * y0 - y2) * sx, -(1 - nu) * mfac * y1 * cx]
                                for i in range(4):
                                    acc[p][i] += term[i]
                                    acca[p][i] += abs(term[i])
                            if m in TERMS:
                                snap[m] = ([list(r) for r in acc], [list(r) for r in acca])
                        for k in TERMS:
                            for p, (x, y) in enumerate(pts):
                                for i in range(4):
                                    rows.append((func, lo, hi, ",".join(repr(float(v)) for v in args),
                                                 repr(float(x)), repr(float(y)), k, i,
                                                 repr(float(snap[k][0][p][i])), repr(float(snap[k][1][p][i]))))
    w = sys.stdout.write
    w("# generator: tools/oracle/gen_levy_edges.py 1.0; mpmath %s; date %s; precision 100 digits\n"
      % (mpmath.__version__, datetime.date.today().isoformat()))
    w("# columns: function lo hi args x y terms index o scale. lo, hi: the edge at y = -b/2 and y = +b/2 (ss, clamped, free)\n")
    w("# args: uniform e,h,nu,a,b,q; hydrostatic e,h,nu,a,b,q_lo,q_hi; point e,h,nu,a,b,p,xi,eta. index 0 to 3: w, mx, my, mxy\n")
    w("# o: the partial sum (odd m <= terms; all m <= terms for point) as the nearest float64; scale: sum of the absolute values of the terms\n")
    w("# check: |y - o| <= 1e-10 * scale (f64). largest equilibrium difference (terms m <= 5): %s\n" % mpmath.nstr(worst, 3))
    for r in rows:
        w("\t".join(str(v) for v in r) + "\n")


main()
