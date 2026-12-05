"""Write tests/fixtures/cases.tsv, cases_f32.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy):
    nice -n 10 python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]
EDGES = ("ss", "clamped")
MATS = [(210e9, 0.02, 0.3), (12.0, 1.0, 0.0), (5e6, 0.3, 0.49)]
NAN = math.nan


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


class Writer:
    """Collects the rows of one file and the measurements of its header."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.m = mi.Mirror(dtype)
        self.eps = float(np.finfo(dtype).eps)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.os_diff = 0.0
        self.os_rows = 0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def f64(self) -> bool:
        """Return True for the float64 file."""
        return self.dtype is np.float64

    def note_s(self, o: list, s: list | None, scales: list, agree: float) -> None:
        """Compare route O with route S; stop when they differ by more than agree * scale."""
        if s is None:
            return
        for ov, sv, sc in zip(o, s, scales, strict=True):
            d = float(abs(ov - sv)) / float(sc)
            self.os_diff = max(self.os_diff, d)
            self.os_rows += 1
            if d > agree:
                msg = f"routes O and S differ: {ov} {sv} (relative {d:.3e})"
                raise ValueError(msg)

    def add(self, key: tuple, args: list[float], case: tuple[mp.mpf, mp.mpf, float],
            x: float | None = None) -> None:
        """Add one value row: key = (function, method, case, index)."""
        o, scale, mirror = case
        function, method, case, index = key
        of = float(o)
        if not math.isfinite(of):
            msg = f"oracle not finite: {key}"
            raise ValueError(msg)
        scale = float(scale)
        if not scale > 0 or not math.isfinite(scale):
            msg = f"scale not positive: {key}"
            raise ValueError(msg)
        err = abs(float(mirror) - of) / (self.eps * scale)
        if not math.isfinite(err):
            msg = f"mirror not finite: {key} {mirror}"
            raise ValueError(msg)
        tag = f"{function} {method}"
        self.worst[tag] = max(self.worst.get(tag, 0.0), err)
        k = max(16.0, pow2ceil(4 * err)) if err > 0 else 16.0
        xs = "-"
        if x is not None and math.isfinite(x):
            if abs(x - of) <= 1e-6 * (scale + abs(of)):
                xs = text(x)
            else:
                self.x_dropped += 1
        self.rows.append([function, method, case, ",".join(text(a) for a in args), str(index),
                          "-", text(of), text(scale), text(k), xs])

    def add_all(self, key: tuple, args: list[float], res: tuple, mirror: list,
                x: list | None = None) -> None:
        """Add the rows of every component of one result."""
        function, method, case = key
        vals, scs = res
        for j, (v, sc) in enumerate(zip(vals, scs, strict=True)):
            self.add((function, method, case, j), args, (v, sc, mirror[j]),
                     None if x is None else float(x[j]))

    def error_row(self, key: tuple, args: list[float], error: str) -> None:
        """Add one error row: key = (function, method, case)."""
        function, method, case = key
        self.rows.append([function, method, case, ",".join(text(a) for a in args), "0", error,
                          "nan", "nan", "nan", "-"])


def mats(w: Writer) -> list[tuple]:
    """Return the materials rounded to the type, with D and nu in mpmath and in the type."""
    out = []
    for e, h, nu in MATS:
        er, hr, nr = w.r(e), w.r(h), w.r(nu)
        d, _ = fo.plate(fo.mpf(er), fo.mpf(hr), fo.mpf(nr))
        out.append(([er, hr, nr], d[0], fo.mpf(nr), w.m.plate(er, hr, nr), w.dtype(nr)))
    return out


def mpl(v: list[float]) -> list[mp.mpf]:
    """Return the values as mpmath numbers."""
    return [fo.mpf(a) for a in v]


# ---- plate ---------------------------------------------------------------------------------


def gen_plate(w: Writer) -> None:
    """Rows of Plate::new."""
    cases = [*MATS, (70e9, 0.002, 0.33), (1e5, 1e-3, -0.5), (210e9, 0.05, 0.5), (1.0, 1.0, -0.99)]
    for i, raw in enumerate(cases):
        args = [w.r(v) for v in raw]
        res = fo.plate(*mpl(args))
        w.add_all(("plate", "-", f"p{i}"), args, res, [w.m.plate(*args)])
    for args, name in [([0.0, 1.0, 0.3], "e"), ([1.0, -1.0, 0.3], "h"), ([1.0, 1.0, 0.6], "nu"),
                       ([1.0, 1.0, -1.0], "nu"), ([NAN, 1.0, 0.3], "e"), ([1.0, 1.0, NAN], "nu")]:
        w.error_row(("plate", "-", f"bad_{name}"), args, f"InvalidInput:{name}")


