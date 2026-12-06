"""Draw fresh oracle points that are not in tests/fixtures/ and write them to a tsv file.

Run with a python that has mpmath and numpy (venv: python3 -m venv target/sverif-venv).
Option --upstream-src PATH adds PATH to the import path of the upstream code (route X).
Route X here is the numpy float64 partial sum of tools/oracle (Navier functions only).
The oracle modules are imported, not changed. No reference value is typed here.
"""
from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")

gf = importlib.import_module("gen_fixtures")
fo = gf.fo
HP = math.pi / 2
NEAR = 1 - 2.0**-10  # near the upper range end, and not the 2^-20 of the fixtures


def mpl(v: list) -> list:
    """Return the values as mpmath numbers."""
    return [fo.mpf(a) for a in v]


def mat(w: gf.Writer, e: float, h: float, nu: float) -> tuple:
    """Return the material as (inputs, D, nu, mirror D, nu in the type)."""
    er, hr, nr = w.r(e), w.r(h), w.r(nu)
    d, _ = fo.plate(fo.mpf(er), fo.mpf(hr), fo.mpf(nr))
    return [er, hr, nr], d[0], fo.mpf(nr), w.m.plate(er, hr, nr), w.dtype(nr)


def points(w: gf.Writer) -> None:
    """Add the rows of every function: at least 3 fresh points each."""
    mats = [mat(w, 100e9, 0.01, 0.25), mat(w, 3.0, 0.5, 0.0), mat(w, 7e6, 0.2, 0.49)]
    for i, m in enumerate(mats):
        args = list(m[0])
        w.add_all(("plate", "-", f"f{i}"), args, fo.plate(*mpl(args)), [w.m.plate(*args)])
    for edge in gf.EDGES:
        n = 0
        for mt, d, nu, dm, nm in mats:
            for a0, q0, fr in [(2.5, 7e3, 0.15), (0.04, -90.0, 0.55), (7.0, 3.0, NEAR),
                               (1.1, 40.0, 1e-3)]:
                a = w.r(a0)
                args = [*mt, a, w.r(q0), w.r(fr * a)]
                res = fo.circular_uniform(d, nu, edge, tuple(mpl(args[3:])))
                w.add_all(("circular_uniform", edge, f"f{n}"), args, res,
                          w.m.circular_uniform(dm, nm, edge, tuple(args[3:])))
                args = [*mt, a, w.r(q0), w.r(fr * a + (1e-3 * a if fr < 0.01 else 0))]
                res = fo.circular_point(d, nu, edge, tuple(mpl(args[3:])))
                w.add_all(("circular_point", edge, f"f{n}"), args, res,
                          w.m.circular_point(dm, nm, edge, tuple(args[3:])))
                c = w.r(0.4 * a)  # r on each side of c, and r = c
                for rf in [fr if fr > 0.01 else 0.0, 0.4 * 0.95, 0.4, 0.4 * 1.05]:
                    args = [*mt, a, w.r(q0), c, w.r(rf * a)]
                    res = fo.circular_patch(d, nu, edge, tuple(mpl(args[3:])))
                    w.add_all(("circular_patch", edge, f"f{n}"), args, res,
                              w.m.circular_patch(dm, nm, edge, tuple(args[3:])))
                    n += 1
        for fname, load in [("annular_uniform", "uniform"), ("annular_inner_load", "inner")]:
            n = 0
            for mt, d, nu, dm, nm in mats:
                for a0, f0, bf, rf in [(2.5, 7e3, 0.05, 1.5), (0.04, -90.0, 0.5, 0.75),
                                       (7.0, 3.0, 0.97, NEAR), (1.1, 40.0, 0.3, 1.0)]:
                    a = w.r(a0)
                    b = w.r(bf * a)
                    r = w.r(max(b, rf * b if rf > 1 and rf != NEAR else rf * a))
                    args = [*mt, a, b, w.r(f0), min(max(r, b), a)]
                    res = fo.annular(d, nu, edge, (*mpl(args[3:5]), load, *mpl(args[5:])))
                    mv = w.m.annular(dm, nm, edge, (a, b, load, args[5], args[6]))
                    w.add_all((fname, edge, f"f{n}"), args, res, mv)
                    n += 1


def navier_levy(w: gf.Writer) -> None:
    """Add the rows of the Navier and Levy functions."""
    mt, d, nu, dm, nm = mat(w, 70e9, 0.05, 0.33)
    for kind, extras in [("uniform", [None]), ("patch", [(0.45, 0.4, 0.25, 0.15)]),
                         ("point", [(0.35, 0.55)])]:
        n = 0
        for sa, sb in [(2.5, 1.5), (1.0, 1.0)]:
            for ex in extras:
                for terms in [1, 4, 12, 30]:
                    for fx, fy in [(0.2, 0.45), (0.9, 0.7), (0.0, 0.6)]:
                        size = [w.r(sa), w.r(sb)]
                        at = [w.r(fx * size[0]), w.r(fy * size[1])]
                        exr = [] if ex is None else [w.r(e * s) for e, s in
                                                     zip(ex, [*size, *size], strict=False)]
                        f0 = w.r(2e3)
                        args = [*mt, *size, f0, *exr, *at, float(terms)]
                        case = (mpl(size), fo.mpf(f0), mpl(exr), mpl(at), terms)
                        res = fo.navier(kind, d, nu, case)
                        mv = w.m.navier(kind, dm, nm, (size, f0, exr, at, terms))
                        xv = gf.navier_x(kind, float(d), float(nu), (size, f0, exr, at, terms))
                        w.add_all((f"navier_{kind}", "-", f"f{n}"), args, res, mv, xv)
                        n += 1
    for fname, edge in [("levy_simply_supported", "ss"), ("levy_clamped", "clamped")]:
        n = 0
        for sa, sb in [(2.5, 1.5), (1.0, 4.0), (0.7, 0.9)]:
            for terms in [3, 11, 41, 401]:
                for fx, fy in [(0.4, 0.1), (0.8, -0.3), (0.5, 0.499)]:
                    size = [w.r(sa), w.r(sb)]
                    at = [w.r(fx * size[0]), w.r(fy * size[1])]
                    q0 = w.r(3e3)
                    args = [*mt, *size, q0, *at, float(terms)]
                    res = fo.levy(edge, d, nu, (mpl(size), fo.mpf(q0), mpl(at), terms))
                    mv = w.m.levy(edge, dm, nm, (size, q0, at, terms))
                    w.add_all((fname, "-", f"f{n}"), args, res, mv)
                    n += 1


