"""Float mirror of the stated methods in numpy float64 or float32.

The generator runs each method of the stub docs (and of the seed code) in the float type and
measures its error against route O. The tolerance factor k of a fixture row is the smallest
power of two at least 4 times that error (in units of eps * scale), and at least 16. The mirror
uses the C library of the host for exp, log, sin, cos and sqrt; the crate uses libm; the factor
4 covers the difference. The mirror is not route X and not route O.
"""

from __future__ import annotations

import numpy as np


class Mirror:
    """The methods in one float type."""

    def __init__(self, dtype: type) -> None:
        """Bind the float type (np.float64 or np.float32)."""
        self.f = dtype
        self.pi = dtype(np.pi)

    def ln_ratio(self, x: np.floating, y: np.floating) -> np.floating:
        """Return ln(x / y): ln_1p((x - y) / y) when y / 2 <= x <= 2 y, else ln(x / y)."""
        f = self.f
        if f(0.5) * y <= x <= f(2) * y:
            return np.log1p((x - y) / y)
        return np.log(x / y)

    def plate(self, e: float, h: float, nu: float) -> np.floating:
        """Return D = ((e h) h) h / (12 ((1 - nu)(1 + nu)))."""
        f = self.f
        e, h, nu = f(e), f(h), f(nu)
        return e * h * h * h / (f(12) * ((f(1) - nu) * (f(1) + nu)))

    # ---- circular plates -------------------------------------------------------------------

    def circular_uniform(self, d: np.floating, nu: np.floating, edge: str,
            case: tuple[float, float, float]) -> list:
        """Return w, slope, Mr, Mt, Qr by the method of src/circular.rs."""
        a, q, r = case
        f = self.f
        a, q, r = f(a), f(q), f(r)
        s = (a - r) * (a + r)
        qd = q / d
        one, two = f(1), f(2)
        if edge == "clamped":
            w = qd * s / f(64) * s
            sl = -(qd * r / f(16) * s)
            mr = q * ((f(3) + nu) * s - two * a * a) / f(16)
            mt = q * ((one + f(3) * nu) * s - two * nu * a * a) / f(16)
        else:
            w = qd * s / f(64) * (f(4) * a * a / (one + nu) + s)
            sl = -(qd * r / f(16) * (two * a * a / (one + nu) + s))
            mr = q * ((f(3) + nu) * s) / f(16)
            mt = q * (two * (one - nu) * a * a + (one + f(3) * nu) * s) / f(16)
        return [w, sl, mr, mt, -(q * r / two)]

    def circular_point(self, d: np.floating, nu: np.floating, edge: str,
            case: tuple[float, float, float]) -> list:
        """Return w, slope, Mr, Mt, Qr of the central point load (stub of circular_load)."""
        a, p, r = case
        f = self.f
        a, p, r = f(a), f(p), f(r)
        one, pi = f(1), self.pi
        rho = r / a
        lg = self.ln_ratio(r, a)
        om = (a - r) / a * ((a + r) / a)
        k = p / (f(16) * pi) * (a * a) / d
        m4 = p / (f(4) * pi)
        sk = p / (f(4) * pi) * r / d
        if edge == "clamped":
            vals = [k * (f(2) * rho * rho * lg + om), sk * lg, -(m4 * (one + (one + nu) * lg)),
                    -(m4 * (nu + (one + nu) * lg))]
        else:
            cc = (f(3) + nu) / (one + nu)
            vals = [k * (cc * om + f(2) * rho * rho * lg), sk * (lg - one / (one + nu)),
                    -(m4 * (one + nu) * lg), m4 * ((one - nu) - (one + nu) * lg)]
        return [*vals, -(p / (f(2) * pi)) / r]

    def circular_patch(self, d: np.floating, nu: np.floating, edge: str,
            case: tuple[float, float, float, float]) -> list:
        """Return w, slope, Mr, Mt, Qr of the central patch load (stub of circular_load)."""
        a, q, c, r = case
        f = self.f
        a, q, c, r = f(a), f(q), f(c), f(r)
        one, two, four = f(1), f(2), f(4)
        g = c / a
        rho = r / a
        lg = self.ln_ratio(c, a)
        g2 = g * g
        g4 = g2 * g2
        rho2 = rho * rho
        if edge == "clamped":
            k1 = four * g2 * lg - g4
        else:
            k1 = ((one - nu) * g4 + four * g2 * ((one + nu) * lg - one)) / (one + nu)
        kk = q / d * a * a * a / f(16)
        m16 = q * a * a / f(16)
        omg = (a - c) / a * ((a + c) / a)
        if r <= c:
            wg = -(a * kk) * (-((g4 + two * g2) * lg) + (k1 / two - g2) * omg)
            d2 = (c - r) / a * ((c + r) / a)
            w = wg - a * kk * (d2 * ((g2 + rho2) / four + k1 / two))
            ph = kk * rho * (rho2 + k1)
            mr = -(m16 * ((f(3) + nu) * rho2 + (one + nu) * k1))
            mt = -(m16 * ((one + f(3) * nu) * rho2 + (one + nu) * k1))
            qr = -(q * r) / two
        else:
            lr = self.ln_ratio(r, a)
            lrg = self.ln_ratio(r, c)
            om = (a - r) / a * ((a + r) / a)
            w = -(a * kk) * (-(g4 * lr) - two * g2 * lg - two * g2 * rho2 * lrg
                             + (k1 / two - g2) * om)
            ph = kk * (g4 / rho + four * g2 * rho * lrg + k1 * rho)
            mr = -(m16 * (four * g2 * ((one + nu) * lrg + one) + (one + nu) * k1
                          - (one - nu) * g4 / rho2))
            mt = -(m16 * (four * g2 * ((one + nu) * lrg + nu) + (one + nu) * k1
                          + (one - nu) * g4 / rho2))
            qr = -(q * c * (c / r)) / two
        return [w, ph, mr, mt, qr]

    def annular(self, d: np.floating, nu: np.floating, edge: str,
            case: tuple[float, float, str, float, float]) -> list:
        """Return w, slope, Mr, Mt, Qr of an annular plate (stub of src/annular.rs)."""
        a, b, load, fv, r = case
        f = self.f
        a, b, fv, r = f(a), f(b), f(fv), f(r)
        one, two, four, pi = f(1), f(2), f(4), self.pi
        rho, be = r / a, b / a
        lg, lb = self.ln_ratio(r, a), self.ln_ratio(b, a)
        rho2, be2 = rho * rho, be * be
        om = (a - r) / a * ((a + r) / a)
        omb = (a - b) / a * ((a + b) / a)
        den = (one + nu) * be2 + (one - nu)
        if load == "uniform":
            if edge == "clamped":
                rhs1 = be2 * (four * (one + nu) * lb + (one - nu))
                c2 = -((rhs1 + (one + nu)) * be2) / den
                c1 = -one - c2
            else:
                c2 = (-(be2 * ((f(3) + nu) * omb + four * (one + nu) * be2 * lb))
                      / ((one - nu) * omb))
                c1 = (four * be2 - (f(3) + nu) + (one - nu) * c2) / (one + nu)
            kk = fv / d * a * a * a / f(16)
            m = fv * a * a / f(16)
            w = -(a * kk) * (om * (one + rho2) / four + be2 * om + two * be2 * rho2 * lg
                             + c1 * om / two - c2 * lg)
            ph = kk * (rho * rho2 - four * be2 * rho * lg + c1 * rho + c2 / rho)
            mr = -(m * ((f(3) + nu) * rho2 - four * be2 * ((one + nu) * lg + one) + (one + nu) * c1
                        - (one - nu) * c2 / rho2))
            mt = -(m * ((one + f(3) * nu) * rho2 - four * be2 * ((one + nu) * lg + nu)
                        + (one + nu) * c1 + (one - nu) * c2 / rho2))
            qr = -(fv * a / two) * ((r - b) / a * ((r + b) / a) / rho)
        else:
            if edge == "clamped":
                c2 = ((one + nu) * lb + one) * be2 / den
                c1 = -c2
            else:
                c2 = (one + nu) * lb * be2 / ((one - nu) * omb)
                c1 = (-one + (one - nu) * c2) / (one + nu)
            m = fv / (four * pi)
            kk = m * a / d
            w = -(a * kk) * (-(om / four) - rho2 * lg / two + c1 * om / two - c2 * lg)
            ph = kk * (rho * lg + c1 * rho + c2 / rho)
            mr = -(m * ((one + nu) * lg + one + (one + nu) * c1 - (one - nu) * c2 / rho2))
            mt = -(m * ((one + nu) * lg + nu + (one + nu) * c1 + (one - nu) * c2 / rho2))
            qr = -(fv / (two * pi)) / r
        return [w, ph, mr, mt, qr]

    # ---- rectangular plates ----------------------------------------------------------------

    def navier(self, kind: str, d: np.floating, nu: np.floating,
            case: tuple[list, float, list, list, int]) -> list:
        """Return the partial sums w, Mx, My, Mxy (stub of src/navier.rs)."""
        size, fv, extra, at, terms = case
        f = self.f
        a, b = f(size[0]), f(size[1])
        x, y = f(at[0]), f(at[1])
        ex = [f(v) for v in extra]
        fv = f(fv)
        pi, one = self.pi, f(1)
        pi2 = pi * pi
        acc = [f(0)] * 4
        c0 = f(16) * fv / pi2 if kind != "point" else f(4) * fv / a / b
        for m in range(1, terms + 1):
            mf = f(m)
            for n in range(1, terms + 1):
                if kind != "point" and (m % 2 == 0 or n % 2 == 0):
                    continue
                nf = f(n)
                if kind == "uniform":
                    cmn = c0 / (mf * nf)
                elif kind == "patch":
                    cmn = (c0 / (mf * nf) * np.sin(pi * (mf * ex[0] / a))
                           * np.sin(pi * (nf * ex[1] / b)) * np.sin(pi * (mf * ex[2] / (f(2) * a)))
                           * np.sin(pi * (nf * ex[3] / (f(2) * b))))
                else:
                    cmn = c0 * np.sin(pi * (mf * ex[0] / a)) * np.sin(pi * (nf * ex[1] / b))
                am, bn = mf / a, nf / b
                s2 = am * am + bn * bn
                g = cmn / (pi2 * (s2 * s2))
                sxy = np.sin(pi * (mf * x / a)) * np.sin(pi * (nf * y / b))
                cxy = np.cos(pi * (mf * x / a)) * np.cos(pi * (nf * y / b))
                acc[0] += g / pi2 / d * sxy
                acc[1] += g * (am * am + nu * (bn * bn)) * sxy
                acc[2] += g * (bn * bn + nu * (am * am)) * sxy
                acc[3] += -(g * (one - nu) * (am * bn) * cxy)
        return acc

    def levy(self, edge: str, d: np.floating, nu: np.floating,
            case: tuple[list, float, list, int]) -> list:
        """Return the partial sums w, Mx, My, Mxy (stub of src/levy.rs)."""
        size, q, at, terms = case
        f = self.f
        a, b = f(size[0]), f(size[1])
        x, y = f(at[0]), f(at[1])
        q = f(q)
        one, two, half, pi = f(1), f(2), f(0.5), self.pi
        acc = [f(0)] * 4
        sg = one if y >= 0 else -one
        for m in range(1, terms + 1, 2):
            mf = f(m)
            lam = pi * mf / a
            t = lam * b * half
            s = lam * abs(y)
            qm2 = f(4) * q / (mf * pi) / (lam * lam)
            wfac = qm2 / (d * (lam * lam))
            e = np.exp(-(t - s))
            fs = np.exp(-(two * s))
            gt = np.exp(-(two * t))
            em2s = np.expm1(-(two * s))
            em2t = np.expm1(-(two * t))
            ch = e * (one + fs) / (one + gt)
            sh = -(e * em2s) / (one + gt)
            if edge == "ss":
                th = -em2t / (one + gt)
                hh = (two + t * th) / two
                yh = one - hh * ch + s / two * sh
                y1 = -(hh * sh) + (sh + s * ch) / two
                y2 = s / two * sh - t * th / two * ch
            else:
                den = one - f(4) * t * gt / np.expm1(-(f(4) * t))
                cs = -(e * (one + fs)) / em2t
                ss = e * em2s / em2t
                yh = one - (ch + t * cs - s * sh) / den
                y1 = (s * ch - t * ss) / den
                y2 = (ch - t * cs + s * sh) / den
            sx, cx = np.sin(lam * x), np.cos(lam * x)
            acc[0] += wfac * yh * sx
            acc[1] += qm2 * (yh - nu * y2) * sx
            acc[2] += qm2 * (nu * yh - y2) * sx
            acc[3] += -((one - nu) * qm2 * sg * y1 * cx)
        return acc

    # ---- shells ----------------------------------------------------------------------------

    def membrane(self, kind: str, p: float, g: list) -> list:
        """Return the membrane resultants (stub of src/membrane.rs)."""
        f = self.f
        p = f(p)
        g = [f(v) for v in g]
        two = f(2)
        if kind == "sphere_pressure":
            return [p * g[0] / two, p * g[0] / two]
        if kind == "cylinder_pressure":
            return [p * g[0] / two, p * g[0]]
        if kind == "cone_pressure":
            c = np.cos(g[0])
            return [p * g[1] / c / two, p * g[1] / c]
        if kind == "ellipsoid_pressure":
            a, b, ph = g
            s = np.sin(ph)
            gg = np.hypot(a * s, b * np.cos(ph))
            r2 = a / gg * a
            return [p * r2 / two, p * r2 * (b * b - (a - b) * (a + b) * (s * s)) / (two * b * b)]
        a, r0, ph = g
        r = r0 + a * np.sin(ph)
        return [p * a * (r + r0) / (two * r), p * a / two]

    def dome(self, kind: str, gv: float, geo: list) -> list:
        """Return N_phi (N_s), N_theta (stub of src/dome.rs)."""
        f = self.f
        gv = f(gv)
        x, y = f(geo[0]), f(geo[1])
        one, two = f(1), f(2)
        if kind == "spherical_dome_weight":
            hc = np.cos(y * f(0.5))
            c = two * (hc * hc)
            return [-(gv * x) / c, gv * x * (one / c - np.cos(y))]
        if kind == "spherical_dome_snow":
            return [-(gv * x) / two, -(gv * x / two * np.cos(two * y))]
        c, sa = np.cos(x), np.sin(x)
        return [-(gv * y / c / two), -(gv * y * (sa * sa) / c)]

    def cylinder_edge(self, d: np.floating, nu: np.floating,
            case: tuple[np.floating, float, float, float, float]) -> list:
        """Return w, slope, Mx, Qx (stub of src/cylinder_edge.rs)."""
        h, rad, m0, q0, x = case
        f = self.f
        rad, m0, q0, x = f(rad), f(m0), f(q0), f(x)
        one, two = f(1), f(2)
        be = np.sqrt(np.sqrt(f(3) * ((one - nu) * (one + nu)))) / np.sqrt(rad * h)
        bx = be * x
        e = np.exp(-bx)
        f1, f2 = e * np.cos(bx), e * np.sin(bx)
        w = (be * m0 * (f2 - f1) - q0 * f1) / (two * be * be * be * d)
        sl = (two * be * m0 * f1 + q0 * (f1 + f2)) / (two * be * be * d)
        mx = m0 * (f1 + f2) + q0 / be * f2
        qx = q0 * (f1 - f2) - two * be * m0 * f2
        return [w, sl, mx, qx]