# ---- circular plates -----------------------------------------------------------------------


def gen_circular_uniform(w: Writer) -> None:
    """Rows of circular_uniform (methods ss and clamped)."""
    for edge in EDGES:
        n = 0
        for mat, d, nu, dm, nm in mats(w):
            for a0, q0 in [(1.5, 1e4), (1e-3, -250.0), (40.0, 1.0)]:
                for fr in [0.0, 0.3, 0.7, 1 - 2.0**-20, 1.0]:
                    args = [*mat, w.r(a0), w.r(q0), w.r(fr * w.r(a0))]
                    a, q, r = mpl(args[3:])
                    res = fo.circular_uniform(d, nu, edge, (a, q, r))
                    if r > 0:
                        w.note_s(res[0], fo.circular_s(d, nu, edge, (a, "uniform", q, None, r)),
                                 res[1], 1e-30)
                    mv = w.m.circular_uniform(dm, nm, edge, args[3:])
                    w.add_all(("circular_uniform", edge, f"u{n}"), args, res, mv)
                    n += 1
        base = [*MATS[0], 1.5, 1e4]
        for args, name in [([0.0, 0.02, 0.3, 1.5, 1e4, 0.1], "e"),
                           ([*base[:3], 0.0, 1e4, 0.0], "a"),
                           ([*base, -0.1], "r"), ([*base, 1.6], "r"),
                           ([*base[:4], NAN, 0.1], "q")]:
            w.error_row(("circular_uniform", edge, f"bad_{name}"), args, f"InvalidInput:{name}")


def gen_circular_load(w: Writer) -> None:
    """Rows of circular_point and circular_patch (methods ss and clamped)."""
    gen_circular_point(w)
    gen_circular_patch(w)


def gen_circular_point(w: Writer) -> None:
    """Rows of circular_point (methods ss and clamped)."""
    for edge in EDGES:
        n = 0
        for mat, d, nu, dm, nm in mats(w):
            for a0, p0 in [(1.5, 1e4), (1e-3, -250.0)]:
                for fr in [1e-6, 0.3, 0.7, 1 - 2.0**-20, 1.0]:
                    args = [*mat, w.r(a0), w.r(p0), w.r(fr * w.r(a0))]
                    a, p, r = mpl(args[3:])
                    res = fo.circular_point(d, nu, edge, (a, p, r))
                    w.note_s(res[0], fo.circular_s(d, nu, edge, (a, "point", p, None, r)), res[1],
                             1e-30)
                    w.add_all(("circular_point", edge, f"c{n}"), args, res,
                              w.m.circular_point(dm, nm, edge, args[3:]))
                    n += 1
        base = [*MATS[0], 1.5, 1e4]
        for args, name in [([*base, 0.0], "r"), ([*base, 1.6], "r"), ([*base[:3], -1.0, 1e4, 0.5],
                                                                     "a"), ([*base[:4], NAN, 0.5],
                                                                            "p")]:
            w.error_row(("circular_point", edge, f"bad_{name}"), args, f"InvalidInput:{name}")


def gen_circular_patch(w: Writer) -> None:
    """Rows of circular_patch (methods ss and clamped)."""
    for edge in EDGES:
        n = 0
        for mat, d, nu, dm, nm in mats(w):
            for a0, q0 in [(1.5, 1e4), (1e-3, -250.0)]:
                for cf in [0.1, 0.5, 1.0]:
                    for fr in [0.0, 0.05, 0.5, 0.7, 1 - 2.0**-20, 1.0]:
                        ar = w.r(a0)
                        args = [*mat, ar, w.r(q0), w.r(cf * ar), w.r(fr * ar)]
                        a, q, c, r = mpl(args[3:])
                        res = fo.circular_patch(d, nu, edge, (a, q, c, r))
                        if r > 0:
                            w.note_s(res[0], fo.circular_s(d, nu, edge, (a, "patch", q, c, r)),
                                     res[1], 1e-30)
                        w.add_all(("circular_patch", edge, f"c{n}"), args, res,
                                  w.m.circular_patch(dm, nm, edge, args[3:]))
                        n += 1
        base = [*MATS[0], 1.5, 1e4]
        for args, name in [([*base, 0.0, 0.5], "c"), ([*base, 1.6, 0.5], "c"),
                           ([*base, 0.5, 1.6], "r"), ([*base, 0.5, -0.1], "r")]:
            w.error_row(("circular_patch", edge, f"bad_{name}"), args, f"InvalidInput:{name}")


