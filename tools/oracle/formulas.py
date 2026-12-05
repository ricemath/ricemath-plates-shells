"""Route O and route S of the fixtures: mpmath at DPS digits.

Route O evaluates the stated closed form or partial sum of each function in mpmath. Route S is a
second, independent calculation: for axisymmetric plates the biharmonic general solution
(basis 1, rho^2, ln rho, rho^2 ln rho and the particular solution) with the constants from
mpmath.lu_solve of the boundary and continuity conditions and every derivative by mpmath.diff;
for the Levy series the constants of each term from mpmath.lu_solve and the derivatives by
mpmath.diff; for the Navier series the same partial sum in the other order at 80 digits with
mpmath.sinpi; for the membrane shells the equilibrium of the cap (the load resultant by
mpmath.quad) and the Laplace equation with the radii of curvature by mpmath.diff; for the edge
load of a cylinder the constants of the decaying basis from mpmath.lu_solve and the derivatives
by mpmath.diff. The generator stops when the two routes differ by more than the stated
agreement. No route calls the code of the crate.

Each route O function returns (values, scales): the scale of a value is the sum of the absolute
values of the terms of the stated form (the condition of the sum), or the stated magnitude. For
the series the scale is the sum of the absolute terms with every sine and cosine factor set to 1
(the error of a float sine of pi m x / a is about m eps, also where the exact value is 0).
"""

from __future__ import annotations

import mpmath as mp

DPS = 60
mp.mp.dps = DPS


def mpf(v: float) -> mp.mpf:
    """Return the exact value of a float as an mpmath number."""
    return mp.mpf(v)


# ---- plate ---------------------------------------------------------------------------------


def plate(e: mp.mpf, h: mp.mpf, nu: mp.mpf) -> tuple[list, list]:
    """Return the flexural rigidity D = E h^3 / (12 (1 - nu^2))."""
    d = e * h**3 / (12 * (1 - nu) * (1 + nu))
    return [d], [abs(d)]


# ---- solid circular plate, uniform load (seed) ---------------------------------------------


def circular_uniform(d: mp.mpf, nu: mp.mpf, edge: str,
        case: tuple[mp.mpf, mp.mpf, mp.mpf]) -> tuple[list, list]:
    """Return w, slope, Mr, Mt, Qr of a solid circular plate under a uniform load."""
    a, q, r = case
    s = (a - r) * (a + r)
    qd = q / d
    if edge == "clamped":
        vals = [qd * s * s / 64, -qd * r * s / 16, q * ((3 + nu) * s - 2 * a * a) / 16,
                q * ((1 + 3 * nu) * s - 2 * nu * a * a) / 16, -q * r / 2]
        scs = [abs(vals[0]), abs(vals[1]), abs(q) * ((3 + nu) * s + 2 * a * a) / 16,
               abs(q) * (abs(1 + 3 * nu) * s + 2 * abs(nu) * a * a) / 16, abs(vals[4])]
        glob = [abs(qd) * a**4 / 64, abs(qd) * a**3 / 16, abs(q) * a * a, abs(q) * a * a,
                abs(q) * a]
    else:
        vals = [qd * s * (4 * a * a / (1 + nu) + s) / 64,
                -qd * r * (2 * a * a / (1 + nu) + s) / 16, q * (3 + nu) * s / 16,
                q * (2 * (1 - nu) * a * a + (1 + 3 * nu) * s) / 16, -q * r / 2]
        scs = [abs(v) for v in vals]
        scs[3] = abs(q) * (2 * (1 - nu) * a * a + abs(1 + 3 * nu) * s) / 16
        glob = [abs(qd) * a**4 / (1 + nu), abs(qd) * a**3 / (1 + nu), abs(q) * a * a,
                abs(q) * a * a, abs(q) * a]
    return vals, fill(scs, glob)


def fill(scs: list, glob: list) -> list:
    """Return the scales, with the global magnitude where a scale is 0."""
    return [s if s > 0 else g for s, g in zip(scs, glob, strict=True)]


def lnr(r: mp.mpf, a: mp.mpf) -> mp.mpf:
    """Return ln(r / a)."""
    return mp.log(r / a)


