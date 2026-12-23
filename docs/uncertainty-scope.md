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
| `annular::annular_uniform` | In scope | 0 < b < a; q finite; b <= r <= a | L: b/a=0.5 and r/a=0.5; edge discrete |
| `annular_edges::annular_ring` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `annular_edges::annular_uniform_edges` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `batch::batch_kernel` | Out: helper returning a kernel name, no real result | See source signature | Not applicable |
| `batch::cylinder_pressure_batch` | Out: batch arrays; SIMD dispatch shares this API | See source signature | Not applicable |
| `batch::sphere_pressure_batch` | Out: batch arrays; SIMD dispatch shares this API | See source signature | Not applicable |
| `circular::circular_uniform` | In scope | a > 0; q finite; 0 <= r <= a | None; edge is discrete |
| `circular_load::circular_patch` | In scope | a > 0; q finite; 0 < c <= a; 0 <= r <= a | P: r=c; L: c/a=0.5, outer r/a=0.5 and r/c=2; edge discrete |
| `circular_load::circular_point` | In scope | a > 0; p finite; 0 < r <= a | L: r/a=0.5; edge discrete |
| `circular_offcentre::circular_offcentre` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `convergence::series_sum_aitken` | Out: takes a callback and an integer work limit | See source signature | Not applicable |
| `convergence::series_sum_st` | Out: takes a callback and an integer work limit | See source signature | Not applicable |
| `cylinder_edge::cylinder_edge` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `dome::conical_roof_weight` | In scope | g finite; 0 <= alpha < pi/2; s >= 0 | None |
| `dome::spherical_dome_snow` | In scope | radius > 0; s finite; 0 <= phi <= pi/2 | None |
| `dome::spherical_dome_weight` | In scope | radius > 0; g finite; 0 <= phi < pi | None |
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
| `membrane::cylinder_pressure` | In scope | radius > 0; p finite | None |
| `membrane::ellipsoid_pressure` | In scope | a,b > 0; p finite; 0 <= phi <= pi | None |
| `membrane::sphere_pressure` | In scope | radius > 0; p finite | None |
| `membrane::torus_pressure` | In scope | a > 0; r0 > a; p,phi finite | None |
| `navier::navier_patch` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `navier::navier_point` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `navier::navier_uniform` | Out: takes fixed arrays (geometry, loads or edge pairs) | See source signature | Not applicable |
| `plate::new` | In scope | e,h > 0; -1 < nu <= 0.5; computed D finite and > 0 | None |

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