def gen_annular(w: Writer) -> None:
    """Rows of annular_uniform and annular_inner_load (methods ss and clamped)."""
    for fname, load in [("annular_uniform", "uniform"), ("annular_inner_load", "inner")]:
        for edge in EDGES:
            n = 0
            for mat, d, nu, dm, nm in mats(w):
                for a0, f0 in [(1.5, 1e4), (2e-3, -250.0)]:
                    for bf in [0.01, 0.25, 0.9, 0.99]:
                        ar = w.r(a0)
                        br = w.r(bf * ar)
                        for rr in [br, w.r(0.5 * (br + ar)), w.r((1 - 2.0**-20) * ar), ar]:
                            args = [*mat, ar, br, w.r(f0), rr]
                            a, b, fv, r = mpl(args[3:])
                            res = fo.annular(d, nu, edge, (a, b, load, fv, r))
                            w.note_s(res[0], fo.annular_s(d, nu, edge, (a, b, load, fv, r)), res[1],
                                     1e-28)
                            w.add_all((fname, edge, f"a{n}"), args, res,
                                      w.m.annular(dm, nm, edge, (ar, br, load, args[5], rr)))
                            n += 1
            base = [*MATS[0], 1.5]
            for args, name in [([*base, 1.5, 1e4, 1.5], "b"), ([*base, 0.0, 1e4, 1.0], "b"),
                               ([*base, 0.5, 1e4, 0.4], "r"), ([*base, 0.5, NAN, 1.0],
                                                               "q" if load == "uniform" else "p")]:
                w.error_row((fname, edge, f"bad_{name}"), args, f"InvalidInput:{name}")


# ---- rectangular plates --------------------------------------------------------------------


def navier_x(kind: str, d: float, nu: float, case: tuple[list, float, list, list, int]) -> list:
    """Return route X of a Navier row: the partial sum in numpy float64 (vectorized)."""
    size, fv, extra, at, terms = case
    a, b = size
    m = np.arange(1, terms + 1, dtype=np.float64)[:, None]
    n = np.arange(1, terms + 1, dtype=np.float64)[None, :]
    if kind == "point":
        cmn = 4 * fv / (a * b) * np.sin(np.pi * m * extra[0] / a) * np.sin(np.pi * n * extra[1] / b)
    else:
        odd = ((m % 2) * (n % 2)).astype(np.float64)
        cmn = 16 * fv / (np.pi**2 * m * n) * odd
        if kind == "patch":
            cmn = (cmn * np.sin(np.pi * m * extra[0] / a) * np.sin(np.pi * n * extra[1] / b)
                   * np.sin(np.pi * m * extra[2] / (2 * a))
                   * np.sin(np.pi * n * extra[3] / (2 * b)))
    am, bn = m / a, n / b
    g = cmn / (np.pi**2 * (am**2 + bn**2) ** 2)
    sxy = np.sin(np.pi * m * at[0] / a) * np.sin(np.pi * n * at[1] / b)
    cxy = np.cos(np.pi * m * at[0] / a) * np.cos(np.pi * n * at[1] / b)
    return [float(np.sum(g / (np.pi**2 * d) * sxy)), float(np.sum(g * (am**2 + nu * bn**2) * sxy)),
            float(np.sum(g * (bn**2 + nu * am**2) * sxy)),
            float(np.sum(-g * (1 - nu) * am * bn * cxy))]


