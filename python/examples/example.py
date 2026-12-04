#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Python calls that print the same lines as capi/examples/example.c."""

import sys

import ricemath_plates_shells as plates


def main() -> None:
    """Call circular, Navier, dome and membrane functions, then one failing call."""
    plate = plates.Plate(210e9, 0.01, 0.3)
    circular = plates.circular_uniform(plate, plates.Edge.Clamped, 0.5, 1e4, 0.0)
    sys.stdout.write(f"circular: w={circular.w:.15g} mr={circular.mr:.15g}\n")
    navier = plates.navier_uniform(plate, (1.0, 1.0), 1e4, (0.5, 0.5), 25)
    sys.stdout.write(f"navier: w={navier.w:.15g} mx={navier.mx:.15g}\n")
    dome = plates.spherical_dome_weight(2e3, 5.0, 0.5)
    sys.stdout.write(f"dome: meridian={dome.n_meridian:.15g} hoop={dome.n_hoop:.15g}\n")
    sphere = plates.sphere_pressure_f32(1e5, 2.0)
    sys.stdout.write(f"sphere_f32: meridian={sphere.n_meridian:.6g} hoop={sphere.n_hoop:.6g}\n")
    try:
        plates.sphere_pressure_f32(1e5, -2.0)
    except plates.InvalidInputError as error:
        sys.stdout.write(
            f"error: code={error.status} kind={error.kind} name={error.kind_name} "
            f"position={error.position} field={error.name} reason={error.reason}\n",
        )
        return
    sys.exit(1)


main()
