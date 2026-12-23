# Copyright (c) 2026 Kevin J. Rice
"""One-time helper: add the uncertain-number guard to the 13 R functions in r/R/functions.R."""

import re
import sys
from pathlib import Path

ROUND = [
    "circular_uniform",
    "annular_uniform",
    "annular_inner_load",
    "circular_point",
    "circular_patch",
]
SHELL = [
    "spherical_dome_weight",
    "spherical_dome_snow",
    "conical_roof_weight",
    "sphere_pressure",
    "cylinder_pressure",
    "cone_pressure",
    "ellipsoid_pressure",
    "torus_pressure",
]


def main(path: str) -> None:
    """Insert the uncertain-number guard into each listed function of the R file at path."""
    text = Path(path).read_text(encoding="utf-8")
    for name in ROUND + SHELL:
        round_plate = name in ROUND
        found = re.search(
            rf"^{name} <- function\(([^)]*)\) (\{{?)(.*)$", text, re.MULTILINE
        )
        if found is None:
            continue
        args = [a.strip() for a in found.group(1).split(",")]
        inputs = [a for a in args if a not in ("plate", "edge")]
        listed = ", ".join(f"{a} = {a}" for a in inputs)
        edge, plate = ("edge", "plate") if round_plate else ("NULL", "NULL")
        call = f'rm_run_u("{name}", {edge}, {plate}, list({listed}))'
        guard = f"  if (rm_any_u({', '.join(args if round_plate else inputs)})) return({call})\n"
        if found.group(2):
            text = text.replace(
                found.group(0), found.group(0) + "\n" + guard.rstrip("\n"), 1
            )
        else:
            body = found.group(3)
            text = text.replace(
                found.group(0),
                f"{name} <- function({found.group(1)}) {{\n{guard}  {body}\n}}",
                1,
            )
    Path(path).write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1])