def gen_navier(w: Writer) -> None:
    """Rows of navier_uniform, navier_patch, navier_point."""
    loads = {"uniform": [None], "patch": [(0.5, 0.5, 0.2, 0.3), (0.3, 0.7, 0.1, 0.1)],
             "point": [(0.5, 0.5), (0.25, 0.6)]}
    mat = mats(w)[0]
    mat2 = mats(w)[1]
    for kind, extras in loads.items():
        fname = f"navier_{kind}"
        n = 0
        for (sa, sb), (mt, d, nu, dm, nm) in [((2.0, 3.0), mat), ((1.0, 1.0), mat2)]:
            for ex in extras:
                for terms in [1, 6, 25]:
                    for fx, fy in [(0.3, 1 / 3), (0.5, 0.5), (0.0, 0.4), (0.999, 0.5)]:
                        size = [w.r(sa), w.r(sb)]
                        at = [w.r(fx * size[0]), w.r(fy * size[1])]
                        exr = [] if ex is None else [w.r(e * s) for e, s in
                                                     zip(ex, [*size, *size], strict=False)]
                        f0 = w.r(1e4 if kind != "point" else 5e3)
                        args = [*mt, *size, f0, *exr, *at, float(terms)]
                        res = fo.navier(kind, d, nu, (mpl(size), fo.mpf(f0), mpl(exr), mpl(at),
                                        terms))
                        if w.f64():
                            w.note_s(res[0], fo.navier_s(kind, d, nu, (mpl(size), fo.mpf(f0),
                                                         mpl(exr), mpl(at), terms)), res[1], 1e-45)
                        mv = w.m.navier(kind, dm, nm, (size, f0, exr, at, terms))
                        xv = navier_x(kind, float(d), float(nu), (size, f0, exr, at, terms))
                        w.add_all((fname, "-", f"n{n}"), args, res, mv, xv)
                        n += 1
        base = [*MATS[0], 2.0, 3.0, 1e4]
        exb = [] if kind == "uniform" else ([1.0, 1.5, 0.4, 0.4] if kind == "patch" else [1.0, 1.5])
        errs = [([*base[:3], 0.0, 3.0, 1e4, *exb, 1.0, 1.0, 5.0], "size"),
                ([*base, *exb, 2.5, 1.0, 5.0], "at"), ([*base, *exb, 1.0, 1.0, 0.0], "terms"),
                ([*base[:5], NAN, *exb, 1.0, 1.0, 5.0], "q" if kind != "point" else "p")]
        if kind == "patch":
            errs.append(([*base, 1.9, 1.5, 0.4, 0.4, 1.0, 1.0, 5.0], "patch"))
        if kind == "point":
            errs.append(([*base, 2.5, 1.5, 1.0, 1.0, 5.0], "load"))
        for args, name in errs:
            w.error_row((fname, "-", f"bad_{name}"), args, f"InvalidInput:{name}")


def gen_levy(w: Writer) -> None:
    """Rows of levy_simply_supported and levy_clamped."""
    for fname, edge in [("levy_simply_supported", "ss"), ("levy_clamped", "clamped")]:
        n = 0
        for (sa, sb), (mt, d, nu, dm, nm) in [((2.0, 3.0), mats(w)[0]), ((1.0, 4.0), mats(w)[1]),
                                              ((3.0, 0.5), mats(w)[2])]:
            for terms in [1, 7, 41, 401]:
                for fx, fy in [(0.5, 0.0), (0.3, 0.15), (0.7, -0.45), (0.5, 0.5), (0.1, 0.4999)]:
                    size = [w.r(sa), w.r(sb)]
                    at = [w.r(fx * size[0]), w.r(fy * size[1])]
                    q0 = w.r(1e4)
                    args = [*mt, *size, q0, *at, float(terms)]
                    res = fo.levy(edge, d, nu, (mpl(size), fo.mpf(q0), mpl(at), terms))
                    if w.f64() and terms <= 41:
                        s, _ = fo.levy(edge, d, nu, (mpl(size), fo.mpf(q0), mpl(at), terms), "S")
                        w.note_s(res[0], s, res[1], 1e-30)
                    mv = w.m.levy(edge, dm, nm, (size, q0, at, terms))
                    w.add_all((fname, "-", f"l{n}"), args, res, mv)
                    n += 1
        base = [*MATS[0], 2.0, 3.0, 1e4]
        for args, name in [([*MATS[0], 2.0, -3.0, 1e4, 1.0, 0.0, 5.0], "size"),
                           ([*base, 1.0, 1.6, 5.0], "at"), ([*base, 1.0, 0.0, 0.0], "terms"),
                           ([*MATS[0], 2.0, 3.0, NAN, 1.0, 0.0, 5.0], "q")]:
            w.error_row((fname, "-", f"bad_{name}"), args, f"InvalidInput:{name}")


# ---- shells --------------------------------------------------------------------------------


