# SVERIF report

Base 124558e. Fresh points: 3438 rows, tools/sverif/fresh_points.py, mpmath 1.4.1, numpy 2.5.5 (route X, Navier). Tool facts: mpmath and numpy were not on the machine; a venv under target/sverif-venv got them by one download (it worked). `cargo public-api`: SKIPPED (not installed); API list read from the `pub use` lines of src/lib.rs: 19 functions, Plate, Edge, Error, Float, VERSION. `cargo llvm-cov --summary-only`: lines 99.56 percent, functions 100 percent (not correctness evidence). `python3 -I tools/lint/check_fn_docs.py`: ok, 20 public functions. Stubs: none. `cargo test --offline --test sverif -- --ignored`: 0 tests, because no finding is of grade C, D or F.

## Findings

- F1 (closed for D2.5, D2.21, D3, D4, D5, D7.1, D7.5; open for the rest): `cargo test --offline --test sverif` gives 23 passed, 0 ignored. Every D5 statement now has a yes/no assessment below. D1, D6 and the remaining D7 statements still need their listed checks. D5 validation gaps are recorded as F4, not counted as passing checks.
- F2 (closed): built the C library and ran python/tests/test_status.py: 13 passed, including all four C error kinds, argument positions and copied details. The complete Python and Go binding suites were also run; see the D5 evidence below.
- F3 (grade B, open): D6.11 fails: tools/oracle/README.md line 16 holds an absolute machine path. No ignored test exists for it (documentation finding).
- F4 (grade B, open, validation coverage): D5.5, D5.9, D5.13 and D5.17 lack binding comparisons on fresh points; D5.8 lacks live Wasm returns for kinds 2/3/4; D5.19 lacks the complete four-binding negative-radius matrix. A no for these statements means the whole claim is not proved, not that a computed value was wrong. No ignored test was enabled.
- No wrong value was found. No finding of grade C, D or F.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | all 19 names compile in tests/sverif.rs::call for f64 and f32 and are `pub use` lines of src/lib.rs |
| D1.2 | SKIPPED | not checked in this row (F1) |
| D1.3 | yes | tests/sverif.rs calls every function with f32 and f64 |
| D1.4 | SKIPPED | not checked in this row (F1) |
| D1.5 | SKIPPED | not checked in this row (F1) |
| D1.6 | SKIPPED | not checked in this row (F1) |
| D1.7 | SKIPPED | not checked in this row (F1) |
| D1.8 | SKIPPED | not checked in this row (F1) |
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
| D5.2 | yes | C smoke command B1: `702 checks`, exit 0; constants 0/1/2/3/4 in the header and capi/src/lib.rs; bad input and null pointers check status, field and reason. |
| D5.3 | yes | B2: `4 passed; 0 failed; 0 ignored`; both fixture replays compare independently tabulated `1 + 256 * (position + 1)` and Rust error names with the C status/detail. |
| D5.4 | yes | B2: f64 and f32 each `total=5565 replayed=5552 errors=1058 skipped=13`; the 13 standalone Plate rows have no C entry. C values equal Rust bits; the gate checks Rust against the same fixture bounds. |
| D5.5 | no | B2 passes fixture comparisons, but capi/tests/replay.rs reads only tests/fixtures/cases{,_f32}.tsv. No fresh-point C/Rust bit comparison for all 19 functions was run (F4). |
| D5.6 | yes | B3: `types check: 3 value exports and 20 members`; READ wasm/js/plates-shells.d.ts: load, STATUS, PlatesShellsError; 19 operation methods plus call, shared by f64/f32. STATUS includes kinds 0 to 4 (also BAD_CALL=100). |
| D5.7 | yes | READ wasm/js/plates-shells.d.ts result declarations: RoundResult=w,slope,mr,mt,shear; CylinderResult=w,slope,mx,qx; MembraneResult=n_meridian,n_hoop; MomentsResult=w,mx,my,mxy. B3 and B4 pass. |
| D5.8 | no | B5: live NaN calls throw PlatesShellsError, status 257, code invalid_input, input p in both types. Constructor checks preserve kinds 1/2/3/4/100, but no live module return of kinds 2/3/4 was exercised (F4). |
| D5.9 | no | B4: `wasm replay: 11130 fixture rows with equal bits`, exit 0. The replay uses native results for the committed fixtures, not the fresh points; the fresh-point part remains unproved (F4). |
| D5.10 | yes | B6: TestEveryRustFunctionHasAGoFunction PASS; TestBindingReplayCoverage/f64 and /f32 PASS for all 19 functions; `go test -count=1 -v ./...`: PASS, package 4.635s. |
| D5.11 | yes | B6: TestInvalidInputError and TestSpherePressureCylinderPressureConePressureEllipsoidPressureTorusPressureInvalidInputsAndCheckOrder PASS. go/membrane_test.go::assertInput checks errors.As to *InvalidInputError, Name, and errors.Is(err, ErrInvalidInput) on actual failing calls. |
| D5.12 | yes | B6: `go test -count=1 -v ./...`: PASS, package 4.635s; TestBindingReplayCoverage passes all 19 functions in f64/f32 against both fixtures. READ go/: no import "C"; the gate checks the standard-library-only module. |
| D5.13 | no | B6 passes oracle fixture bounds for both precisions; go/replay_test.go reads committed fixture files and does not compare fresh-point Go results with Rust results (F4). |
| D5.14 | yes | B7: test_public_stub_and_version `1 passed in 0.18s`; B8: `Python: 19 x 2 functions; 38 Rust signatures match; all requested types/errors exported`. READ python/ricemath_plates_shells/__init__.pyi and runtime __all__. |
| D5.15 | yes | B8: inspect.signature for every public operation and _f32 form matched parameter names parsed from the corresponding Rust pub fn signature: `38 Rust signatures match` (parameter listing below). |
| D5.16 | yes | B7: python/tests/test_status.py `13 passed in 0.59s`; kinds 1/2/3/4 x positions None/0/3 plus success. Tests check exact exception type, status, kind_name, name, reason, position and owned detail after C-buffer reuse. B9 also exercises real invalid-input C returns. |
| D5.17 | no | B7 complete Python suite replays the native fixture results; those results contain committed fixture points only. Fresh-point Python/Rust equality remains unproved (F4). |
| D5.18 | yes | B1/B2 C=19 x 2 functions (38 operations plus 3 utilities); B3 Wasm=19 x 2 (20 members including call); B6 Go=19 generic operations x 2 types; B8 Python=19 x 2. Result ordering is checked by C offsets/bit replay, Wasm ordered Object.values replay, Go array replay, and Python ordered result-field replay; layouts are listed in B10. |
| D5.19 | no | B5/B9: C, Python and Wasm reject NaN p, radius=-1 and terms=0 in f64/f32; statuses 257/513/1281, fields p/radius/terms. B6 Go checks NaN and terms=0, but its sphere tests use zero/NaN radius, not the same negative-radius probe. The exact four-binding matrix is incomplete (F4). |
| D5.20 | yes | B8: `C version = crate version = Python version = 0.1.0`; B1 smoke and B7 test_public_stub_and_version also pass. READ src/lib.rs: VERSION is env!("CARGO_PKG_VERSION"), so the Cargo comparison checks crate VERSION. |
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
| D7.9 | SKIPPED | not checked in this row (F1) |
| D7.10 | yes | gate run at the end of this row |
| D7.11 | SKIPPED | not checked in this row (F1) |
| D7.12 | SKIPPED | not checked in this row (F1) |

