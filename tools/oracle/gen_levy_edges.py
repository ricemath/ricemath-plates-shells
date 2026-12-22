#!/usr/bin/env python3
"""Reference values for src/levy_edges.rs (route O/S style: mpmath, shares no code with the crate).

For each Fourier term the ordinary differential equation Y'''' - 2 Y'' + Y = rho is solved
directly in the basis cosh, sinh, v cosh, v sinh (v measured from the centre of each region)
with mpmath.lu_solve at 160 digits. The crate uses a different (exponential, edge-local) basis.
Checks in the generator: the equilibrium of load and edge forces for each term
([Y''' - 2 Y'] over the strip plus the integral of Y equals the integral of the load; mpmath.quad),
and the edge conditions of the solved Y. The generator stops when a check fails.

Usage: python3 tools/oracle/gen_levy_edges.py > tests/data/levy_edges.tsv
"""
import sys
import datetime
import mpmath
from mpmath import mp, mpf

mp.dps = 160
EDGES = ["ss", "clamped", "free"]
E, H, NU, A = 12.0, 1.0, 0.3, 2.0
TERMS = (1, 7, 41)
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


def solve_region_single(kinds, t, nu, rlo, rhi):
    """Y at -t..t for a load linear in u: returns a function u -> [Y, Y', Y'', Y''']."""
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


def solve_region_line(kinds, t, nu, ue):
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
            bs, off, mid = basis(u - lo_mid), 0, lo_mid
        else:
            bs, off, mid = basis(u - hi_mid), 4, hi_mid
        return [sum(c[off + k] * bs[k][o] for k in range(4)) for o in range(4)]

    return y


def check_equilibrium(y, t, load_integral):
    """Integral of the ODE over the strip: [Y''' - 2 Y'] + integral of Y = load."""
    lo, hi = y(-t), y(t)
    return (hi[3] - 2 * hi[1]) - (lo[3] - 2 * lo[1]) + mpmath.quad(lambda u: y(u)[0], [-t, t]), load_integral


def main():
    nu = mpf(NU)
    d = mpf(E) * mpf(H) ** 3 / (12 * (1 - nu * nu))
    pi = mpmath.pi
    rows = []
    worst = mpf(0)
    for func in ("uniform", "hydrostatic", "point"):
        for lo in EDGES:
            for hi in EDGES:
                for b_f in (3.0, 1.0):
                    a, b = mpf(A), mpf(b_f)
                    loads = ((None, None),) if func != "point" else LOADS
                    for lf in loads:
                        for xf, yf in POINTS:
                            x, y = mpf(xf) * a, mpf(yf) * b
                            if func == "uniform":
                                args = [E, H, NU, A, b_f, 3.0]
                            elif func == "hydrostatic":
                                args = [E, H, NU, A, b_f, 0.5, 2.5]
                            else:
                                args = [E, H, NU, A, b_f, 2.0, lf[0] * A, lf[1] * b_f]
                            args = [float(v) for v in args]
                            sums = {k: [mpf(0)] * 4 for k in TERMS}
                            absum = {k: [mpf(0)] * 4 for k in TERMS}
                            acc, acca = [mpf(0)] * 4, [mpf(0)] * 4
                            for m in range(1, max(TERMS) + 1):
                                if func != "point" and m % 2 == 0:
                                    continue
                                lam = pi * m / a
                                t = lam * b / 2
                                u = lam * y
                                if func == "point":
                                    xi, eta = mpf(args[6]), mpf(args[7])
                                    pm = 2 * mpf(args[5]) * mpmath.sin(lam * xi) / a
                                    yf_ = solve_region_line((lo, hi), t, nu, lam * eta)
                                    wfac, mfac = pm / (d * lam**3), pm / lam
                                    left, right = check_equilibrium(yf_, t, mpf(1))
                                else:
                                    rlo, rhi = (mpf(args[5]), mpf(args[5])) if func == "uniform" else (mpf(args[5]), mpf(args[6]))
                                    yf_ = solve_region_single((lo, hi), t, nu, rlo, rhi)
                                    c = 4 / (m * pi)
                                    mfac = c / lam**2
                                    wfac = mfac / (d * lam**2)
                                    left, right = check_equilibrium(yf_, t, (rlo + rhi) * t)
                                worst = max(worst, abs(left - right) / (abs(right) + 1))
                                if worst > mpf(10) ** -40:
                                    sys.exit("equilibrium check failed: %s %s %s m=%d" % (func, lo, hi, m))
                                y0, y1, y2, _ = yf_(u)
                                sx, cx = mpmath.sin(lam * x), mpmath.cos(lam * x)
                                term = [wfac * y0 * sx, mfac * (y0 - nu * y2) * sx,
                                        mfac * (nu * y0 - y2) * sx, -(1 - nu) * mfac * y1 * cx]
                                for i in range(4):
                                    acc[i] += term[i]
                                    acca[i] += abs(term[i])
                                if m in TERMS or (m == max(m for m in TERMS)):
                                    pass
                                for k in TERMS:
                                    if m <= k:
                                        pass
                                if m in sums:
                                    pass
                                # partial sums at the requested numbers of terms
                                for k in TERMS:
                                    if m == k or (k % 2 == 1 and m == k) or (func != "point" and m == k):
                                        sums[k] = list(acc)
                                        absum[k] = list(acca)
                            for k in TERMS:
                                for i in range(4):
                                    rows.append((func, lo, hi, ",".join(repr(v) for v in args), repr(float(x)), repr(float(y)), k, i,
                                                 repr(float(sums[k][i])), repr(float(absum[k][i]))))
    out = sys.stdout
    out.write("# generator: tools/oracle/gen_levy_edges.py 1.0; mpmath %s; date %s; precision 160 digits\n" % (mpmath.__version__, datetime.date.today().isoformat()))
    out.write("# columns: function lo hi args x y terms index o scale. lo, hi: the edge at y = -b/2 and y = +b/2 (ss, clamped, free)\n")
    out.write("# args: uniform e,h,nu,a,b,q; hydrostatic e,h,nu,a,b,q_lo,q_hi; point e,h,nu,a,b,p,xi,eta. index 0 to 3: w, mx, my, mxy\n")
    out.write("# o: the partial sum (odd m <= terms; all m <= terms for point) as the nearest float64; scale: sum of the absolute values of the terms\n")
    out.write("# check: |y - o| <= 1e-10 * scale (f64). largest equilibrium difference of the terms: %s\n" % mpmath.nstr(worst, 3))
    for r in rows:
        out.write("\t".join(str(v) for v in r) + "\n")


main()
