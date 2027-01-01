# SVERIF report

Base 124558e. Fresh points: 3438 rows, tools/sverif/fresh_points.py, mpmath 1.4.1, numpy 2.5.5 (route X, Navier). Tool facts: mpmath and numpy were not on the machine; a venv under target/sverif-venv got them by one download (it worked). `cargo public-api`: SKIPPED (not installed); API list read from the `pub use` lines of src/lib.rs: 19 functions, Plate, Edge, Error, Float, VERSION. `cargo llvm-cov --summary-only`: lines 99.56 percent, functions 100 percent (not correctness evidence). `python3 -I tools/lint/check_fn_docs.py`: ok, 20 public functions. Stubs: none. `cargo test --offline --test sverif -- --ignored`: 0 tests, because no finding is of grade C, D or F.

## Findings

- F1 (closed): every statement of docs/sverif/dod.md now has a yes/no assessment in the table (D1, D6 and D7 by R2-2); `cargo test --offline --test sverif` gives 32 passed, 0 failed, 0 ignored. The statements still `no` are F4 to F9.
- F2 (closed): built the C library and ran python/tests/test_status.py: 13 passed, including all four C error kinds, argument positions and copied details. The complete Python and Go binding suites were also run; see the D5 evidence below.
- F3 (closed): D6.11 now passes: `grep -rn "/home/" tools src tests capi wasm go python README.md PLAN.md` prints no line after R2-1. No ignored test existed.
- F4 (open, grade B; D1.8, evidence gap): no upstream book inventory is available, so upstream completeness cannot be established.
- F5 (open, grade B; D7.9, evidence gap): mutation reports do not cover a sign or constant change in each scope function; equivalent misses and one C timeout are documented, not a zero-missed full-scope result.
- F6 (open, grade B; D6.1, D6.3, documentation): per-function citations and explicit f32 computation rules are absent.
- F7 (open, grade B; D6.9, documentation): PLAN.md still calls completed C, Python and Wasm bindings later work.
- F8 (open, grade B; D7.4, verification statement): fixture bounds are enforced, but the universal tolerance statement also includes convergence/property checks with different bounds.
- F9 (open, grade B, only for D5.8): D5.5, D5.9, D5.13, D5.17 and D5.19 are closed (yes in the table). D5.8 stays open: no live call returns kind 2, 3 or 4, and the wrapper is not driven with those statuses. No ignored test exists for it.
- No wrong value was found. No finding of grade C, D or F.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | all 19 names compile in tests/sverif.rs::call for f64 and f32 and are `pub use` lines of src/lib.rs |
| D1.2 | yes | Signature comparison below: 20 signatures match after removing whitespace and trailing argument commas (19 operations plus Plate::new); argument names/order/types and result lengths match all nine specs. |
| D1.3 | yes | tests/sverif.rs calls every function with f32 and f64 |
| D1.4 | yes | READ `src/plate.rs`: `#[non_exhaustive]` Plate has public e, h, nu, d; `new(e: T, h: T, nu: T)` returns Result<Self, Error>; `#[non_exhaustive]` Edge has SimplySupported and Clamped. |
| D1.5 | yes | READ `src/error.rs`: `#[non_exhaustive] pub enum Error` has only `InvalidInput { name: &'static str, reason: &'static str }`. |
| D1.6 | yes | Compiled stdin with rustc against the built core rlib and its libm dependency, then ran `target/sverif-version`: `0.1.0`; Python tomllib comparison to Cargo.toml package.version passed. VERSION is `env!("CARGO_PKG_VERSION")` in src/lib.rs. |
| D1.7 | yes | READ PLAN.md Scope and Later, all spec items, and public declarations in src/: the public API has exactly the 19 scoped operations plus Plate::new. Convergence helpers, free/mixed Levy edges, general ring loads, foundations, orthotropy, vibration, buckling, large deflections and general shell bending have no public entry point. Completed bindings still listed as later are F7 (D6.9). |
| D1.8 | no | F4: READ `PROVENANCE.md` and `docs/sverif/dod.md` Input limits: the book was not read and no upstream function inventory is available. Completeness against that inventory cannot be established; no new book topic was found in this repository review. |
| D1.9 | yes | `grep -rnE "todo!\|unimplemented!\|panic!" src/` is empty |
| D1.10 | yes | `python3 -I tools/check_specs.py`: `check_specs: 9 specs (9 implemented), 20 items, all consistent`; READ all nine status fields: implemented, none planned. |
| D1.11 | yes | READ spec/*.yaml items against anchored public function declarations of each src/<module>.rs: all eight function-module lists match (19 operations); plate spec names Plate and explicitly declares new and Edge. check_specs reports 20 consistent items. |
| D1.12 | yes | `nice -n 10 cargo tree --offline --locked -p ricemath-plates-shells`: only libm v0.2.16; READ Cargo.toml: no dev-dependency. `rg -n unsafe src`: only src/lib.rs forbid(unsafe_code). READ src imports/bodies and allocation scan: no alloc, Vec, Box, String or allocation macro in core src/. |
| D1.13 | yes | `nice -n 10 cargo build --offline --locked -j 2 --no-default-features`: exit 0, Finished dev profile in 0.08s. Gate also built thumbv7em-none-eabihf without default features. |
| D1.14 | yes | READ tests/sverif.rs::call and oracle result ordering in tools/oracle/formulas.py; `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test validation_report`: fresh_points_f64 and fresh_points_f32 pass every indexed component of every function (3438 fresh rows), preserving the D5 array layouts; 23 SVERIF and 2 report tests passed. |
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
| D5.5 | yes | tests/sverif.rs::fresh_points_c_binding_bits_equal_rust builds the C library, runs a C program over the distinct fresh calls of tests/sverif/generated/fresh_points.tsv (both precisions, 19 functions) and compares every result bit with Rust. |
| D5.6 | yes | B3: `types check: 3 value exports and 20 members`; READ wasm/js/plates-shells.d.ts: load, STATUS, PlatesShellsError; 19 operation methods plus call, shared by f64/f32. STATUS includes kinds 0 to 4 (also BAD_CALL=100). |
| D5.7 | yes | READ wasm/js/plates-shells.d.ts result declarations: RoundResult=w,slope,mr,mt,shear; CylinderResult=w,slope,mx,qx; MembraneResult=n_meridian,n_hoop; MomentsResult=w,mx,my,mxy. B3 and B4 pass. |
| D5.8 | no | F9: R4 recheck: `bindings::live_wasm_status_kinds_and_failures` passes: live calls give 513 invalid_input radius and 100 bad_call in both types, and `status_name` names kinds 2, 3, 4 and 100. B5 records the NaN call (257 invalid_input p). No input makes the Rust core return kind 2, 3 or 4, and no test drives the wrapper with those statuses from a module call, so "raises PlatesShellsError for each status" is not shown for them. |
| D5.9 | yes | tests/sverif.rs::fresh_points_wasm_binding_bits_equal_rust loads the Wasm module under Node, calls the 19 functions on the fresh calls in f64 and f32 and compares every result bit with Rust. |
| D5.10 | yes | B6: TestEveryRustFunctionHasAGoFunction PASS; TestBindingReplayCoverage/f64 and /f32 PASS for all 19 functions; `go test -count=1 -v ./...`: PASS, package 4.635s. |
| D5.11 | yes | B6: TestInvalidInputError and TestSpherePressureCylinderPressureConePressureEllipsoidPressureTorusPressureInvalidInputsAndCheckOrder PASS. go/membrane_test.go::assertInput checks errors.As to *InvalidInputError, Name, and errors.Is(err, ErrInvalidInput) on actual failing calls. |
| D5.12 | yes | B6: `go test -count=1 -v ./...`: PASS, package 4.635s; TestBindingReplayCoverage passes all 19 functions in f64/f32 against both fixtures. READ go/: no import "C"; the gate checks the standard-library-only module. |
| D5.13 | yes | R4 recheck: `tests/sverif.rs::fresh_points_go_binding_within_row_bound_of_rust` passes: all 3432 fresh function rows (f64 and f32) of the Go binding are within the row bound `k * eps * scale` of the Rust result. The statement asks for this bound, not for equal bits. |
| D5.14 | yes | B7: test_public_stub_and_version `1 passed in 0.18s`; B8: `Python: 19 x 2 functions; 38 Rust signatures match; all requested types/errors exported`. READ python/ricemath_plates_shells/__init__.pyi and runtime __all__. |
| D5.15 | yes | B8: inspect.signature for every public operation and _f32 form matched parameter names parsed from the corresponding Rust pub fn signature: `38 Rust signatures match` (parameter listing below). |
| D5.16 | yes | B7: python/tests/test_status.py `13 passed in 0.59s`; kinds 1/2/3/4 x positions None/0/3 plus success. Tests check exact exception type, status, kind_name, name, reason, position and owned detail after C-buffer reuse. B9 also exercises real invalid-input C returns. |
| D5.17 | yes | tests/sverif.rs::fresh_points_python_binding_bits_equal_rust runs the Python package (ctypes over the C library) on the fresh calls in f64 and f32 and compares every result bit with Rust. |
| D5.18 | yes | B1/B2 C=19 x 2 functions (38 operations plus 3 utilities); B3 Wasm=19 x 2 (20 members including call); B6 Go=19 generic operations x 2 types; B8 Python=19 x 2. Result ordering is checked by C offsets/bit replay, Wasm ordered Object.values replay, Go array replay, and Python ordered result-field replay; layouts are listed in B10. |
| D5.19 | yes | R4 recheck: `bindings::negative_radius_is_rejected_by_all_four_bindings` passes with the Go toolchain present (C, Python, Wasm and Go reject radius=-1 in f64 and f32 with field radius). NaN and terms=0: B5/B9 for C, Python and Wasm; `go test -count=1 ./...` in go/ passes (3.169s) with the Go checks of B6. |
| D5.20 | yes | B8: `C version = crate version = Python version = 0.1.0`; B1 smoke and B7 test_public_stub_and_version also pass. READ src/lib.rs: VERSION is env!("CARGO_PKG_VERSION"), so the Cargo comparison checks crate VERSION. |
| D6.1 | no | F6: READ all 20 function rustdoc blocks in src/: units and valid ranges are documented, but no full source/locator/read citation appears in each function doc and no explicit computation-in-the-caller-type sentence is provided. References to spec files and advice to use f64 do not satisfy that statement. Gate cargo doc with RUSTDOCFLAGS=-D warnings passed; that checks rustdoc validity, not these missing statements. |
| D6.2 | yes | `nice -n 10 cargo test --offline --locked -j 2 --doc`: 21 passed, 0 failed, 0 ignored; one example for each of 19 operations, Plate::new and crate-level usage. Execution 0.04s; compilation plus execution 1.24s. |
| D6.3 | no | F6: READ the Usage blocks of all 19 operations and Plate::new: they mention f32/f64 or refer to specs, but do not state that the general algorithm computes in the caller's type. For example circular_patch only says the spec lists f32 and f64. No coefficient-based f64-then-round rule is documented per function. |
| D6.4 | yes | READ citations in all nine spec/*.yaml files: each of 27 entries has source, locator and read: none. All nine book locators are missing; mpmath/numpy locators explicitly describe computed values with source not read. No unread page or equation number is claimed. Function-doc citation omissions are F6. |
| D6.5 | yes | READ all nine spec formula fields against module and function docs in src/: rigidity, circular grouped gaps and point/patch slope, annular slope/constants/integral, Navier coefficients and partial sums, Levy A/B, pressure cap equilibrium, dome forms, and decaying cylinder solution agree. Stable equivalents include 2 cos²(phi/2) for 1+cos(phi), hypot for the ellipsoid square root and exponential Levy ratios. Specs that refer to module docs have the referenced formulas there. |
| D6.6 | yes | READ src/plate.rs, src/error.rs and src/float.rs against spec/plate.yaml and PLAN D1-D3: e,h,d finite positive; nu in (-1,0.5]; SimplySupported/Clamped semantics; InvalidInput name/reason; sealed f32/f64 Float. No conflicting range is stated by Edge, Error or Float (they add no physical input range). |
| D6.7 | yes | Binding-doc name comparison below: docs/c-api.md, docs/go.md, docs/python.md and docs/wasm.md each contain all 19 operation names (missing lists all empty). READ API tables: C and Python include both precisions; Go maps generic exported names; Wasm lists both precision objects. C also documents error_kind, error_kind_name and version helpers. |
| D6.8 | yes | Gate C static/shared examples and Node example exited 0 and matched their documentation output blocks. Go `go test ./...` runs go/example_test.go (doc-marked Example bodies); Python package tests include test_example.py and all 55 tests passed in 10.64s. Direct `PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" nice -n 10 python3 python/examples/example.py` exited 0 and printed the five documented lines, ending with the radius invalid_input detail. |
| D6.9 | no | F7: READ PLAN.md Later (not 0.1): it still lists the Python package, C ABI and WebAssembly as later work, although PLAN rows and README binding sections describe them as implemented. README correctly describes the present C, Go, Python and Wasm bindings as unpublished. This is a planning-document inconsistency, not a numerical finding. |
| D6.10 | yes | `rg -n "AISC\|ACI\|Eurocode\|ASCE 7\|\bISO\b" .` (tracked source/docs, excluding generated data): only AGENTS.md, PROVENANCE.md and docs/sverif/dod.md mention these names, all in prohibitions. READ hits: no design-code factor, clause, table or limit. This report repeats the search expression as verification evidence only. |
| D6.11 | yes | R3: `grep -rn "/home/" tools src tests capi wasm go python README.md PLAN.md` finds no machine path after R2-1 (docs/sverif lines quote the grep command only). F3 closed. |
| D6.12 | yes | `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test validation_report`: validation_report_matches_committed_output and navier_and_levy_agree_at_the_centre passed (2 tests, 2.98s). READ tests/validation_report.rs: it replays all 25 planned pairs in both precisions, checks each fixture bound, and compares all 50 lines to docs/validation-report.json; 20 distinct names include Plate::new and all 19 operations. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST |
| D7.2 | yes | READ first 11 lines of tests/fixtures/cases.tsv and cases_f32.tsv: generator tools/oracle/gen_fixtures.py 1.0, Python 3.14.4, mpmath 1.4.1, numpy 2.5.5, date 2026-12-01, route O precision 60 digits, inputs rounded to the named type; 5565 rows each. Generator source names formulas.py/mirror.py; check_fixtures verifies generator and fixture hashes. |
| D7.3 | yes | READ imports and O/S definitions in tools/oracle/formulas.py: mpmath only (plus __future__), no crate, ctypes, subprocess or mirror call. `rg -n ricemath tools/oracle` has no hits. gen_fixtures.py imports formulas and mirror separately; mirror sets tolerances and is not route O or S. Its presence in the generator is not an O/S dependency. |
| D7.4 | no | F8: READ tests/common/mod.rs::replay: fixture O uses exactly k*eps*scale, X uses the header rule bound+abs(x-o), k>=16 is enforced; all fixture replays pass. The broader claim about every test is not met: tests/validation_report.rs::navier_and_levy_agree_at_the_centre uses relative convergence tolerances 1e-6 (w) and 1e-3 (mx), and tests/levy.rs::long_plate_centre_approaches_strip_deflection uses 1e-6, rather than a row rounding bound. These compare different partial sums or limiting solutions; they do not widen the fixture bounds. |
| D7.5 | yes | `grep -rn '#[ignore' tests src capi wasm` is empty |
| D7.6 | yes | READ all nine spec validation sections and their existing tests/<module>.rs files: O and P are exercised by fixture replay and domain/equilibrium/limit properties. Navier replays X rows; other specs explicitly declare no independent X values (Levy refers to the report comparison). No unavailable route is counted as executed. All nine paths exist; check_specs passed. |
| D7.7 | yes | READ replay calls in tests/{plate,circular,circular_load,annular,navier,levy,membrane,dome,cylinder_edge}.rs: both f64 and f32 for every planned function/method. Gate cargo test executes them; membrane::pressure_rows_f64_and_f32 groups all five pressure functions and levy::replay_rows_f64_and_f32 groups both Levy functions. validation_report_matches_committed_output independently enumerates all 25 pairs and both types. |
| D7.8 | yes | READ tools/oracle/{gen_fixtures,formulas,mirror}.py, tests/common/mod.rs and numeric expectations in the nine module tests, tests/sverif.rs and tests/mutants_*.rs: fixture expectations come from mpmath, mirror supplies bounds only, and property constants follow from statics, boundary values, symmetry, limits or binary representations. tests/sverif.rs fresh rows come from tools/sverif/fresh_points.py. No stored crate output is used as a numerical oracle; pairwise core results are property comparisons, not stored references. This is repository evidence, not a reconstruction of unavailable author history. |
| D7.9 | no | F5: READ `docs/mutants/1-float-levy.md`, `2-float-levy.md`, `capi-1-take.md`: coverage is limited to Float, Levy and the C Take/fill boundary. The latest Float/Levy report has four equivalent MISSED mutations and an unfinished second full sweep; the C report has one timeout. No report demonstrates a sign/constant mutation killed in each of the 19 functions. |
| D7.10 | yes | R2-2 gate retry with writable caches exited 0; its last line was `GATE GREEN` (command and output below). |
| D7.11 | yes | `python3 -I tools/lint/check_lints.py`: `lint standard v1: ok, 0 baseline exceptions`; self-test: 3 planted faults found. READ tools/lint/baseline.txt: comments only, no allow entries; `git diff -- tools/lint/baseline.txt` is empty, so the baseline did not grow. |
| D7.12 | yes | No new test file is added by this documentation row. Focused run: tests/sverif.rs 23 passed in 6.92s; tests/validation_report.rs 2 passed in 2.98s. Gate runs all existing Rust test files in standard and no-default-features modes; per-file timing evidence is recorded below (all under 60s). |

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

## R2-2 check details (2026-12-06)

This row checks the 31 D1/D6/D7 statements named in R2-2. It changes documentation only;
no source, fixture, spec, test or gate script is changed. A `no` above records a finding,
including an evidence gap, rather than an incorrect numerical value. The book was not read,
no packages were downloaded, and no oracle fixtures were regenerated in this row.
Earlier D5 evidence and F2 describe the prior verification; R2-3 owns those decisions.

The signature comparison used for D1.2 (exit 0, `Signatures: 20 match`):

```sh
python3 - <<'PY'
from pathlib import Path
import re
count = 0
for path in sorted(Path('spec').glob('*.yaml')):
    source = Path('src', path.stem + '.rs').read_text()
    for signature in re.findall(r'  (pub fn .*)', path.read_text()):
        name = re.search(r'pub fn (\w+)', signature)[1]
        actual = re.search(r'^\s*pub fn ' + name + r'\b[^\{]+', source, re.M)[0]
        def normalize(text):
            return re.sub(r'\s', '', text).replace(',)', ')')
        assert normalize(signature) == normalize(actual), name
        count += 1
print('Signatures:', count, 'match')
PY
```

The binding-document name comparison used for D6.7 (exit 0, each file prints `missing: []`):

```sh
python3 - <<'PY'
from pathlib import Path
import re
names = []
for path in Path('spec').glob('*.yaml'):
    if path.stem != 'plate':
        names += re.search(r'^items: \[(.*)\]', path.read_text(), re.M)[1].split(', ')
for filename in ('c-api', 'go', 'python', 'wasm'):
    path = Path('docs', filename + '.md')
    missing = [name for name in names if name not in path.read_text()]
    print(path, 'missing:', missing)
    assert not missing
PY
```

For D1.6, after the core build, this scratch executable printed `0.1.0` and the
comparison to the package version passed (exit 0):

```sh
python3 - <<'PY'
from pathlib import Path
import subprocess
import tomllib
args = ['rustc', '--edition=2024', '-', '--extern',
        'ricemath_plates_shells=target/debug/libricemath_plates_shells.rlib',
        '-o', 'target/sverif-version']
for folder in sorted({str(p.parent) for p in Path('target/debug').rglob('liblibm*.rlib')}):
    args += ['-L', 'dependency=' + folder]
subprocess.run(args, input='fn main() { println!("{}", ricemath_plates_shells::VERSION); }',
               text=True, check=True)
version = subprocess.check_output(['target/sverif-version'], text=True).strip()
assert version == tomllib.loads(Path('Cargo.toml').read_text())['package']['version']
print(version)
PY
```

D7.12 timing: `nice -n 10 cargo test --offline --locked -j 2 --tests` exited 0.
Every file passed with zero failed and zero ignored tests; execution times below are
Cargo's per-file times, excluding compilation. This row introduces no tests.

| Rust test file | Passed | Seconds |
|---|---:|---:|
| tests/annular.rs | 5 | 0.35 |
| tests/circular.rs | 3 | 0.24 |
| tests/circular_load.rs | 6 | 0.35 |
| tests/cylinder_edge.rs | 5 | 0.19 |
| tests/doc_examples.rs | 24 | 0.01 |
| tests/dome.rs | 10 | 0.44 |
| tests/levy.rs | 5 | 0.30 |
| tests/membrane.rs | 5 | 0.49 |
| tests/mutants_1_float_levy.rs | 2 | 0.16 |
| tests/mutants_2_float_levy.rs | 3 | 0.14 |
| tests/navier.rs | 6 | 0.36 |
| tests/plate.rs | 2 | 0.13 |
| tests/replay_guard.rs | 3 | 0.24 |
| tests/sverif.rs | 23 | 9.58 |
| tests/validation_report.rs | 2 | 3.66 |

The first gate attempt stopped at Go staticcheck because its default cache was read-only.
The retry uses environment variables only; no prerequisite or check was removed:

```sh
XDG_CACHE_HOME="$PWD/target/gate-cache" \
GOLANGCI_LINT_CACHE="$PWD/target/gate-cache/golangci-lint" \
nice -n 10 tools/gate.sh
```

Gate retry result: exit 0; final line `GATE GREEN`. All checks ran, including both
Rust feature modes, target builds, Go race/lint/cross-build checks, C examples,
11,130 Wasm fixture rows with equal native bits, 55 Python tests and 742 Perl tests.
Perl printed cleanup warnings but its six test files passed and the gate exited 0.

The additional Go example check, from go/, was
`nice -n 10 env GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOMAXPROCS=2 go test -run '^Example' -v ./...`:
ExampleCircularUniform, ExampleAnnularUniform, ExampleCircularPoint,
ExampleSphericalDomeWeight and Example_errors all passed; package time 0.006s.

R2-2 outcome: 31 targeted statements checked, 25 yes and 6 no; none remain SKIPPED.
The six no decisions are D1.8, D6.1, D6.3, D6.9, D7.4 and D7.9 (F4-F8).
The original work packets and D5 decisions are preserved; followups.md records the
remaining evidence and documentation work. The gate script was unchanged.

R3 recheck: F3 closed. Open: F4 to F8 (evidence and documentation gaps, no ignored tests) and F9 (grade B). Grade B.


## R3-3 recheck of D1.8, D6.1, D6.3, D6.9, D7.4 and D7.9

Head 2e053e3. Each check was repeated. Source changes need an owner row, so no source,
spec or PLAN.md text was changed; each statement keeps its finding. No ignored test was turned on.

| Id | Result | Repeated check and evidence |
|---|---|---|
| D1.8 | no (F4 kept) | READ `PROVENANCE.md` line 9: Timoshenko and Woinowsky-Krieger is listed with `read: none` and was not on the machine. No upstream function inventory exists in the repository, so completeness against it is still not established. |
| D6.1 | no (F6 kept) | `grep -rn -i "locator\|read: \|source:" src` prints no line: none of the 20 public functions (`grep -rn "^pub fn\|^    pub fn" src` gives 20) has a source/locator/read citation in its doc. |
| D6.3 | no (F6 kept) | `grep -rn -i "computes in\|caller's type\|in the caller" src` prints no line. Example: `src/circular.rs:40` still says only that the spec lists `f32` and `f64` and advises `f64` for large values. |
| D6.9 | no (F7 kept) | READ `PLAN.md:135-142` (Later, not 0.1): it still lists "the Python package" and "C ABI and WebAssembly" as later work, although these bindings exist. |
| D7.4 | no (F8 kept) | READ `tests/common/mod.rs:178,208-245`: fixture replay enforces `k >= 16` and `k * eps * scale` (route X adds `abs(x - o)`). Other bounds remain: `tests/validation_report.rs:234-235` uses relative 1e-6 (w) and 1e-3 (mx); `tests/levy.rs:74` uses relative 1e-6. |
| D7.9 | no (F5 kept) | `ls docs/mutants` gives only `1-float-levy.md`, `2-float-levy.md`, `capi-1-take.md`. `2-float-levy.md:1` records four equivalent misses; `capi-1-take.md:29-30` records one `fill` timeout. No report shows a sign or constant mutation killed in each of the 19 functions. |

R3-3 outcome: 6 statements rechecked, 0 yes, 6 no; F4 to F8 stay open. Grade unchanged.

SVERIF: B 2026-12-06 5246422

## R4 recheck (after the R3 fix rows)

Base 6c7dc60. All commands run from the repository root. No line of source, spec or PLAN.md changed.

| Check | Output |
|---|---|
| `cargo test --offline --test sverif` | 32 passed; 0 failed; 0 ignored |
| `go test -count=1 ./...` in go/ | ok, 3.169s |
| `python3 -I -c 'import mpmath,numpy'` | imports (mpmath 1.3.0, numpy 2.3.5); the committed fresh points were not regenerated |
| `cargo public-api --version` | `no such command`: stays SKIPPED (not installed); the API list is read from src/lib.rs |
| `bash tools/gate.sh` | last line `GATE GREEN` |
| `grep -rn '#\[ignore' tests src capi wasm` | no line (D7.5) |
| F4: `grep -n Timoshenko PROVENANCE.md` | line 9: `read: none`; no inventory |
| F5: `ls docs/mutants` | `1-float-levy.md`, `2-float-levy.md`, `3-float-levy.md`, `capi-1-take.md`. The third report lists the same four equivalent misses, its full sweep did not finish, and it covers float and levy only |
| F6: `grep -rn -i "locator\|read: \|source:" src` and `grep -rn -i "computes in\|caller's type\|in the caller" src` | no line for either; 20 public functions |
| F7: READ PLAN.md "Later (not 0.1)" (line 142) | still lists the Python package, C ABI and WebAssembly |
| F8: `grep -n '1e-6\|1e-3' tests/validation_report.rs tests/levy.rs` | validation_report.rs:234-235 and levy.rs:74 unchanged. Also `tests/sverif.rs::fresh_points_go_binding_within_scaled_bound_of_rust` uses `4096 * eps * scale`; the new row-bound test is stricter |

Outcome: F1 closed; D5.13 and D5.19 now yes; D5.8, D1.8, D6.1, D6.3, D6.9, D7.4 and D7.9 stay no
(F4 to F9, grade B each). No wrong value was found.

SVERIF: B 2026-12-08 6c7dc60


## Repair evidence for PLATES-SVERIF-FIX-OPEN-FINDINGS

The current repair record is `docs/sverif/followups.md`. No new grade is assigned.
F6 documents the original twenty functions, F8 specifies the identified convergence
bounds and removes the superseded loose Go comparison, and F9 drives the real Wasm
wrapper with all previously untested error kinds. The new regressions are
`scope_docs_state_citation_and_computation_type`, `convergence_bounds_have_spec_reasons`
and `wasm_wrapper_raises_each_injected_status_in_both_types` in `tests/sverif.rs`.
The documentation regression failed before repair and passes afterward.

F5 has a bounded sign/gain sensitivity generator, `tools/sverif/mutation_scope.py`;
its generated evidence is `docs/mutants/sverif-scope.md`. This does not claim an
exhaustive internal mutation sweep. Existing equivalent-mutant and C timeout
explanations remain in their original reports.

F4 cannot be closed without the unavailable upstream inventory. F7 cannot be
closed within this packet: PLAN.md is outside its allowed paths and its edit
requires a task naming that file. These are explicit limits, not successful checks.
All historical tables above retain the outcomes of their original runs.

Focused standard-mode validation: 37 SVERIF, 5 Levy and 2 validation-report tests
pass, with no ignored or failed tests. No fixture, production formula or numerical
result changed. The session requires the factory to run the whole gate, so no
new full-gate pass is claimed here.

Final bounded mutation command exited 0: `Scope mutation proof: 38 caught,
0 missed, 0 timeouts`. Each of the nineteen operations has both a sign and gain
mutation caught by both fresh-point precision tests. The generated table is
`docs/mutants/sverif-scope.md`.

Additional focused evidence: 62 Rust doctests and thirteen bibliography generator
checks pass. The generator's explicit-citation regression fails against the base
implementation. The 37/5/2 focused Rust suites also pass without default features.
Focused Clippy, Ruff, formatting, fixture integrity, spec consistency, bibliography
consistency and lint self-tests pass. The intentional compatibility-output helper
ignore is explained in followups.md; no ignored finding regression was left hidden.

## R5 recheck after the last fixes (2026-12-31)

Each result below comes from a command run in this recheck, not from the word `repaired`.

| Finding / statements | Command or comparison | Result | Status |
|---|---|---|---|
| F4 / D1.8 | Compare the specs with the upstream book inventory | No inventory in the repository and none may be fetched; `read: none` stays in the specs | Open, limit, grade B |
| F5 / D7.9 | `python3 -I tools/sverif/mutation_scope.py` | `Scope mutation proof: 38 caught, 0 missed, 0 timeouts`; the tree stayed unchanged | Closed for the sign/constant criterion |
| F6 / D6.1, D6.3 | `cargo test --offline --locked -j 2 --test sverif` (test `scope_docs_state_citation_and_computation_type`) | 37 passed, 0 failed, 0 ignored; `tools/lint/check_fn_docs.py`: 59 public functions ok | Closed |
| F7 / D6.9 | `grep -n "C ABI and WebAssembly" PLAN.md` | PLAN.md line 144 still lists C ABI and WebAssembly as later work, while rows WASM-1 to -4 and PYTHON-1 to -4 are in the table | Open, limit, grade B |
| F8 / D7.4 | `cargo test --offline --locked -j 2 --test levy --test validation_report`; `tools/check_specs.py` | 5 and 2 passed; 15 specs consistent | Closed |
| F9 / D5.8 | `cargo test --offline --locked -j 2 --test sverif` (test `wasm_wrapper_raises_each_injected_status_in_both_types`) | Passed in the 37 | Closed |
| Skipped oracle draw | `fresh_points_f32`, `fresh_points_f64` in the same run | Both passed | Closed |
| `cargo public-api` skipped | Not installed; optional tool, no claim made | Not run | Limit, no grade effect |

Also: `tools/check_fixtures.py`: 5 files match the manifest. No code was changed.
F4 needs a source that we may not use. F7 needs a task that names PLAN.md (AGENTS.md
reserves that file). Both keep grade B. The whole gate is not run in this session;
no GATE GREEN claim is made here.

SVERIF: B 2026-12-31 f803cdd