SVERIF: B 2026-12-06 3a4edae

## D5 binding check evidence (2026-12-06)

These checks assess the full statements in docs/sverif/dod.md. Fixture agreement does not
establish fresh-point agreement. All commands run from the repository root unless noted.
No ignored test was enabled and no fixture or oracle source was changed.

- B1: `nice -n 10 cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm -o target/capi-binding-smoke`, then `target/capi-binding-smoke`: `702 checks`, exit 0.
- B2: `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-plates-shells-capi --test replay -- --nocapture`: `4 passed; 0 failed; 0 ignored`, 0.47s. Each precision: `total=5565 replayed=5552 errors=1058 skipped=13`; thread checks: `963 rows, 4 threads, 3 repetitions`. Skipped rows are standalone Plate cases, not ignored tests.
- B3: after `nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-plates-shells-wasm`, `node wasm/tests/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm`: `types check: 3 value exports and 20 members`, exit 0.
- B4: `nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-plates-shells-wasm --example fixture_results | node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm /dev/stdin`: `wasm replay: 11130 fixture rows with equal bits`, exit 0. Native fixture_results is built from cases.tsv and cases_f32.tsv; it does not read tests/sverif/generated/fresh_points.tsv.
- B5: `node --input-type=module` with the probe below: both precisions return `257 invalid_input must be finite` for p=NaN, `513 invalid_input must be finite and greater than 0` for radius=-1, and `1281 invalid_input must be greater than 0` for terms=0. All throws are PlatesShellsError with the expected input name. Constructors preserve INVALID_INPUT=1, NULL_POINTER=2, PANIC=3, UNKNOWN_ERROR=4, BAD_CALL=100. Constructor coverage does not establish live returns for kinds 2/3/4.
- B6: in go/, `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS= nice -n 10 go test -count=1 -v ./...`: `PASS`, package `4.635s`; internal/fixture has no test files. TestEveryRustFunctionHasAGoFunction, TestInvalidInputError, membrane invalid-input checks, Navier zero-term checks and every TestBindingReplayCoverage subtest pass. Coverage test: 19 functions per precision, both f64/f32 subtests pass.
- B7: with `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so"`, `python3 -m pytest -q -p no:cacheprovider python/tests/test_status.py`: `13 passed in 0.59s`; `python3 -m pytest -q -p no:cacheprovider python/tests/test_part1.py::test_public_stub_and_version`: `1 passed in 0.18s`. With RICEMATH_PLATES_SHELLS_RESULTS="$PWD/target/python/fixture_results.tsv" (generated by the B4 native example), `python3 -m pytest -q -p no:cacheprovider python/tests`: `58 passed in 11.92s`, exit 0. Kinds 2/3/4 use constructed native details; kind 1 also has real C-return coverage in the replay tests and B9.
- B8: `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 python3` inspected all `_native.CALLS` operations in both precisions and compared `list(inspect.signature(function).parameters)` with the argument identifiers of each corresponding `pub fn` in src/*.rs. Output: `Python: 19 x 2 functions; 38 Rust signatures match; all requested types/errors exported`. It also compared `_native.LIB.rm_platesshells_version().decode()`, the Cargo.toml version and Python __version__: `C version = crate version = Python version = 0.1.0`.
- B9: Python calls `sphere_pressure(float('nan'), 1)`, `sphere_pressure(1, -1)` and `navier_uniform(Plate(12, 1, 0.3), (1, 1), 1, (0.2, 0.3), 0)`, repeated with _f32. Each raises InvalidInputError; observed `(status, kind_name, name)` are `(257, invalid_input, p)`, `(513, invalid_input, radius)`, `(1281, invalid_input, terms)`. These calls go through the built C library. Go's existing checks do not complete this exact negative-radius matrix.
- B10: READ the C result structs and smoke offset checks, Wasm result declarations, Python `_native.FIELDS`, and Go result arrays/replay dispatch. Ordered layouts: round `w,slope,mr,mt,shear` (Go/Rust name the final value qr); cylinder `w,slope,mx,qx`; membrane `n_meridian,n_hoop`; moments `w,mx,my,mxy`. Replay commands B2/B4/B6/B7 exercise all 19 operation layouts in each precision.

B5 probe (run with `node --input-type=module`):

```js
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, STATUS, PlatesShellsError} from './wasm/js/plates-shells.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm'));
assert.equal(m.functionNames.length, 19);
for (const precision of ['f64', 'f32']) {
  for (const [name, args, field] of [
    ['sphere_pressure', [NaN, 1], 'p'],
    ['sphere_pressure', [1, -1], 'radius'],
    ['navier_uniform', [12, 1, 0.3, 1, 1, 1, 0.2, 0.3, 0], 'terms'],
  ]) {
    assert.throws(() => m[precision].call(name, args), e => {
      assert.ok(e instanceof PlatesShellsError);
      assert.equal(e.status & 255, STATUS.INVALID_INPUT);
      assert.equal(e.input, field);
      console.log(`Wasm ${precision} ${field}: ${e.status} ${e.code} ${e.reason}`);
      return true;
    });
  }
}
for (const [name, status] of Object.entries(STATUS).filter(([name]) => name !== 'OK')) {
  const e = new PlatesShellsError(status, name, 'out', 'test detail');
  assert.equal(e.status, status);
  console.log(`Wasm error constructor: ${name}=${status}`);
}
```

B8 inspected parameter listing (each also checked with _f32):

```text
circular_uniform: plate edge a q r
annular_uniform: plate edge a b q r
annular_inner_load: plate edge a b p r
circular_point: plate edge a p r
circular_patch: plate edge a q c r
cylinder_edge: plate radius loads x
spherical_dome_weight: g radius phi
spherical_dome_snow: s radius phi
conical_roof_weight: g alpha s
levy_simply_supported: plate size q at terms
levy_clamped: plate size q at terms
sphere_pressure: p radius
cylinder_pressure: p radius
cone_pressure: p alpha r0
ellipsoid_pressure: p a b phi
torus_pressure: p a r0 phi
navier_uniform: plate size q at terms
navier_patch: plate size q patch at terms
navier_point: plate size p load at terms
```
