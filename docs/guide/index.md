# Choose a thin plate or shell calculation

Find Rust functions for thin plate deflection in m, bending moments in N m/m, shear and shell membrane forces in N/m. These guides cover linear elastic, isotropic plates and shells with small deflections. Use one consistent unit system; angles are in radians.

## Compute plate deflection and moments

- [Compute circular plate deflection and moments](circular-plate-deflection-and-moments.md): Use Kirchhoff plate theory for uniform pressure, a central point force or a central disk load, with a simply supported or clamped outer edge.
- [Compute annular plate deflection and moments](annular-plate-deflection-and-moments.md): Compute a plate with a hole under uniform pressure or a total inner-edge force, with a free inner edge.
- [Compute rectangular plate deflection with Navier and Levy series](rectangular-plate-navier-and-levy-series.md): Choose a Navier double sine series or Levy single series partial sum for the supported load and edge conditions.

## Compute shell membrane forces and edge bending

- [Compute shell membrane forces under internal pressure](shell-membrane-forces-under-pressure.md): Find meridional and hoop forces in a sphere, closed cylinder, cone, ellipsoid or torus.
- [Compute dome and conical roof forces under weight and snow](dome-and-conical-roof-forces-under-weight-and-snow.md): Distinguish dead load per shell area from snow per horizontal projected area.
- [Compute long-cylinder edge bending](long-cylinder-edge-bending.md): Find radial deflection, slope, axial moment and shear caused by an axisymmetric edge moment and shear.

## Use numbers with an uncertainty

- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Optional. Give an input with its standard deviation and get the result with its standard deviation. The plain calls do not change.

## Which function do I need?

| Question or common search words | Public function | Guide |
|---|---|---|
| Round plate, circular diaphragm, uniform pressure, centre deflection | `circular_uniform` | [Circular plate](circular-plate-deflection-and-moments.md) |
| Central concentrated force, point load on a circular plate | `circular_point` | [Circular plate](circular-plate-deflection-and-moments.md) |
| Central disk pressure, circular patch load | `circular_patch` | [Circular plate](circular-plate-deflection-and-moments.md) |
| Plate with a hole, annulus, ring plate under uniform pressure | `annular_uniform` | [Annular plate](annular-plate-deflection-and-moments.md) |
| Force along the hole rim, inner-edge line load | `annular_inner_load` | [Annular plate](annular-plate-deflection-and-moments.md) |
| Simply supported rectangle, square plate, Navier solution under uniform pressure | `navier_uniform` | [Rectangular plate](rectangular-plate-navier-and-levy-series.md) |
| Rectangular pressure patch on a simply supported plate | `navier_patch` | [Rectangular plate](rectangular-plate-navier-and-levy-series.md) |
| Concentrated force at a point on a simply supported rectangle | `navier_point` | [Rectangular plate](rectangular-plate-navier-and-levy-series.md) |
| Levy solution, uniform pressure, all rectangular edges simply supported | `levy_simply_supported` | [Rectangular plate](rectangular-plate-navier-and-levy-series.md) |
| Rectangle with two opposite edges clamped and the other two simply supported | `levy_clamped` | [Rectangular plate](rectangular-plate-navier-and-levy-series.md) |
| Spherical pressure vessel, meridional and circumferential stress resultants | `sphere_pressure` | [Pressure shells](shell-membrane-forces-under-pressure.md) |
| Closed cylindrical pressure vessel, axial and hoop forces | `cylinder_pressure` | [Pressure shells](shell-membrane-forces-under-pressure.md) |
| Conical pressure vessel | `cone_pressure` | [Pressure shells](shell-membrane-forces-under-pressure.md) |
| Ellipsoidal shell, spheroid under internal pressure | `ellipsoid_pressure` | [Pressure shells](shell-membrane-forces-under-pressure.md) |
| Toroidal shell, torus under internal pressure | `torus_pressure` | [Pressure shells](shell-membrane-forces-under-pressure.md) |
| Spherical dome self-weight, dead load per shell surface area | `spherical_dome_weight` | [Domes and roofs](dome-and-conical-roof-forces-under-weight-and-snow.md) |
| Spherical dome snow, load per horizontal projected area | `spherical_dome_snow` | [Domes and roofs](dome-and-conical-roof-forces-under-weight-and-snow.md) |
| Conical roof self-weight, dead load, sloping generator distance | `conical_roof_weight` | [Domes and roofs](dome-and-conical-roof-forces-under-weight-and-snow.md) |
| Cylinder end effects, radial displacement from edge moment and shear | `cylinder_edge` | [Cylinder edge bending](long-cylinder-edge-bending.md) |

Make a `Plate` with `Plate::new(e, h, nu)` for plate bending or cylinder edge bending. Choose `Edge::SimplySupported` or `Edge::Clamped` for circular and annular outer edges. Membrane-force functions take geometry and loads directly.

## Check assumptions and validation

The methods follow the mathematics of Kirchhoff plate theory, membrane equilibrium and long-cylinder edge bending. The crate cites Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*, with `read: none`; see [provenance](../../PROVENANCE.md). Each guide links its specs and measured [validation report](../validation-report.json). The [plan](../../PLAN.md) states the scope and exclusions, and the [README function table](../../README.md#function-index) lists the signatures.

Series results are caller-selected partial sums. The report measures rounding relative to the same partial sum; it gives no infinite-series truncation bound. The guides cover all task groups in the README.