def shells(w: gf.Writer) -> None:
    """Add the rows of the membrane, dome and cylinder functions."""
    root2 = math.sqrt(2)
    geos = {
        "sphere_pressure": [[0.7], [3e-2], [250.0]],
        "cylinder_pressure": [[0.7], [3e-2], [250.0]],
        "cone_pressure": [[0.05, 1.7], [1.0, 0.4], [1.57, 2.0]],
        "ellipsoid_pressure": [[a, 1.0, ph] for a in [2.2, 1.3, 0.6, root2 * 0.99, root2 * 1.01]
                               for ph in [0.2, 1.3, 3.0]],
        "torus_pressure": [[a, r0, ph] for a, r0 in [(1.0, 2.5), (0.5, 0.5005)]
                           for ph in [0.3, 1.7, 3.5, -0.6]],
    }
    for kind, gl in geos.items():
        for n, geo in enumerate(gl):
            gr = [w.r(v) for v in geo]
            args = [w.r(4e4), *gr]
            res = fo.membrane(kind, fo.mpf(args[0]), mpl(gr))
            w.add_all((kind, "-", f"f{n}"), args, res, w.m.membrane(kind, args[0], gr))
    dg = {
        "spherical_dome_weight": [[r, ph] for r in [4.0, 0.3] for ph in
                                  [0.2, 0.85, 0.95, 1.6, 3.0, 3.14]],
        "spherical_dome_snow": [[r, ph] for r in [4.0, 0.3] for ph in [0.1, 0.8, 1.5, HP]],
        "conical_roof_weight": [[al, s] for al in [0.05, 0.6, 1.55] for s in [0.5, 20.0]],
    }
    for kind, gl in dg.items():
        for n, geo in enumerate(gl):
            gr = [w.r(v) for v in geo]
            args = [w.r(1.7e3), *gr]
            res = fo.dome(kind, fo.mpf(args[0]), mpl(gr))
            w.add_all((kind, "-", f"f{n}"), args, res, w.m.dome(kind, args[0], gr))
    n = 0
    for mt, d, nu, dm, nm in [mat(w, 200e9, 0.01, 0.3), mat(w, 5.0, 0.2, 0.0)]:
        hm = fo.mpf(mt[1])
        rr = w.r(3.0)
        be = float(fo.cyl_beta(nu, fo.mpf(rr), hm))
        for m0, q0 in [(1.5, 0.5), (-0.7, 2.0)]:
            for bx in [0.2, 2.0, 10.0, 39.0]:
                args = [*mt, rr, w.r(m0), w.r(q0), w.r(bx / be)]
                rm, m0m, q0m, xm = mpl(args[3:])
                res = fo.cylinder_edge(d, nu, (hm, rm, m0m, q0m, xm))
                mv = w.m.cylinder_edge(dm, nm, (w.dtype(mt[1]), *args[3:]))
                w.add_all(("cylinder_edge", "-", f"f{n}"), args, res, mv)
                n += 1


def fixture_keys(name: str) -> set:
    """Return (function, method, args) of every row of a fixture file."""
    keys = set()
    for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
        f = line.split("\t")
        if not line.startswith("#") and len(f) == 10 and f[0] != "function":
            keys.add((f[0], f[1], tuple(float(v) for v in f[3].split(",") if v)))
    return keys


def main() -> None:
    """Write the tsv file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--date", default="2026-12-06")
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    opt = ap.parse_args()
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    lines = []
    kinds = [("f64", np.float64, "cases.tsv"), ("f32", np.float32, "cases_f32.tsv")]
    for tname, dtype, fix in kinds:
        w = gf.Writer(dtype)
        points(w)
        navier_levy(w)
        shells(w)
        known = fixture_keys(fix)
        for row in w.rows:
            key = (row[0], row[1], tuple(float(v) for v in row[3].split(",") if v))
            if key in known:
                continue
            o = f"{float(row[6]):.17g}"
            cells = [tname, row[0], row[1], row[3], row[4], o, row[7], row[8], row[9]]
            lines.append("\t".join(cells))
    head = (f"# generator: tools/sverif/fresh_points.py {opt.date} mpmath {mp.__version__} "
            f"upstream numpy {np.__version__} (route X, Navier only)")
    cols = "type\tfunction\tmethod\targs\tindex\to\tscale\tk\tx"
    pathlib.Path(opt.out).write_text("\n".join([head, cols, *lines]) + "\n")
    print(f"{len(lines)} rows")


main()
