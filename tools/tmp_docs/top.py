import re
p="docs/pages/functions.md"
s=open(p).read()
a=s.index("## In plain words"); b=s.index("## Words to know")
new='''## In plain words

This library tells you how a flat plate or a thin curved shell bends under a load. It also gives the forces inside the part.

**What you can do with it:**
- Find how far a round lid bends under water pressure: [circular_uniform](#circular_uniform).
- Find the bending of a floor panel or a window pane: [navier_uniform](#navier_uniform) and [levy_clamped](#levy_clamped).
- Find the pull in the wall of a boiler, a gas bottle or a balloon: [cylinder_pressure](#cylinder_pressure) and [sphere_pressure](#sphere_pressure).
- Find the forces in a dome roof under its own weight or under snow: [spherical_dome_weight](#spherical_dome_weight) and [spherical_dome_snow](#spherical_dome_snow).
- See how far the bending of a pipe end reaches into the pipe: [cylinder_edge](#cylinder_edge).
- Run many pressure checks in one call: [sphere_pressure_batch](#sphere_pressure_batch).

**Who uses it:**
- Structural engineers check a floor slab or a roof dome before they build it.
- Mechanical engineers check the wall of a pressure vessel or a flange.
- Students compare a hand calculation with a trusted result.
- Makers check a 3D-printed lid or a tank before a test.

**Main topics:**
- [Plate theory](https://en.wikipedia.org/wiki/Bending_of_plates): how a thin flat slab bends under a load.
- [Thin shells](https://en.wikipedia.org/wiki/Thin-shell_structure): curved skins that carry a load along the skin.
- [Membrane stress](https://en.wikipedia.org/wiki/Membrane_stress): the pull and push inside a skin that does not bend.
- [Pressure vessels](https://en.wikipedia.org/wiki/Pressure_vessel): closed tanks and pipes that hold a gas or a liquid under pressure.
- [Fourier series](https://en.wikipedia.org/wiki/Fourier_series): a sum of sine waves that gives the bending of a rectangular plate.
- [Boundary value problems](https://en.wikipedia.org/wiki/Boundary_value_problem): the equations of a ring plate, solved with conditions at its two rims.

**Example:** A round steel lid has `a` = 0.5 m, `e` = 200e9 Pa, `h` = 0.02 m and `nu` = 0.3. Water pressure `q` = 10000 Pa pushes on it, and the rim is simply supported. Call `circular_uniform` with `r` = 0, and the first number of the result is the <abbr title="how far the plate moves out of its flat plane">deflection</abbr> at the centre.

'''
s=s[:a]+new+s[b:]
# words to know: add links
links={"Plate":"Bending_of_plates","Shell":"Shell_(structure)","Load":"Structural_load","Pressure":"Pressure","Deflection":"Deflection_(engineering)","Bending moment":"Bending_moment","Shear force":"Shear_force","Membrane force":"Membrane_stress","Hoop force":"Hoop_stress","Young's modulus":"Young%27s_modulus","Poisson's ratio":"Poisson%27s_ratio","Flexural rigidity":"Flexural_rigidity","Series":"Series_(mathematics)","Radian":"Radian","Slope":"Slope"}
for k,v in links.items():
    s=s.replace(f"- **{k}:**",f"- **[{k}](https://en.wikipedia.org/wiki/{v}):**",1)
s=s.replace("- **Simply supported edge:**","- **<abbr title=\"an edge that rests on a support\">Simply supported edge</abbr>:**",1)
s=s.replace("- **Clamped edge:**","- **<abbr title=\"an edge that is held fixed\">Clamped edge</abbr>:**",1)
s=s.replace("- **Meridian force:**","- **<abbr title=\"the membrane force along a line from top to base\">Meridian force</abbr>:**",1)
extra='''- **[Fourier series](https://en.wikipedia.org/wiki/Fourier_series):** a sum of sine waves that adds up to a given shape. The rectangular plate functions use it.
- **[Thin shell](https://en.wikipedia.org/wiki/Thin-shell_structure):** a curved skin whose thickness is small next to its other sizes.
- **<abbr title="the angle measured down from the top of a dome or an ellipsoid">Angle phi</abbr>:** the angle from the top of a shell to the ring where you want the result.
'''
i=s.index("\nAll functions work with")
s=s[:i].rstrip("\n")+"\n"+extra+s[i:]
fit='''## How the parts fit together

![Map of the function groups: Plate::new feeds the plate functions; the shell functions need no plate; the batch and series helpers sit beside them. Illustration, not to scale.](../images/function-map.svg)

- Plate functions: call [`Plate::new`](#platenew) first, then one of the groups below.
  - Round plates: [`circular_uniform`](#circular_uniform), [`circular_patch`](#circular_patch) and [`circular_point`](#circular_point). For a force off the centre, use [`circular_offcentre`](#circular_offcentre).
  - Ring plates: [`annular_uniform`](#annular_uniform) and [`annular_inner_load`](#annular_inner_load). For a choice of edges or a load on a circle, use [`annular_uniform_edges`](#annular_uniform_edges) and [`annular_ring`](#annular_ring).
  - Rectangular plates: the `navier_` functions are for four supported edges. The `levy_` functions are for two supported edges and a free choice for the other two. [`levy_simply_supported`](#levy_simply_supported) replaces [`navier_uniform`](#navier_uniform) with a shorter series.
- Shell functions need no plate. Use [`sphere_pressure`](#sphere_pressure), [`cylinder_pressure`](#cylinder_pressure), [`cone_pressure`](#cone_pressure), [`ellipsoid_pressure`](#ellipsoid_pressure) or [`torus_pressure`](#torus_pressure) for inner pressure. Use the dome and roof functions for weight and snow. Use [`cylinder_edge`](#cylinder_edge) for the bending near a pipe end.
- Helpers: the batch functions run [`sphere_pressure`](#sphere_pressure) or [`cylinder_pressure`](#cylinder_pressure) for many inputs. The series functions [`series_sum_st`](#series_sum_st) and [`series_sum_aitken`](#series_sum_aitken) add terms of your own series.
- Usual order: build the plate, pick the group that matches the shape and the load, call the function at each point you need, and check the result against your limits.

'''
j=s.index("## Numbers with an uncertainty")
s=s[:j]+fit+s[j:]
open(p,"w").write(s)
