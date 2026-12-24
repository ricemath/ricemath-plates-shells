"""One-off: add a 'With uncertainty' line at the end of each function section of functions.md."""

import re
from pathlib import Path

PLAIN_ONLY = (
    "**With uncertainty:** This function takes plain numbers only. It takes arrays of numbers, "
    "a function you supply, or a count of terms, so it has no uncertain form."
)
STEP = (
    "A seam is a place where the formula changes. Its outputs are continuous there, so you get the "
    "result with the same warning. An output is unavailable only if its step across the seam is "
    "more than 1 percent of its `std_dev`."
)
CIRC = "The edge choice is not a number and has no `std_dev`."


def line(form: str, limits: str, seams: str) -> str:
    return (
        f"**With uncertainty:** The uncertain form is `{form}` in Rust. Python, R, Java, JavaScript, "
        "Ada and Fortran use the same name; Go adds `U`; C and COBOL add `_u`. Give one measured "
        "number (value, `std_dev`) for each number input, in the same order. A warning `near_limit` "
        f"names the input when the value plus or minus 2 standard deviations leaves {limits}. {seams}"
    )


NONE = "This function has no seam, so no output is unavailable."
TEXT = {
    "Plate::new": line(
        "Plate::new_u",
        "`e` > 0, `h` > 0 or -1 < `nu` <= 0.5",
        "The result is the rigidity with its `std_dev`. " + NONE,
    ),
    "circular_uniform": line(
        "circular_uniform_u",
        "`a` > 0, the plate inputs, or `r` from 0 to `a`",
        CIRC + " " + NONE,
    ),
    "circular_point": line(
        "circular_point_u",
        "`a` > 0, `r` from 0 (not included) to `a`, or the point `r` = `a` / 2",
        CIRC + " The seam at `r` = `a` / 2 is where the form of the logarithm changes. " + STEP,
    ),
    "circular_patch": line(
        "circular_patch_u",
        "`a` > 0, 0 < `c` <= `a`, `r` from 0 to `a`, or the seams `r` = `c`, `c` = `a` / 2, `r` = `a` / 2 and `r` = 2 `c`",
        CIRC + " " + STEP,
    ),
    "annular_uniform": line(
        "annular_uniform_u",
        "0 < `b` < `a`, `r` from `b` to `a`, or the seams `b` = `a` / 2 and `r` = `a` / 2",
        CIRC + " " + STEP,
    ),
    "annular_inner_load": line(
        "annular_inner_load_u",
        "0 < `b` < `a`, `r` from `b` to `a`, or the seams `b` = `a` / 2 and `r` = `a` / 2",
        CIRC + " " + STEP,
    ),
    "sphere_pressure": line("sphere_pressure_u", "`radius` > 0", NONE),
    "cylinder_pressure": line("cylinder_pressure_u", "`radius` > 0", NONE),
    "cone_pressure": line("cone_pressure_u", "`r0` > 0 or 0 <= `alpha` < pi/2", NONE),
    "ellipsoid_pressure": line(
        "ellipsoid_pressure_u", "`a` > 0, `b` > 0 or 0 <= `phi` <= pi", NONE
    ),
    "torus_pressure": line("torus_pressure_u", "`a` > 0 or `r0` > `a`", NONE),
    "spherical_dome_weight": line(
        "spherical_dome_weight_u", "`radius` > 0 or 0 <= `phi` < pi", NONE
    ),
    "spherical_dome_snow": line(
        "spherical_dome_snow_u", "`radius` > 0 or 0 <= `phi` <= pi/2", NONE
    ),
    "conical_roof_weight": line(
        "conical_roof_weight_u", "`s` >= 0 or 0 <= `alpha` < pi/2", NONE
    ),
}

path = Path("docs/pages/functions.md")
out = []
for block in re.split(r"(?m)^(?=### |## )", path.read_text(encoding="utf-8")):
    m = re.match(r"### `([^`]*)`", block)
    if m and "**With uncertainty:**" not in block:
        text = TEXT.get(m.group(1), PLAIN_ONLY)
        head, sep, tail = block.partition("\n---\n")
        block = head.rstrip("\n") + "\n\n" + text + "\n\n" + (sep + tail if sep else "")
    out.append(block)
path.write_text("".join(out), encoding="utf-8")
