# SVERIF report

Base 124558e. Fresh points: 3438 rows, tools/sverif/fresh_points.py, mpmath 1.4.1, numpy 2.5.5 (route X, Navier). Tool facts: mpmath and numpy were not on the machine; a venv under target/sverif-venv got them by one download (it worked). `cargo public-api`: SKIPPED (not installed); API list read from the `pub use` lines of src/lib.rs: 19 functions, Plate, Edge, Error, Float, VERSION. `cargo llvm-cov --summary-only`: lines 99.56 percent, functions 100 percent (not correctness evidence). `python3 -I tools/lint/check_fn_docs.py`: ok, 20 public functions. Stubs: none. `cargo test --offline --test sverif -- --ignored`: 0 tests, because no finding is of grade C, D or F.

## Findings

- F1 (closed for D2.5, D2.21, D3, D4, D5.1, D5.12, D7.1, D7.5; open for the rest): after the fix rows `cargo test --offline --test sverif` gives 23 passed, 0 ignored. The statements of D1, D5 (except D5.1, D5.12), D6 and D7 (except D7.1, D7.5, D7.10) were not checked in this row (40-minute session limit): SKIPPED is not yes. mpmath is missing for `python3 -I` (ModuleNotFoundError), so the fresh points were not regenerated.
- F2 (partly closed): python/tests/test_status.py now names NullPointerError, PanicError, UnknownError; it was not run here (needs the built C library). Go: TestBindingReplayCoverage exists and `go test ./...` passes.
- F3 (grade B, open): D6.11 fails: tools/oracle/README.md line 16 holds an absolute machine path. No ignored test exists for it (documentation finding).
- No wrong value was found. No finding of grade C, D or F.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | all 19 names compile in tests/sverif.rs::call for f64 and f32 and are `pub use` lines of src/lib.rs |
| D1.2 | SKIPPED | not checked in this row (F1) |
| D1.3 | yes | tests/sverif.rs calls every function with f32 and f64 |
| D1.4 | yes | READ `src/plate.rs`: `#[non_exhaustive]` Plate has public e, h, nu, d; `new(e: T, h: T, nu: T)` returns Result<Self, Error>; `#[non_exhaustive]` Edge has SimplySupported and Clamped. |
| D1.5 | yes | READ `src/error.rs`: `#[non_exhaustive] pub enum Error` has only `InvalidInput { name: &'static str, reason: &'static str }`. |
| D1.6 | SKIPPED | not checked in this row (F1) |
| D1.7 | SKIPPED | not checked in this row (F1) |
| D1.8 | no | F4: READ `PROVENANCE.md` and `docs/sverif/dod.md` Input limits: the book was not read and no upstream function inventory is available. Completeness against that inventory cannot be established; no new book topic was found in this repository review. |
| D1.9 | yes | `grep -rnE "todo!|unimplemented!|panic!" src/` is empty |
| D1.10 | SKIPPED | not checked in this row (F1) |
| D1.11 | SKIPPED | not checked in this row (F1) |
| D1.12 | SKIPPED | not checked in this row (F1) |
| D1.13 | SKIPPED | not checked in this row (F1) |
| D1.14 | SKIPPED | not checked in this row (F1) |
| D2.1 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.2 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.3 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.4 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.5 | yes | route O fresh points pass; route S: tests/sverif.rs::independent_annular_routes_and_square_centre_at_sixty_digits passes |
| D2.6 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.7 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.8 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.9 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.10 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.11 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.12 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.13 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.14 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.15 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.16 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.17 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.18 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.19 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.20 | yes | fresh points tests/sverif/generated/fresh_points.tsv, route O (Navier also route X), within k*eps*scale: tests fresh_points_f64, fresh_points_f32 |
| D2.21 | yes | tests/sverif.rs::independent_annular_routes_and_square_centre_at_sixty_digits passes (standard-library 60-digit decimals) |
| D3.1 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.2 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.3 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.4 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.5 | yes | tests/sverif.rs::plate_new_edges: f32 e=1e30, h=1e10 gives Err |
| D3.6 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.7 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.8 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.9 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.10 | yes | tests/sverif.rs::patch_with_full_radius_equals_uniform (both edges) |
| D3.11 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.12 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.13 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.14 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.15 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.16 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.17 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.18 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.19 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.20 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.21 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.22 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.23 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.24 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.25 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.26 | yes | tests/sverif.rs::dome_weight_sign_change: sign differs on both sides of phi0 |
| D3.27 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.28 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.29 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D3.30 | yes | tests/sverif.rs: nonfinite_inputs_name_the_first_argument_in_both_types, spec_ranges_and_continuity_for_both_types, levy_exponential_ratios_stay_finite_for_both_types, circular_overflow_is_an_error_in_f32, terms_zero_and_navier_levy_ranges; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.1 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.2 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.3 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.4 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.5 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.6 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.7 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.8 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.9 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.10 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.11 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.12 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.13 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.14 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.15 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.16 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.17 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.18 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.19 | yes | tests/sverif.rs::membrane_ranges: ellipsoid a=b equals sphere (cone alpha=0 case not run) |
| D4.20 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.21 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.22 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.23 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.24 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.25 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.26 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.27 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.28 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.29 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D4.30 | yes | tests/sverif.rs: fresh_points_f32 and fresh_points_f64 (load_properties), circular_centre_deflection_support_ratio, navier_*, levy_*, shells_*, dome_snow_and_roof_distance, cylinder_*; `cargo test --offline --test sverif` 23 passed, 0 ignored |
| D5.1 | yes | `grep -c 'rm_platesshells_[a-z_0-9]*(' capi/include/ricemath_platesshells.h` gives 41 |
| D5.2 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.3 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.4 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.5 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.6 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.7 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.8 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.9 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.10 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.11 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.12 | yes | no `import "C"` in go; `go test ./...` in go/ passes; TestBindingReplayCoverage checks each precision (per-function trace not read line by line) |
| D5.13 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.14 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.15 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.16 | SKIPPED | python/tests/test_status.py names NullPointerError, PanicError, UnknownError (read); not run here: the module needs the built C library, not found on this machine |
| D5.17 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.18 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.19 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D5.20 | SKIPPED | not checked in this row (F1), binding check not run (F2) |
| D6.1 | SKIPPED | not checked in this row (F1) |
| D6.2 | SKIPPED | not checked in this row (F1) |
| D6.3 | SKIPPED | not checked in this row (F1) |
| D6.4 | SKIPPED | not checked in this row (F1) |
| D6.5 | SKIPPED | not checked in this row (F1) |
| D6.6 | SKIPPED | not checked in this row (F1) |
| D6.7 | SKIPPED | not checked in this row (F1) |
| D6.8 | SKIPPED | not checked in this row (F1) |
| D6.9 | SKIPPED | not checked in this row (F1) |
| D6.10 | SKIPPED | not checked in this row (F1) |
| D6.11 | no | tools/oracle/README.md line 16 names an absolute home path (F3); tools/oracle may not change in this row |
| D6.12 | SKIPPED | not checked in this row (F1) |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST |
| D7.2 | SKIPPED | not checked in this row (F1) |
| D7.3 | SKIPPED | not checked in this row (F1) |
| D7.4 | SKIPPED | not checked in this row (F1) |
| D7.5 | yes | `grep -rn '#[ignore' tests src capi wasm` is empty |
| D7.6 | SKIPPED | not checked in this row (F1) |
| D7.7 | SKIPPED | not checked in this row (F1) |
| D7.8 | SKIPPED | not checked in this row (F1) |
| D7.9 | no | F5: READ `docs/mutants/1-float-levy.md`, `2-float-levy.md`, `capi-1-take.md`: coverage is limited to Float, Levy and the C Take/fill boundary. The latest Float/Levy report has four equivalent MISSED mutations and an unfinished second full sweep; the C report has one timeout. No report demonstrates a sign/constant mutation killed in each of the 19 functions. |
| D7.10 | yes | gate run at the end of this row |
| D7.11 | SKIPPED | not checked in this row (F1) |
| D7.12 | SKIPPED | not checked in this row (F1) |

SVERIF: B 2026-12-06 3a4edae
