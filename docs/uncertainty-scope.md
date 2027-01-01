# Uncertainty scope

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
| `annular::annular_inner_load` | In scope | 0 < b < a; p finite; b <= r <= a | L: b/a=0.5 and r/a=0.5; edge discrete |
| `annular::annular_inner_load_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `annular::annular_inner_load_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `annular::annular_uniform` | In scope | 0 < b < a; q finite; b <= r <= a | L: b/a=0.5 and r/a=0.5; edge discrete |
| `annular::annular_uniform_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `annular::annular_uniform_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `annular_edges::annular_ring` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `annular_edges::annular_uniform_edges` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `batch::batch_kernel` | Out: helper returning a kernel name, no real result | See source signature | Not applicable |
| `batch::cylinder_pressure_batch` | Out: batch arrays; SIMD dispatch shares this API | See source signature | Not applicable |
| `batch::sphere_pressure_batch` | Out: batch arrays; SIMD dispatch shares this API | See source signature | Not applicable |
| `circular::circular_uniform` | In scope | a > 0; q finite; 0 <= r <= a | None; edge is discrete |
| `circular::circular_uniform_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `circular::circular_uniform_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `circular_load::circular_patch` | In scope | a > 0; q finite; 0 < c <= a; 0 <= r <= a | P: r=c; L: c/a=0.5, outer r/a=0.5 and r/c=2; edge discrete |
| `circular_load::circular_patch_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `circular_load::circular_patch_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `circular_load::circular_point` | In scope | a > 0; p finite; 0 < r <= a | L: r/a=0.5; edge discrete |
| `circular_load::circular_point_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `circular_load::circular_point_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `circular_offcentre::circular_offcentre` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `convergence::series_sum_aitken` | Out: takes a callback and an integer work limit | See source signature | Not applicable |
| `convergence::series_sum_st` | Out: takes a callback and an integer work limit | See source signature | Not applicable |
| `cylinder_edge::cylinder_edge` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `dome::conical_roof_weight` | In scope | g finite; 0 <= alpha < pi/2; s >= 0 | None |
| `dome::conical_roof_weight_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `dome::conical_roof_weight_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `dome::spherical_dome_snow` | In scope | radius > 0; s finite; 0 <= phi <= pi/2 | None |
| `dome::spherical_dome_snow_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `dome::spherical_dome_snow_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `dome::spherical_dome_weight` | In scope | radius > 0; g finite; 0 <= phi < pi | None |
| `dome::spherical_dome_weight_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `dome::spherical_dome_weight_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `float::abs` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::cos` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::exp` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::exp_m1` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::from_f64` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::from_u32` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::hypot` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::is_finite` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::is_nan` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::ln` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::ln_1p` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::ln_ratio` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::max` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::min` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::sin` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::sqrt` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `float::to_f64` | Out: numeric helper; conversion, exact predicate or elementary operation | See source signature | Not applicable |
| `levy::levy_clamped` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `levy::levy_simply_supported` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `levy_edges::levy_edges_hydrostatic` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `levy_edges::levy_edges_point` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `levy_edges::levy_edges_uniform` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `membrane::cone_pressure` | In scope | r0 > 0; p finite; 0 <= alpha < pi/2 | None |
| `membrane::cone_pressure_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::cone_pressure_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::cylinder_pressure` | In scope | radius > 0; p finite | None |
| `membrane::cylinder_pressure_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::cylinder_pressure_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::ellipsoid_pressure` | In scope | a,b > 0; p finite; 0 <= phi <= pi | None |
| `membrane::ellipsoid_pressure_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::ellipsoid_pressure_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::sphere_pressure` | In scope | radius > 0; p finite | None |
| `membrane::sphere_pressure_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::sphere_pressure_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::torus_pressure` | In scope | a > 0; r0 > a; p,phi finite | None |
| `membrane::torus_pressure_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `membrane::torus_pressure_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `navier::navier_patch` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `navier::navier_point` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `navier::navier_uniform` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `plate::new` | In scope | e,h > 0; -1 < nu <= 0.5; computed D finite and > 0 | None |
| `plate::new_propagate` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `plate::new_u` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `uncertain::exact` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `uncertain::new` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `uncertain::std_dev` | Out: uncertainty API, not a plain function | See source signature | Not applicable |
| `uncertain::value` | Out: uncertainty API, not a plain function | See source signature | Not applicable |

| `annular_edges::annular_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `annular_edges::annular_uniform_edges_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `annular_edges::annular_ring_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `circular_offcentre::circular_offcentre_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `cylinder_edge::cylinder_edge_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `levy::levy_simply_supported_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `levy::levy_clamped_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `levy_edges::levy_edges_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `levy_edges::levy_edges_uniform_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `levy_edges::levy_edges_hydrostatic_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `levy_edges::levy_edges_point_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `navier::navier_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `navier::navier_uniform_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `navier::navier_patch_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |
| `navier::navier_point_u` | Out: uncertainty API, not a plain function | See source signature | Numerical slope checks |

## Steps and slopes

Generated by `tools/oracle/gen_uncertainty_scope.py` version 1, using mpmath
1.3.0 at **50 decimal digits**. Repeat from the repository root:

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
| P clamped, w | <1e-45 | -0.01130065171 | -0.01130065171 | 0.0001130065171 | corner |
| P clamped, slope | <1e-45 | -0.00825162927497 | -0.00825162927497 | 8.25162927497e-5 | corner |
| P clamped, mr | <1e-45 | -0.165 | -0.165 | 0.00165 | corner |
| P clamped, mt | <1e-45 | -0.095 | -0.095 | 0.00095 | corner |
| P clamped, qr | <1e-45 | -0.5 | 0.5 | 0.005 | corner |
| P ss, w | <1e-45 | -0.0226237286331 | -0.0226237286331 | 0.000226237286331 | corner |
| P ss, slope | <1e-45 | -0.0365593215827 | -0.0365593215827 | 0.000365593215827 | corner |
| P ss, mr | <1e-45 | -0.165 | -0.165 | 0.00165 | corner |
| P ss, mt | <1e-45 | -0.095 | -0.095 | 0.00095 | corner |
| P ss, qr | <1e-45 | -0.5 | 0.5 | 0.005 | corner |
| L ratio=0.5 | <1e-45 | 2.0 | 2.0 | 0.02 | corner |
| L ratio=2.0 | <1e-45 | 0.5 | 0.5 | 0.005 | corner |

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
| point r/a, clamped | 0 (all) | [-0.0275794500191, 0.0244185715078, -0.206901426019, -0.206901426019, 0.636619772368] | [-0.0275794500191, 0.0244185715078, -0.206901426019, -0.206901426019, 0.636619772368] | [0.000275794500191, 0.000244185715078, 0.00206901426019, 0.00206901426019, 0.00636619772368] | corner |
| point r/a, ss | 0 (all) | [-0.0581861698444, -0.0367948681429, -0.206901426019, -0.206901426019, 0.636619772368] | [-0.0581861698444, -0.0367948681429, -0.206901426019, -0.206901426019, 0.636619772368] | [0.000581861698444, 0.000367948681429, 0.00206901426019, 0.00206901426019, 0.00636619772368] | corner |
| patch c/a, clamped | 0 (all) | [0.00496197701662, -0.035711221918, -0.0769894375643, 0.0202327846579, -0.666666666667] | [0.00496197701662, -0.035711221918, -0.0769894375643, 0.0202327846579, -0.666666666667] | [4.96197701662e-5, 0.00035711221918, 0.000769894375643, 0.000202327846579, 0.00666666666667] | corner |
| patch c/a, ss | 0 (all) | [0.0365124577858, -0.143884298841, 0.110510562436, 0.207732784658, -0.666666666667] | [0.0365124577858, -0.143884298841, 0.110510562436, 0.207732784658, -0.666666666667] | [0.000365124577858, 0.00143884298841, 0.00110510562436, 0.00207732784658, 0.00666666666667] | corner |
| patch r/a, clamped | 0 (all) | [-0.0033157359028, 0.0025685281944, -0.02712, -0.02488, 0.08] | [-0.0033157359028, 0.0025685281944, -0.02712, -0.02488, 0.08] | [3.3157359028e-5, 2.5685281944e-5, 0.0002712, 0.0002488, 0.0008] | corner |
| patch r/a, ss | 0 (all) | [-0.00708496667203, -0.00496993334406, -0.02712, -0.02488, 0.08] | [-0.00708496667203, -0.00496993334406, -0.02712, -0.02488, 0.08] | [7.08496667203e-5, 4.96993334406e-5, 0.0002712, 0.0002488, 0.0008] | corner |
| patch r/c, clamped | 0 (all) | [-0.00635614592084, 0.00909392346527, -0.05203125, -0.04546875, 0.125] | [-0.00635614592084, 0.00909392346527, -0.05203125, -0.04546875, 0.125] | [6.35614592084e-5, 9.09392346527e-5, 0.0005203125, 0.0004546875, 0.00125] | corner |
| patch r/c, ss | 0 (all) | [-0.0162734536131, -0.00743492268858, -0.05203125, -0.04546875, 0.125] | [-0.0162734536131, -0.00743492268858, -0.05203125, -0.04546875, 0.125] | [0.000162734536131, 7.43492268858e-5, 0.0005203125, 0.0004546875, 0.00125] | corner |
| uniform b/a, clamped | 0 (all) | [-0.00578854700213, 0.0427060185016, 0.107500074091, -0.0195666135547, 0.666666666667] | [-0.00578854700213, 0.0427060185016, 0.107500074091, -0.0195666135547, 0.666666666667] | [5.78854700213e-5, 0.000427060185016, 0.00107500074091, 0.000195666135547, 0.00666666666667] | corner |
| uniform b/a, ss | 0 (all) | [0.000170729435519, -0.0132794776193, -0.159766811196, -0.0318176105141, 0.666666666667] | [0.000170729435519, -0.0132794776193, -0.159766811196, -0.0318176105141, 0.666666666667] | [1.70729435519e-6, 0.000132794776193, 0.00159766811196, 0.000318176105141, 0.00666666666667] | corner |
| uniform r/a, clamped | 0 (all) | [-0.0249247407306, -0.00218360608314, -0.143267774471, -0.129732225529, -0.58] | [-0.0249247407306, -0.00218360608314, -0.143267774471, -0.129732225529, -0.58] | [0.000249247407306, 2.18360608314e-5, 0.00143267774471, 0.00129732225529, 0.0058] | corner |
| uniform r/a, ss | 0 (all) | [-0.0881209424881, -0.0706693577675, -0.0621984619078, -0.210801538092, -0.58] | [-0.0881209424881, -0.0706693577675, -0.0621984619078, -0.210801538092, -0.58] | [0.000881209424881, 0.000706693577675, 0.000621984619078, 0.00210801538092, 0.0058] | corner |
| inner b/a, clamped | 0 (all) | [-0.00384006159123, 0.0324962800123, 0.14174567853, 0.00309488381069, <1e-45] | [-0.00384006159123, 0.0324962800123, 0.14174567853, 0.00309488381069, <1e-45] | [3.84006159123e-5, 0.000324962800123, 0.0014174567853, 3.09488381069e-5, <1e-45] | corner |
| inner b/a, ss | 0 (all) | [0.0338922420482, -0.145206378084, -0.0455087148043, 0.162531124301, <1e-45] | [0.0338922420482, -0.145206378084, -0.0455087148043, 0.162531124301, <1e-45] | [0.000338922420482, 0.00145206378084, 0.000455087148043, 0.00162531124301, <1e-45] | corner |
| inner r/a, clamped | 0 (all) | [-0.0345145586393, 0.0475356002419, -0.155119281655, -0.258683570384, 0.636619772368] | [-0.0345145586393, 0.0475356002419, -0.155119281655, -0.258683570384, 0.636619772368] | [0.000345145586393, 0.000475356002419, 0.00155119281655, 0.00258683570384, 0.00636619772368] | corner |
| inner r/a, ss | 0 (all) | [-0.0806755299076, -0.00248906465678, -0.095903092962, -0.317899759077, 0.636619772368] | [-0.0806755299076, -0.00248906465678, -0.095903092962, -0.317899759077, 0.636619772368] | [0.000806755299076, 2.48906465678e-5, 0.00095903092962, 0.00317899759077, 0.00636619772368] | corner |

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
