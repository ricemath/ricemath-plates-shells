"""Generate the public function inventory and seam calculations at 50 digits.

Run python3 tools/oracle/gen_uncertainty_scope.py. No crate binary is called.
The methods below follow the formulas and branch conditions in src/.
"""

from __future__ import annotations

import pathlib
import re
from functools import partial
from typing import Any, TypeAlias

import formulas
import mpmath as mp

MPFloat: TypeAlias = Any

ROOT = pathlib.Path(__file__).resolve().parents[2]

# Public numerical helpers are inventoried but excluded from uncertain mechanics.
LIMITS = {
    "plate::new": ("e,h > 0; -1 < nu <= 0.5; computed D finite and > 0", "None"),
    "circular::circular_uniform": ("a > 0; q finite; 0 <= r <= a", "None; edge is discrete"),
    "circular_load::circular_point": ("a > 0; p finite; 0 < r <= a", "L: r/a=0.5; edge discrete"),
    "circular_load::circular_patch": (
        "a > 0; q finite; 0 < c <= a; 0 <= r <= a",
        "P: r=c; L: c/a=0.5, outer r/a=0.5 and r/c=2; edge discrete",
    ),
    "annular::annular_uniform": (
        "0 < b < a; q finite; b <= r <= a",
        "L: b/a=0.5 and r/a=0.5; edge discrete",
    ),
    "annular::annular_inner_load": (
        "0 < b < a; p finite; b <= r <= a",
        "L: b/a=0.5 and r/a=0.5; edge discrete",
    ),
    "membrane::sphere_pressure": ("radius > 0; p finite", "None"),
    "membrane::cylinder_pressure": ("radius > 0; p finite", "None"),
    "membrane::cone_pressure": ("r0 > 0; p finite; 0 <= alpha < pi/2", "None"),
    "membrane::ellipsoid_pressure": ("a,b > 0; p finite; 0 <= phi <= pi", "None"),
    "membrane::torus_pressure": ("a > 0; r0 > a; p,phi finite", "None"),
    "dome::spherical_dome_weight": ("radius > 0; g finite; 0 <= phi < pi", "None"),
    "dome::spherical_dome_snow": ("radius > 0; s finite; 0 <= phi <= pi/2", "None"),
    "dome::conical_roof_weight": ("g finite; 0 <= alpha < pi/2; s >= 0", "None"),
}


def functions() -> list[str]:
    """Read public declarations, including the sealed Float trait methods."""
    names = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        source = re.sub(r"//[^\n]*", "", path.read_text(encoding="utf-8"))
        names.extend(f"{path.stem}::{n}" for n in re.findall(r"\bpub fn (\w+)", source))
        if path.stem == "float":
            trait = source.split("pub trait Float:", 1)[1].split("\n}\n", 1)[0]
            names.extend(f"float::{n}" for n in re.findall(r"\bfn (\w+)", trait))
    return sorted(names)


def patch(r: MPFloat, *, outer: bool, edge: str) -> list[MPFloat]:
    """Evaluate either analytic patch branch with a=q=D=1, c=0.4, nu=0.3."""
    c, nu = mp.mpf("0.4"), mp.mpf("0.3")
    k = 4 * c**2 * mp.log(c) - c**4
    if edge == "ss":
        k = ((1 - nu) * c**4 + 4 * c**2 * ((1 + nu) * mp.log(c) - 1)) / (1 + nu)
    wg = -(-(c**4 + 2 * c**2) * mp.log(c) + (k / 2 - c**2) * (1 - c**2)) / 16
    if not outer:
        return [
            wg - (c**2 - r**2) * ((c**2 + r**2) / 4 + k / 2) / 16,
            r * (r**2 + k) / 16,
            -((3 + nu) * r**2 + (1 + nu) * k) / 16,
            -((1 + 3 * nu) * r**2 + (1 + nu) * k) / 16,
            -r / 2,
        ]
    return [
        -(
            -(c**4) * mp.log(r)
            - 2 * c**2 * mp.log(c)
            - 2 * c**2 * r**2 * mp.log(r / c)
            + (k / 2 - c**2) * (1 - r**2)
        )
        / 16,
        (c**4 / r + 4 * c**2 * r * mp.log(r / c) + k * r) / 16,
        -(4 * c**2 * ((1 + nu) * mp.log(r / c) + 1) + (1 + nu) * k - (1 - nu) * c**4 / r**2) / 16,
        -(4 * c**2 * ((1 + nu) * mp.log(r / c) + nu) + (1 + nu) * k + (1 - nu) * c**4 / r**2) / 16,
        -(c**2) / (2 * r),
    ]


