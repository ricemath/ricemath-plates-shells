# Sources and methods

59 public functions are registered; 58 are complete and 1 are open gaps. A gap stays listed until a source that was read or a full derivation closes it.

## Works

### timoshenko1959

Timoshenko, S. P. and Woinowsky-Krieger, S., Theory of Plates and Shells (1959). Kind: book. Checked: no.

Read state: not read.

Used by: `Plate::new` (see-also), `annular_inner_load` (see-also), `annular_uniform` (see-also), `circular_patch` (see-also), `circular_point` (see-also), `circular_uniform` (see-also), `cone_pressure` (see-also), `conical_roof_weight` (see-also), `cylinder_edge` (see-also), `cylinder_pressure` (see-also), `ellipsoid_pressure` (see-also), `levy_clamped` (see-also), `levy_simply_supported` (see-also), `navier_patch` (formula), `navier_point` (see-also), `navier_uniform` (see-also), `sphere_pressure` (see-also), `spherical_dome_snow` (see-also), `spherical_dome_weight` (see-also), `torus_pressure` (see-also).

### aitken1926

Aitken, A. C., On Bernoulli's numerical solution of algebraic equations (1926). Kind: paper. Checked: no.

Read state: not read.

Used by: `series_sum_aitken` (see-also).

## Open gaps

- `navier_patch`: differs from the source: the full patch sine projection includes even indices for off-centre patches; the code sums odd indices only