def gen_membrane(w: Writer) -> None:
    """Rows of the five membrane functions under internal pressure."""
    hp = math.pi / 2
    cases = {
        "sphere_pressure": [[1.5], [1e-3], [1e4]],
        "cylinder_pressure": [[1.5], [1e-3], [1e4]],
        "cone_pressure": [[0.0, 2.0], [0.3, 2.0], [1.5, 0.01], [1.5707, 3.0]],
        "ellipsoid_pressure": [[a, b, ph] for a, b in [(2.0, 1.0), (1.0, 1.0), (1.0, 2.0),
                                                       (1.41421356, 1.0)]
                               for ph in [0.0, 0.4, math.pi / 4, 1.2, hp, 2.5]],
        "torus_pressure": [[a, r0, ph] for a, r0 in [(1.0, 3.0), (0.5, 0.501)]
                           for ph in [0.0, 1.0, hp, 4.0, -1.3]],
    }
    names = {"sphere_pressure": ["radius"], "cylinder_pressure": ["radius"],
             "cone_pressure": ["alpha", "r0"], "ellipsoid_pressure": ["a", "b", "phi"],
             "torus_pressure": ["a", "r0", "phi"]}
    for kind, geos in cases.items():
        n = 0
        for p0 in [2e5, -1.0]:
            for geo in geos:
                gr = [w.r(v) for v in geo]
                args = [w.r(p0), *gr]
                res = fo.membrane(kind, fo.mpf(args[0]), mpl(gr))
                angle = gr[0] if kind == "cone_pressure" else gr[-1]
                if w.f64() and math.sin(angle) != 0:
                    w.note_s(res[0], fo.membrane_s(kind, fo.mpf(args[0]), mpl(gr)), res[1], 1e-30)
                w.add_all((kind, "-", f"m{n}"), args, res, w.m.membrane(kind, args[0], gr))
                n += 1
        good = [2e5, *geos[1]]
        w.error_row((kind, "-", "bad_p"), [NAN, *geos[1]], "InvalidInput:p")
        for i, name in enumerate(names[kind]):
            bad = list(good)
            bad[1 + i] = NAN
            w.error_row((kind, "-", f"bad_{name}"), bad, f"InvalidInput:{name}")
    w.error_row(("sphere_pressure", "-", "zero_radius"), [1.0, 0.0], "InvalidInput:radius")
    w.error_row(("cone_pressure", "-", "flat"), [1.0, hp, 1.0], "InvalidInput:alpha")
    w.error_row(("torus_pressure", "-", "r0_small"), [1.0, 1.0, 0.5, 0.0], "InvalidInput:r0")


def gen_dome(w: Writer) -> None:
    """Rows of spherical_dome_weight, spherical_dome_snow, conical_roof_weight."""
    cases = {
        "spherical_dome_weight": [[r, ph] for r in [5.0, 1e-2]
                                  for ph in [0.0, 0.5, 0.9046, math.pi / 2, 2.5, 3.1415]],
        "spherical_dome_snow": [[r, ph] for r in [5.0, 1e-2]
                                for ph in [0.0, 0.3, math.pi / 4, 1.2, math.pi / 2]],
        "conical_roof_weight": [[al, s] for al in [0.0, 0.1, 0.785, 1.5] for s in [0.0, 1.0, 1e3]],
    }
    names = {"spherical_dome_weight": ["radius", "phi"], "spherical_dome_snow": ["radius", "phi"],
             "conical_roof_weight": ["alpha", "s"]}
    for kind, geos in cases.items():
        n = 0
        for g0 in [3.5e3, -2.0]:
            for geo in geos:
                gr = [w.r(v) for v in geo]
                args = [w.r(g0), *gr]
                res = fo.dome(kind, fo.mpf(args[0]), mpl(gr))
                if w.f64() and gr[1] > 0 and gr[0] > 0:
                    w.note_s(res[0], fo.dome_s(kind, fo.mpf(args[0]), mpl(gr)), res[1], 1e-30)
                w.add_all((kind, "-", f"d{n}"), args, res, w.m.dome(kind, args[0], gr))
                n += 1
        w.error_row((kind, "-", "bad_load"), [NAN, *geos[1]],
                    "InvalidInput:" + ("s" if kind == "spherical_dome_snow" else "g"))
        for i, name in enumerate(names[kind]):
            bad = [1.0, *geos[1]]
            bad[1 + i] = -1.0
            w.error_row((kind, "-", f"bad_{name}"), bad, f"InvalidInput:{name}")
    w.error_row(("spherical_dome_weight", "-", "phi_pi"), [1.0, 5.0, math.pi], "InvalidInput:phi")
    w.error_row(("spherical_dome_snow", "-", "phi_big"), [1.0, 5.0, 1.6], "InvalidInput:phi")
    w.error_row(("conical_roof_weight", "-", "alpha_big"), [1.0, 1.5708, 1.0],
                "InvalidInput:alpha")