def fmt(value: MPFloat) -> str:
    """Print twelve significant digits, retaining a bound for precision residue."""
    return "<1e-45" if abs(value) < mp.mpf("1e-45") else str(mp.nstr(value, 12))


def component_value(r: MPFloat, *, outer: bool, edge: str, index: int) -> MPFloat:
    """Select one explicit patch component for differentiation."""
    return patch(r, outer=outer, edge=edge)[index]


def log_near_one(x: MPFloat) -> MPFloat:
    """Evaluate the second exact logarithm formula."""
    return mp.log1p(x - 1)


def seam_rows() -> list[str]:
    """Calculate branch values and analytic one-sided slopes with mpmath.diff."""
    rows = []
    c = mp.mpf("0.4")
    for edge in ("clamped", "ss"):
        for i, component in enumerate(("w", "slope", "mr", "mt", "qr")):
            left = partial(component_value, outer=False, edge=edge, index=i)
            right = partial(component_value, outer=True, edge=edge, index=i)
            step = right(c) - left(c)
            dl, dr = mp.diff(left, c), mp.diff(right, c)
            sigma = mp.mpf("0.01") * max(abs(dl), abs(dr))
            assert abs(step) <= sigma / 100
            rows.append(
                f"| P {edge}, {component} | {fmt(step)} | {fmt(dl)} | {fmt(dr)} "
                f"| {fmt(sigma)} | corner |"
            )
    for point in (mp.mpf("0.5"), mp.mpf(2)):
        left = mp.log
        right = log_near_one
        rows.append(
            f"| L ratio={point} | {fmt(right(point) - left(point))} "
            f"| {fmt(mp.diff(left, point))} | {fmt(mp.diff(right, point))} "
            f"| {fmt(mp.mpf('0.01') / point)} | corner |"
        )
    return rows


def logarithm_output(x: MPFloat, *, kind: str, edge: str) -> list[MPFloat]:
    """Evaluate full records at inherited logarithm seams using the existing oracle."""
    one, nu = mp.mpf(1), mp.mpf("0.3")
    if kind == "point r/a":
        return formulas.circular_point(one, nu, edge, (one, one, x))[0]
    if kind.startswith("patch"):
        c, r = mp.mpf("0.2"), x
        if kind == "patch c/a":
            c, r = x, mp.mpf("0.75")
        elif kind == "patch r/c":
            c = mp.mpf("0.3")
        return formulas.circular_patch(one, nu, edge, (one, one, c, r))[0]
    b, r = (x, mp.mpf("0.75")) if kind.endswith("b/a") else (mp.mpf("0.2"), x)
    load = "uniform" if kind.startswith("uniform") else "inner"
    return formulas.annular(one, nu, edge, (one, b, load, one, r))[0]


def full_log_rows() -> list[str]:
    """Compute both one-sided derivatives of every affected output record."""
    rows = []
    for kind in (
        "point r/a",
        "patch c/a",
        "patch r/a",
        "patch r/c",
        "uniform b/a",
        "uniform r/a",
        "inner b/a",
        "inner r/a",
    ):
        x = mp.mpf("0.6") if kind == "patch r/c" else mp.mpf("0.5")
        for edge in ("clamped", "ss"):
            fun = partial(logarithm_output, kind=kind, edge=edge)
            left = [mp.diff(lambda v, i=i, fun=fun: fun(v)[i], x, direction=-1) for i in range(5)]
            right = [mp.diff(lambda v, i=i, fun=fun: fun(v)[i], x, direction=1) for i in range(5)]
            assert max(abs(a - b) for a, b in zip(left, right, strict=True)) < mp.mpf("1e-45")
            dl = ", ".join(fmt(v) for v in left)
            dr = ", ".join(fmt(v) for v in right)
            sigma = ", ".join(fmt(mp.mpf("0.01") * abs(v)) for v in left)
            rows.append(f"| {kind}, {edge} | 0 (all) | [{dl}] | [{dr}] | [{sigma}] | corner |")
    return rows