# ---- solid circular plate, central point load and central patch ----------------------------


def circular_point(d: mp.mpf, nu: mp.mpf, edge: str,
        case: tuple[mp.mpf, mp.mpf, mp.mpf]) -> tuple[list, list]:
    """Return w, slope, Mr, Mt, Qr of a solid circular plate under a central point load."""
    a, p, r = case
    rho = r / a
    lg = lnr(r, a)
    k = p * a * a / (16 * mp.pi * d)
    om = (1 - rho) * (1 + rho)
    m4 = p / (4 * mp.pi)
    if edge == "clamped":
        vals = [k * (2 * rho * rho * lg + om), p * r / (4 * mp.pi * d) * lg,
                -m4 * (1 + (1 + nu) * lg), -m4 * (nu + (1 + nu) * lg)]
        scs = [abs(k) * (2 * rho * rho * abs(lg) + om), abs(vals[1]),
               abs(m4) * (1 + (1 + nu) * abs(lg)), abs(m4) * (abs(nu) + (1 + nu) * abs(lg))]
    else:
        c = (3 + nu) / (1 + nu)
        vals = [k * (c * om + 2 * rho * rho * lg), p * r / (4 * mp.pi * d) * (lg - 1 / (1 + nu)),
                -m4 * (1 + nu) * lg, m4 * ((1 - nu) - (1 + nu) * lg)]
        scs = [abs(k) * (c * om + 2 * rho * rho * abs(lg)),
               abs(p * r / (4 * mp.pi * d)) * (abs(lg) + 1 / (1 + nu)), abs(vals[2]),
               abs(m4) * ((1 - nu) + (1 + nu) * abs(lg))]
    vals.append(-p / (2 * mp.pi * r))
    scs.append(abs(vals[4]))
    glob = [abs(k), abs(p * a / d), abs(m4), abs(m4), abs(p / a)]
    return vals, fill(scs, glob)


def patch_k1(nu: mp.mpf, edge: str, g: mp.mpf) -> mp.mpf:
    """Return the constant k1 of the central patch load."""
    lg = mp.log(g)
    if edge == "clamped":
        return -(g**4) + 4 * g * g * lg
    return ((1 - nu) * g**4 + 4 * g * g * ((1 + nu) * lg - 1)) / (1 + nu)