def gen_cylinder(w: Writer) -> None:
    """Rows of cylinder_edge."""
    n = 0
    for mt, d, nu, dm, nm in mats(w):
        hm = fo.mpf(mt[1])
        for rad in [1.0, 100.0]:
            rr = w.r(rad)
            be = float(fo.cyl_beta(nu, fo.mpf(rr), hm))
            for m0, q0 in [(1.0, 0.0), (0.0, 1.0), (2.5, -3.0)]:
                for bx in [0.0, 0.1, 1.0, math.pi / 4, 5.0, 40.0]:
                    args = [*mt, rr, w.r(m0), w.r(q0), w.r(bx / be)]
                    rm, m0m, q0m, xm = mpl(args[3:])
                    res = fo.cylinder_edge(d, nu, (hm, rm, m0m, q0m, xm))
                    if w.f64():
                        w.note_s(res[0], fo.cylinder_edge_s(d, nu, (hm, rm, m0m, q0m, xm)), res[1],
                                 1e-30)
                    mv = w.m.cylinder_edge(dm, nm, (w.dtype(mt[1]), *args[3:]))
                    w.add_all(("cylinder_edge", "-", f"e{n}"), args, res, mv)
                    n += 1
    base = [*MATS[0]]
    for args, name in [([*base, 0.0, 1.0, 0.0, 0.1], "radius"), ([*base, 1.0, 1.0, 0.0, -0.1], "x"),
                       ([*base, 1.0, NAN, 0.0, 0.1], "m0"), ([*base, 1.0, 1.0, math.inf, 0.1],
                                                             "q0")]:
        w.error_row(("cylinder_edge", "-", f"bad_{name}"), args, f"InvalidInput:{name}")


# ---- files ---------------------------------------------------------------------------------


def write_file(w: Writer, path: pathlib.Path, date: str) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.f64() else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(w.worst.items()))
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        (f"# file: {name} values of every function of the plan; {len(w.rows)} rows; inputs "
         f"rounded to {name}"),
        ("# columns: function method case args index error o scale k x. method: '-', or ss / "
         "clamped (the outer edge). args: the comma list of the inputs of the row (see the test "
         "closure of the function); the first three are e, h, nu of the Plate where the "
         "function takes a Plate. index: the component of the result."),
        (f"# error: '-' or the Error variant (InvalidInput:<name>). o: route O, mpmath "
         f"{mp.__version__} at {fo.DPS} digits, as the nearest float64."),
        ("# scale: the sum of the absolute values of the terms of the stated form (the "
         "condition of the sum), or the stated magnitude of the function where that sum is 0."),
        ("# check: |y - o| <= k * eps * scale (eps of the type). k: the smallest power of two "
         ">= 4 * (error of the float mirror tools/oracle/mirror.py in units of eps * scale), at "
         "least 16."),
        ("# x (route X): numpy float64 of the Navier partial sum (vectorized); check "
         "|y - x| <= k * eps * scale + |x - o|; '-': none or dropped (|x - o| > 1e-6 of "
         "scale + |o|)"),
        (f"# largest difference of routes O and S (units of scale): {w.os_diff:.2e} over "
         f"{w.os_rows} values"),
        f"# largest error of the float mirror per function and method (eps * scale): {worst}",
        f"# x values dropped: {w.x_dropped}",
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Run the generator."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    warnings.simplefilter("ignore", RuntimeWarning)
    FIX.mkdir(parents=True, exist_ok=True)
    files = []
    for dtype, fname in [(np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")]:
        w = Writer(dtype)
        for part in (gen_plate, gen_circular_uniform, gen_circular_load, gen_annular, gen_navier,
                     gen_levy, gen_membrane, gen_dome, gen_cylinder):
            part(w)
        path = FIX / fname
        write_file(w, path, args.date)
        files.append((path, len(w.rows)))
        print(f"{fname}: {len(w.rows)} rows; O-S {w.os_diff:.2e} over {w.os_rows}; "
              f"x dropped {w.x_dropped}")
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    for path, rows in files:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest}  {rows}  {path.relative_to(ROOT)}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