def main() -> None:
    """Write the page from its inventory, limits and calculated seam rows."""
    rows = []
    for name in functions():
        if name in LIMITS:
            limits, seams = LIMITS[name]
            rows.append(f"| `{name}` | In scope | {limits} | {seams} |")
        else:
            reason = "takes fixed arrays (geometry, loads or edge pairs)"
            if name.endswith(("_u", "_propagate")) or name.startswith("uncertain::"):
                reason = "uncertainty API, not a plain function"
            elif name.startswith("float::"):
                reason = "numeric helper; conversion, exact predicate or elementary operation"
            elif name.startswith("convergence::"):
                reason = "takes a callback and an integer work limit"
            elif name.endswith("_batch"):
                reason = "batch arrays; SIMD dispatch shares this API"
            elif name.endswith("batch_kernel"):
                reason = "helper returning a kernel name, no real result"
            rows.append(f"| `{name}` | Out: {reason} | See source signature | Not applicable |")
    introduction = """# Uncertainty scope

This page lists the existing Rust functions for the uncertainty work. Plain calls
keep their signatures and their result bits. No uncertainty API is added here.
A function is in scope when it accepts real scalars and returns a scalar or a
small record of numbers. A `Plate` counts as a small material record. Fixed
arrays in arguments are excluded, even when they describe just one point.
Integer work limits, callbacks, batches, SIMD entry points and helpers are out.
Public re-exports are aliases of the same functions, not additional functions.
The C declarations are pinned separately in the plain API data.

All real inputs must be finite. Each plate argument must come from `Plate::new`.
Arithmetic overflow and nonfinite results can return an error even inside these
mathematical domains. Extreme unit choices need separate range checks.
There are no table lookups or clamps in the in-scope implementations.
An invalid input returns an error; a domain endpoint does not define a two-sided
numeric seam. Discrete edge choices select different boundary-value problems
and have no real-valued slope across the choice.

| Public function (module::name) | Decision | Input limits | Interior seams |
|---|---|---|---|
"""
    explanation = f"""
## Steps and slopes

Generated by `tools/oracle/gen_uncertainty_scope.py` version 1, using mpmath
{mp.__version__} at **50 decimal digits**. Repeat from the repository root:

```sh
python3 tools/oracle/gen_uncertainty_scope.py
```

The table reports right minus left at the seam, and derivatives of the explicit
left and right formulas with respect to the crossing coordinate. Values printed
as `<1e-45` have magnitude below that bound; this is numerical residue, not a
claim of a positive step. Slopes have twelve significant digits here.

P is the patch boundary `r=c` in `src/circular_load.rs`. Example inputs are
`a=1`, `c=0.4`, `q=1`, `D=1`, `nu=0.3`; all five components are shown for both
edge conditions. The typical input `std_dev(r)=0.01` gives the output standard
deviation estimate `0.01 * max(abs(left slope), abs(right slope))` in the table.
This is a local illustrative scale, not a promised uncertainty for every caller.
The step is compared separately for each component with 1% of that estimate.
By the requested rule, a step at most 1% is called **corner**, including a smooth
join; a larger step is called **jump**. Thus the shear is a corner with different
slopes, and the other four components are smooth joins classified as corner.
The reported local slope is not a full uncertainty propagation model.

L is the stable logarithm branch in `src/float.rs`: `ln(x/y)` switches to
`ln_1p((x-y)/y)` for `0.5 <= x/y <= 2`. Its two exact formulas have identical
values and slopes; the table uses ratio `x/y` as coordinate, with a typical ratio
standard deviation of 0.01. This seam is inherited at every L location in the
inventory. Composition with the surrounding smooth formulas keeps the exact
step zero and both slopes equal (chain rule). For a scalar parameter z the
slope contributed by this logarithm is `(d(x/y)/dz)/(x/y)` on either side.
At the lower boundary the implementation changes from ln to ln_1p; at the upper
boundary the direction reverses, with the same derivative. Actual IEEE rounding
can differ by a few last bits; these 50-digit numbers concern the mathematical
formulas, while the plain-call tests separately pin the IEEE results.
Only reachable ratios appear in the inventory: radius ratios at most one cannot
cross two, and the exterior patch ratio `r/c` cannot cross one half.

| Seam and component | Step | Left slope | Right slope | Typical output std_dev | Classification |
|---|---|---|---|---|---|
"""
    full_log = """
## Full output slopes at inherited logarithm seams

The following vectors use `[w, slope, mr, mt, qr]`. They differentiate the full
existing oracle formulas, using mpmath at 50 digits, once from each direction.
The logarithm identity above establishes a zero mathematical value step for
all components. The two independently directed derivatives agree within 1e-45.
The coordinate is r for r/a or r/c, and c or b for c/a or b/a; a=1 throughout.
Other inputs: D=1, nu=0.3, unit pressure or unit total force. For point r/a,
r=0.5. For patch c/a, c=0.5 and r=0.75; for patch r/a, c=0.2 and r=0.5;
for patch r/c, c=0.3 and r=0.6. For annular b/a, b=0.5 and r=0.75;
for annular r/a, b=0.2 and r=0.5. Both outer edge choices are shown.
The typical coordinate standard deviation is 0.01 in each case. A zero local
slope has zero first-order output standard deviation; its exact zero step still
meets the rule, but second-order propagation may be needed.

| Seam and edge | Step | Left slopes | Right slopes | Typical output std_dev | Classification |
|---|---|---|---|---|---|
"""
    ending = """
## Domain edges and excluded functions

At `r=0` the central point solution is singular and rejects the point. As
`phi` approaches pi in dome weight, or `alpha` approaches pi/2 in the cone and
roof, force terms can diverge. Thin annuli (`b` approaching `a`) and `nu`
approaching -1 are ill-conditioned. These are domain limits, not internal seams;
an uncertainty distribution must not be assumed to remain within those limits.
The ellipsoid hoop-force zero is a smooth zero, not a branch. The snow dome has
no formula switch at its equator; that is its closed domain endpoint.

Excluded expansion functions still have branches: annular ring shear jumps at
`r=c`, including endpoint conventions; annular edge solvers change Taylor forms
at absolute log ratio 0.5 and dispatch legacy edge pairs; off-centre circular
loads select radial branches and Fourier modes; Levy functions use symmetric or
piecewise Green functions and pivoted systems. They remain excluded because of
array arguments. No seam classification for these APIs is implied by this page.
Callbacks choose their own formulas and cannot have a complete seam inventory.

## Technical notes

Limits and seams were read from `src/plate.rs`, `src/circular.rs`,
`src/circular_load.rs`, `src/annular.rs`, `src/membrane.rs`, `src/dome.rs` and
`src/float.rs`. The source inventory test compares every public Rust function
and every Float method with the decision table. Adding a function requires a
scope decision, but does not invalidate existing plain API pins.
This generated page is a planning and compatibility reference.
"""
    target = ROOT / "docs/uncertainty-scope.md"
    target.write_text(
        introduction
        + "\n".join(rows)
        + "\n"
        + explanation
        + "\n".join(seam_rows())
        + "\n"
        + full_log
        + "\n".join(full_log_rows())
        + "\n"
        + ending,
        encoding="utf-8",
    )
    print(f"uncertainty scope: {len(rows)} functions, 12 component and 16 full-record seam rows")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