def circular_patch(d: mp.mpf, nu: mp.mpf, edge: str,
        case: tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf]) -> tuple[list, list]:
    """Return w, slope, Mr, Mt, Qr of a solid circular plate, uniform load on r <= c."""
    a, q, c, r = case
    rho, g = r / a, c / a
    k1 = patch_k1(nu, edge, g)
    kk = q * a**3 / (16 * d)
    m16 = q * a * a / 16
    lg = mp.log(g)

    def wout(x: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
        lx = mp.log(x)
        lxg = mp.log(x / g)
        t = [-(g**4) * lx, -2 * g * g * lg, -2 * g * g * x * x * lxg, -g * g * (1 - x) * (1 + x),
             k1 * (1 - x) * (1 + x) / 2]
        return -a * kk * mp.fsum(t), abs(a * kk) * mp.fsum(abs(v) for v in t)

    if rho <= g:
        w0, s0 = wout(g)
        t = [(g**4 - rho**4) / 4, k1 * (g * g - rho * rho) / 2]
        w = w0 - a * kk * mp.fsum(t)
        ws = s0 + abs(a * kk) * mp.fsum(abs(v) for v in t)
        ph = [rho**3, k1 * rho]
        mr = [(3 + nu) * rho * rho, (1 + nu) * k1]
        mt = [(1 + 3 * nu) * rho * rho, (1 + nu) * k1]
        qr = -q * a * rho / 2
    else:
        w, ws = wout(rho)
        lrg = mp.log(rho / g)
        ph = [g**4 / rho, 4 * g * g * rho * lrg, k1 * rho]
        mr = [-(1 - nu) * g**4 / rho**2, 4 * g * g * ((1 + nu) * lrg + 1), (1 + nu) * k1]
        mt = [(1 - nu) * g**4 / rho**2, 4 * g * g * ((1 + nu) * lrg + nu), (1 + nu) * k1]
        qr = -q * a * g * g / (2 * rho)
    vals = [w, kk * mp.fsum(ph), -m16 * mp.fsum(mr), -m16 * mp.fsum(mt), qr]
    scs = [ws, abs(kk) * mp.fsum(abs(v) for v in ph), abs(m16) * mp.fsum(abs(v) for v in mr),
           abs(m16) * mp.fsum(abs(v) for v in mt), abs(qr)]
    glob = [abs(a * kk), abs(kk), abs(m16), abs(m16), abs(q * a)]
    return vals, fill(scs, glob)


# ---- annular plate, inner edge free --------------------------------------------------------


def annular(d: mp.mpf, nu: mp.mpf, edge: str,
        case: tuple[mp.mpf, mp.mpf, str, mp.mpf, mp.mpf]) -> tuple[list, list]:
    """Return w, slope, Mr, Mt, Qr of an annular plate (route O: the slope form, 2 by 2)."""
    a, b, load, f, r = case
    rho, be = r / a, b / a
    lg, lb = mp.log(rho), mp.log(be)
    if load == "uniform":
        rhs1 = -(3 + nu) * be * be + 4 * be * be * ((1 + nu) * lb + 1)
        rhs2 = -1 if edge == "clamped" else -(3 + nu) + 4 * be * be
    else:
        rhs1 = -(1 + nu) * lb - 1
        rhs2 = 0 if edge == "clamped" else -1
    if edge == "clamped":
        m = mp.matrix([[1 + nu, -(1 - nu) / be**2], [1, 1]])
    else:
        m = mp.matrix([[1 + nu, -(1 - nu) / be**2], [1 + nu, -(1 - nu)]])
    c = mp.lu_solve(m, mp.matrix([rhs1, rhs2]))
    c1, c2 = c[0], c[1]
    om = (1 - rho) * (1 + rho)
    if load == "uniform":
        kk = f * a**3 / (16 * d)
        m16 = f * a * a / 16
        tw = [(1 - rho**4) / 4, be * be * om, 2 * be * be * rho * rho * lg, c1 * om / 2, -c2 * lg]
        tp = [rho**3, -4 * be * be * rho * lg, c1 * rho, c2 / rho]
        tr = [(3 + nu) * rho**2, -4 * be * be * ((1 + nu) * lg + 1), (1 + nu) * c1,
              -(1 - nu) * c2 / rho**2]
        tt = [(1 + 3 * nu) * rho**2, -4 * be * be * ((1 + nu) * lg + nu), (1 + nu) * c1,
              (1 - nu) * c2 / rho**2]
        qr = -f * a * (rho - be) * (rho + be) / (2 * rho)
    else:
        kk = f * a / (4 * mp.pi * d)
        m16 = f / (4 * mp.pi)
        tw = [-om / 4, -rho * rho * lg / 2, c1 * om / 2, -c2 * lg]
        tp = [rho * lg, c1 * rho, c2 / rho]
        tr = [(1 + nu) * lg, 1, (1 + nu) * c1, -(1 - nu) * c2 / rho**2]
        tt = [(1 + nu) * lg, nu, (1 + nu) * c1, (1 - nu) * c2 / rho**2]
        qr = -f / (2 * mp.pi * r)
    vals = [-a * kk * mp.fsum(tw), kk * mp.fsum(tp), -m16 * mp.fsum(tr), -m16 * mp.fsum(tt), qr]
    scs = [abs(a * kk) * mp.fsum(abs(v) for v in tw), abs(kk) * mp.fsum(abs(v) for v in tp),
           abs(m16) * mp.fsum(abs(v) for v in tr), abs(m16) * mp.fsum(abs(v) for v in tt),
           abs(qr)]
    glob = [abs(a * kk), abs(kk), abs(m16), abs(m16), abs(m16 / a)]
    return vals, fill(scs, glob)


# ---- route S of the axisymmetric plates: the biharmonic general solution -------------------


def axi_ops(d: mp.mpf, nu: mp.mpf, f: object, r: mp.mpf) -> list[mp.mpf]:
    """Return w, w', Mr, Mt, Qr of the function f at r (derivatives by mpmath.diff)."""
    d0, d1, d2, d3 = (mp.diff(f, r, n) for n in range(4))
    mr = -d * (d2 + nu * d1 / r)
    mt = -d * (d1 / r + nu * d2)
    qr = -d * (d3 + d2 / r - d1 / (r * r))
    return [d0, d1, mr, mt, qr]


def axi_s(d: mp.mpf, nu: mp.mpf, regions: list, conds: list, r: mp.mpf) -> list[mp.mpf]:
    """Solve the constants of the general solution and return w, w', Mr, Mt, Qr at r.

    regions: [(r_low, r_high, basis functions, particular function)].
    conds: ("bc", region, op, at, value) or ("cont", region_a, region_b, op, at).
    """
    idx = []
    n = 0
    for reg in regions:
        idx.append(n)
        n += len(reg[2])
    m = mp.matrix(n, n)
    rhs = mp.matrix(n, 1)
    for row, c in enumerate(conds):
        if c[0] == "bc":
            _, ri, op, at, val = c
            sides = [(ri, 1)]
            rhs[row] = val
        else:
            _, ra, rb, op, at = c
            sides = [(ra, 1), (rb, -1)]
        for ri, sign in sides:
            _, _, basis, part = regions[ri]
            for j, fb in enumerate(basis):
                m[row, idx[ri] + j] += sign * axi_ops(d, nu, fb, at)[op]
            rhs[row] -= sign * axi_ops(d, nu, part, at)[op]
    sol = mp.lu_solve(m, rhs)
    for ri, (lo, hi, basis, part) in enumerate(regions):
        if lo <= r <= hi:
            cs = [sol[idx[ri] + j] for j in range(len(basis))]

            def wf(x: mp.mpf, cs: list = cs, basis: list = basis, part: object = part) -> mp.mpf:
                return part(x) + mp.fsum(c * fb(x) for c, fb in zip(cs, basis, strict=True))

            return axi_ops(d, nu, wf, r)
    msg = f"r {r} in no region"
    raise ValueError(msg)


W, W1, MR, QR = 0, 1, 2, 4


def outer_bc(edge: str) -> int:
    """Return the operator of the second outer edge condition."""
    return W1 if edge == "clamped" else MR


def basis(a: mp.mpf, *, full: bool) -> list:
    """Return the basis 1, rho^2 (and ln rho, rho^2 ln rho when full)."""
    out = [lambda _x: mp.mpf(1), lambda x: (x / a) ** 2]
    if full:
        out += [lambda x: mp.log(x / a), lambda x: (x / a) ** 2 * mp.log(x / a)]
    return out


def zero(_x: mp.mpf) -> mp.mpf:
    """Return 0 (no particular solution)."""
    return mp.mpf(0)


def circular_s(d: mp.mpf, nu: mp.mpf, edge: str,
        case: tuple[mp.mpf, str, mp.mpf, mp.mpf | None, mp.mpf]) -> list[mp.mpf]:
    """Return route S of a solid circular plate (uniform, point or patch load)."""
    a, load, f, c, r = case
    def unif(x: mp.mpf) -> mp.mpf:
        return f * x**4 / (64 * d)

    ob = outer_bc(edge)
    if load == "uniform":
        regs = [(mp.mpf(0), a, basis(a, full=False), unif)]
        conds = [("bc", 0, W, a, 0), ("bc", 0, ob, a, 0)]
    elif load == "point":
        b = [*basis(a, full=False), lambda x: (x / a) ** 2 * mp.log(x / a)]
        regs = [(mp.mpf(0), a, b, zero)]
        conds = [("bc", 0, W, a, 0), ("bc", 0, ob, a, 0), ("bc", 0, QR, a, -f / (2 * mp.pi * a))]
    else:
        regs = [(mp.mpf(0), c, basis(a, full=False), unif), (c, a, basis(a, full=True), zero)]
        conds = [("cont", 0, 1, op, c) for op in (W, W1, MR, QR)]
        conds += [("bc", 1, W, a, 0), ("bc", 1, ob, a, 0)]
    return axi_s(d, nu, regs, conds, r)


def annular_s(d: mp.mpf, nu: mp.mpf, edge: str,
        case: tuple[mp.mpf, mp.mpf, str, mp.mpf, mp.mpf]) -> list[mp.mpf]:
    """Return route S of an annular plate with a free inner edge."""
    a, b, load, f, r = case
    if load == "uniform":
        def part(x: mp.mpf) -> mp.mpf:
            return f * x**4 / (64 * d)
        qb = mp.mpf(0)
    else:
        part = zero
        qb = -f / (2 * mp.pi * b)
    regs = [(b, a, basis(a, full=True), part)]
    conds = [("bc", 0, MR, b, 0), ("bc", 0, QR, b, qb), ("bc", 0, W, a, 0),
             ("bc", 0, outer_bc(edge), a, 0)]
    return axi_s(d, nu, regs, conds, r)


# ---- Navier double series ------------------------------------------------------------------


def navier_terms(kind: str, d: mp.mpf, nu: mp.mpf,
        case: tuple[list, mp.mpf, list, list, int], order: str = "mn") -> tuple[list, list]:
    """Return the partial sums w, Mx, My, Mxy and the sums of the absolute terms."""
    size, f, extra, at, terms = case
    a, b = size
    x, y = at
    pi = mp.pi
    acc = [[], [], [], []]
    mag = [[], [], [], []]
    mrange = range(1, terms + 1)
    pairs = [(m, n) for m in mrange for n in mrange]
    if order == "nm":
        pairs = [(m, n) for n in reversed(mrange) for m in reversed(mrange)]
    sinpi = mp.sinpi if order == "nm" else (lambda t: mp.sin(pi * t))
    cospi = mp.cospi if order == "nm" else (lambda t: mp.cos(pi * t))
    for m, n in pairs:
        if kind in ("uniform", "patch") and (m % 2 == 0 or n % 2 == 0):
            continue
        if kind == "uniform":
            cmn = 16 * f / (pi * pi * m * n)
            cabs = abs(cmn)
        elif kind == "patch":
            xi, eta, u, v = extra
            cabs = abs(16 * f / (pi * pi * m * n))
            cmn = (16 * f / (pi * pi * m * n) * sinpi(m * xi / a) * sinpi(n * eta / b)
                   * sinpi(m * u / (2 * a)) * sinpi(n * v / (2 * b)))
        else:
            xi, eta = extra
            cabs = abs(4 * f / (a * b))
            cmn = 4 * f / (a * b) * sinpi(m * xi / a) * sinpi(n * eta / b)
        am, bn = mp.mpf(m) / a, mp.mpf(n) / b
        den = pi * pi * (am * am + bn * bn) ** 2
        g = cmn / den
        ga = cabs / den
        sxy = sinpi(m * x / a) * sinpi(n * y / b)
        cxy = cospi(m * x / a) * cospi(n * y / b)
        acc[0].append(g / (pi * pi * d) * sxy)
        acc[1].append(g * (am * am + nu * bn * bn) * sxy)
        acc[2].append(g * (bn * bn + nu * am * am) * sxy)
        acc[3].append(-g * (1 - nu) * am * bn * cxy)
        mag[0].append(ga / (pi * pi * d))
        mag[1].append(ga * (am * am + abs(nu) * bn * bn))
        mag[2].append(ga * (bn * bn + abs(nu) * am * am))
        mag[3].append(ga * abs(1 - nu) * am * bn)
    return [mp.fsum(t) for t in acc], [mp.fsum(t) for t in mag]


def navier(kind: str, d: mp.mpf, nu: mp.mpf,
        case: tuple[list, mp.mpf, list, list, int]) -> tuple[list, list]:
    """Return route O of a Navier row."""
    size, f, extra, at, terms = case
    vals, scs = navier_terms(kind, d, nu, (size, f, extra, at, terms))
    glob = [abs(f) * size[0] ** 4 / d, abs(f) * size[0] ** 2, abs(f) * size[0] ** 2,
            abs(f) * size[0] ** 2]
    if kind == "point":
        glob = [abs(f) * size[0] ** 2 / d, abs(f), abs(f), abs(f)]
    return vals, fill(scs, glob)


def navier_s(kind: str, d: mp.mpf, nu: mp.mpf, case: tuple[list, mp.mpf, list, list, int]) -> list:
    """Return route S of a Navier row: the other order at 80 digits with sinpi and cospi."""
    size, f, extra, at, terms = case
    with mp.workdps(80):
        vals, _ = navier_terms(kind, d, nu, (size, f, extra, at, terms), "nm")
    return vals


# ---- Levy single series --------------------------------------------------------------------


def levy_ab(edge: str, t: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return the constants A, B of one Levy term (route O: closed form)."""
    if edge == "ss":
        return -(2 + t * mp.tanh(t)) / (2 * mp.cosh(t)), 1 / (2 * mp.cosh(t))
    den = t + mp.sinh(t) * mp.cosh(t)
    return -(mp.sinh(t) + t * mp.cosh(t)) / den, mp.sinh(t) / den


def levy(edge: str, d: mp.mpf, nu: mp.mpf, case: tuple[list, mp.mpf, list, int],
         route: str = "O") -> tuple[list, list]:
    """Return the partial sums w, Mx, My, Mxy of a Levy row and the sums of absolute terms.

    Route S: A and B from mpmath.lu_solve of the edge conditions, derivatives by mpmath.diff.
    """
    size, q, at, terms = case
    a, b = size
    x, y = at
    acc = [[], [], [], []]
    mag = [[], [], [], []]
    for m in range(1, terms + 1, 2):
        lam = m * mp.pi / a
        t = lam * b / 2
        qm = 4 * q / (m * mp.pi)
        base = qm / (d * lam**4)
        if route == "O":
            aa, bb = levy_ab(edge, t)
            s = lam * y
            yv = base * (1 + aa * mp.cosh(s) + bb * s * mp.sinh(s))
            y1 = base * lam * (aa * mp.sinh(s) + bb * (mp.sinh(s) + s * mp.cosh(s)))
            y2 = base * lam**2 * (aa * mp.cosh(s) + bb * (2 * mp.cosh(s) + s * mp.sinh(s)))
            ch, sh = mp.cosh(s), mp.sinh(s)
            ya = abs(base) * (1 + abs(aa * ch) + abs(bb * s * sh))
            y1a = abs(base) * lam * (abs(aa * sh) + abs(bb * sh) + abs(bb * s * ch))
            y2a = abs(base) * lam**2 * (abs(aa * ch) + abs(2 * bb * ch) + abs(bb * s * sh))
        else:
            f1 = [lambda z, lam=lam: mp.cosh(lam * z),
                  lambda z, lam=lam: lam * z * mp.sinh(lam * z)]
            n2 = 1 if edge == "clamped" else 2
            mat = mp.matrix([[mp.diff(f, b / 2, k) for f in f1] for k in (0, n2)])
            cs = mp.lu_solve(mat, mp.matrix([-1, 0]))

            def yf(z: mp.mpf, cs: mp.matrix = cs, f1: list = f1, base: mp.mpf = base) -> mp.mpf:
                return base * (1 + cs[0] * f1[0](z) + cs[1] * f1[1](z))

            yv, y1, y2 = (mp.diff(yf, y, k) for k in range(3))
            ya, y1a, y2a = abs(yv), abs(y1), abs(y2)
        sx, cx = mp.sin(lam * x), mp.cos(lam * x)
        acc[0].append(yv * sx)
        acc[1].append(d * (lam * lam * yv - nu * y2) * sx)
        acc[2].append(-d * (y2 - nu * lam * lam * yv) * sx)
        acc[3].append(-d * (1 - nu) * lam * y1 * cx)
        mag[0].append(ya)
        mag[1].append(d * (lam * lam * ya + abs(nu) * y2a))
        mag[2].append(d * (y2a + abs(nu) * lam * lam * ya))
        mag[3].append(d * abs(1 - nu) * lam * y1a)
    vals = [mp.fsum(v) for v in acc]
    scs = [mp.fsum(t) for t in mag]
    glob = [abs(q) * a**4 / d, abs(q) * a * a, abs(q) * a * a, abs(q) * a * a]
    return vals, fill(scs, glob)


# ---- membrane shells under internal pressure -----------------------------------------------


def membrane(kind: str, p: mp.mpf, g: list) -> tuple[list, list]:
    """Return the two membrane stress resultants of a shell under internal pressure p."""
    if kind == "sphere_pressure":
        vals = [p * g[0] / 2, p * g[0] / 2]
    elif kind == "cylinder_pressure":
        vals = [p * g[0] / 2, p * g[0]]
    elif kind == "cone_pressure":
        al, r0 = g
        vals = [p * r0 / (2 * mp.cos(al)), p * r0 / mp.cos(al)]
    elif kind == "ellipsoid_pressure":
        a, b, ph = g
        gg = mp.sqrt((a * mp.sin(ph)) ** 2 + (b * mp.cos(ph)) ** 2)
        r2 = a * a / gg
        t = [b * b, -(a - b) * (a + b) * mp.sin(ph) ** 2]
        vals = [p * r2 / 2, p * r2 * mp.fsum(t) / (2 * b * b)]
        return vals, [abs(vals[0]), abs(p * r2) * mp.fsum(abs(v) for v in t) / (2 * b * b)]
    else:
        a, r0, ph = g
        r = r0 + a * mp.sin(ph)
        vals = [p * a * (r + r0) / (2 * r), p * a / 2]
    return vals, [abs(v) for v in vals]


def meridian_s(p: mp.mpf, rz: object, ph: mp.mpf, start: mp.mpf) -> list[mp.mpf]:
    """Return N_phi, N_theta by the equilibrium of the cap and the Laplace equation.

    rz(psi) gives (r, z) of the meridian at the normal angle psi (from the axis). The axial
    pressure resultant of the cap from `start` to ph is mpmath.quad of p cos(psi) 2 pi r r1.
    """
    def r_of(s: mp.mpf) -> mp.mpf:
        return rz(s)[0]

    def r1(s: mp.mpf) -> mp.mpf:
        return mp.sqrt(mp.diff(r_of, s) ** 2 + mp.diff(lambda u: rz(u)[1], s) ** 2)

    f = mp.quad(lambda s: p * mp.cos(s) * 2 * mp.pi * r_of(s) * r1(s), [start, ph])
    r = r_of(ph)
    nphi = f / (2 * mp.pi * r * mp.sin(ph))
    r2 = r / mp.sin(ph)
    return [nphi, r2 * (p - nphi / r1(ph))]


def membrane_s(kind: str, p: mp.mpf, g: list) -> list[mp.mpf] | None:
    """Return route S of a membrane row (None for the sphere and the cylinder: definitions)."""
    if kind == "ellipsoid_pressure":
        a, b, ph = g

        def rz(s: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
            gg = mp.sqrt((a * mp.sin(s)) ** 2 + (b * mp.cos(s)) ** 2)
            return a * a * mp.sin(s) / gg, b * b * mp.cos(s) / gg

        return meridian_s(p, rz, ph, mp.mpf(0))
    if kind == "torus_pressure":
        a, r0, ph = g
        return meridian_s(p, lambda s: (r0 + a * mp.sin(s), a * mp.cos(s)), ph, mp.mpf(0))
    if kind == "cone_pressure":
        al, r0 = g
        s_end = r0 / mp.sin(al)
        f = mp.quad(lambda s: p * mp.sin(al) * 2 * mp.pi * s * mp.sin(al), [0, s_end])
        return [f / (2 * mp.pi * r0 * mp.cos(al)), p * r0 / mp.cos(al)]
    return None


# ---- domes under dead load and snow --------------------------------------------------------


def dome(kind: str, g: mp.mpf, geo: list) -> tuple[list, list]:
    """Return N_phi (N_s), N_theta of a dome or conical roof (route O: closed form)."""
    if kind == "spherical_dome_weight":
        rad, ph = geo
        c = 1 + mp.cos(ph)
        t = [1 / c, -mp.cos(ph)]
        vals = [-g * rad / c, g * rad * mp.fsum(t)]
        return vals, [abs(vals[0]), abs(g * rad) * mp.fsum(abs(v) for v in t)]
    if kind == "spherical_dome_snow":
        rad, ph = geo
        vals = [-g * rad / 2, -g * rad / 2 * mp.cos(2 * ph)]
        return vals, [abs(vals[0]), abs(g * rad / 2)]
    al, s = geo
    vals = [-g * s / (2 * mp.cos(al)), -g * s * mp.sin(al) ** 2 / mp.cos(al)]
    return vals, fill([abs(v) for v in vals], [abs(g)] * 2)


def dome_s(kind: str, g: mp.mpf, geo: list) -> list[mp.mpf]:
    """Return route S: the cap weight by mpmath.quad and the Laplace equation."""
    if kind == "conical_roof_weight":
        al, s = geo
        r0 = s * mp.sin(al)
        wgt = mp.quad(lambda u: g * 2 * mp.pi * u * mp.sin(al), [0, s])
        return [-wgt / (2 * mp.pi * r0 * mp.cos(al)), -g * mp.sin(al) * r0 / mp.cos(al)]
    rad, ph = geo
    if kind == "spherical_dome_weight":
        def load(_u: mp.mpf) -> mp.mpf:
            return g
        pn = -g * mp.cos(ph)
    else:
        def load(u: mp.mpf) -> mp.mpf:
            return g * mp.cos(u)
        pn = -g * mp.cos(ph) ** 2
    wgt = mp.quad(lambda u: load(u) * 2 * mp.pi * rad * mp.sin(u) * rad, [0, ph])
    r = rad * mp.sin(ph)
    nphi = -wgt / (2 * mp.pi * r * mp.sin(ph))
    return [nphi, rad * (pn - nphi / rad)]


# ---- long cylinder under edge loads --------------------------------------------------------


def cyl_beta(nu: mp.mpf, rad: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Return beta = (3 (1 - nu^2) / (R^2 h^2))^(1/4)."""
    return mp.root(3 * (1 - nu) * (1 + nu) / (rad * rad * h * h), 4)


def cylinder_edge(d: mp.mpf, nu: mp.mpf,
        case: tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf, mp.mpf]) -> tuple[list, list]:
    """Return w, slope, Mx, Qx of a long cylinder with the edge moment m0 and shear q0."""
    h, rad, m0, q0, x = case
    be = cyl_beta(nu, rad, h)
    e = mp.exp(-be * x)
    f1, f2 = e * mp.cos(be * x), e * mp.sin(be * x)
    tw = [be * m0 * f2, -be * m0 * f1, -q0 * f1]
    ts = [2 * be * m0 * f1, q0 * f1, q0 * f2]
    tm = [m0 * f1, m0 * f2, q0 / be * f2]
    tq = [-2 * be * m0 * f2, q0 * f1, -q0 * f2]
    cw, cs = 1 / (2 * be**3 * d), 1 / (2 * be**2 * d)
    vals = [cw * mp.fsum(tw), cs * mp.fsum(ts), mp.fsum(tm), mp.fsum(tq)]
    scs = [cw * mp.fsum(abs(v) for v in tw), cs * mp.fsum(abs(v) for v in ts),
           mp.fsum(abs(v) for v in tm), mp.fsum(abs(v) for v in tq)]
    big = abs(m0) + abs(q0) / be
    glob = [cw * big * be, cs * big * be, big, big * be]
    return vals, fill(scs, glob)


def cylinder_edge_s(d: mp.mpf, nu: mp.mpf,
        case: tuple[mp.mpf, mp.mpf, mp.mpf, mp.mpf, mp.mpf]) -> list[mp.mpf]:
    """Return route S: the decaying basis with constants from mpmath.lu_solve, mpmath.diff."""
    h, rad, m0, q0, x = case
    be = cyl_beta(nu, rad, h)
    fs = [lambda u: mp.exp(-be * u) * mp.cos(be * u), lambda u: mp.exp(-be * u) * mp.sin(be * u)]
    mat = mp.matrix([[-d * mp.diff(f, 0, k) for f in fs] for k in (2, 3)])
    cs = mp.lu_solve(mat, mp.matrix([m0, q0]))

    def wf(u: mp.mpf) -> mp.mpf:
        return cs[0] * fs[0](u) + cs[1] * fs[1](u)

    w0, w1, w2, w3 = (mp.diff(wf, x, k) for k in range(4))
    return [w0, w1, -d * w2, -d * w3]
