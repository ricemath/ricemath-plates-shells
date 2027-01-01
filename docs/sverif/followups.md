# Independent-check finding repairs

This records repairs and repository limits; it assigns no verification grade.
Historical assessments remain in `report.md`. Commands run from the repository root.
The original check covers nineteen operations plus `Plate::new`; newer APIs are not
silently included in that historical inventory.

| Finding / statements | Disposition | Proof or repository limit |
|---|---|---|
| F4 / D1.8 | Not repaired: cannot close in this repository | The upstream book and its topic inventory are absent. The spec citations remain `read: none`, locator `missing`; no book topic or locator is invented. Neither oracle values nor a scan of the public API proves completeness against an unavailable book. An owner-supplied, legally usable topic inventory is required for that comparison. |
| F5 / D7.9 | Repaired for the stated sign/constant criterion | `python3 -I tools/sverif/mutation_scope.py --write` generates `docs/mutants/sverif-scope.md`: an unmutated baseline passes, then 38 isolated sign/gain mutants across all nineteen operations each fail both `fresh_points_f32` and `fresh_points_f64`. Each mutant must compile and run, so a build failure cannot count as caught. This bounded sensitivity proof is not an exhaustive mutation score. |
| F6 / D6.1, D6.3 | Repaired | `cargo test --offline --locked -j 2 --test sverif scope_docs_state_citation_and_computation_type -- --exact` checks all twenty original function docs for Source, Locator, read, and caller-type arithmetic. It failed before repair on `circular_uniform: source`. All twenty docs now state missing/unread source limits and computation in f32 or f64, including intermediates. The existing untraced `navier_patch` formula gap stays explicit. |
| F7 / D6.9 | Not repaired: cannot close within the packet scope | `PLAN.md` Later still lists Python, C ABI and WebAssembly. The packet names no permission to edit PLAN.md; AGENTS.md reserves that file to a task naming it. This task therefore records the inconsistency without changing the plan. The completed bindings are documented in `docs/c-api.md`, `docs/python.md`, `docs/wasm.md` and README.md. A separately authorized PLAN.md documentation edit is required. |
| F8 / D7.4 | Repaired for the identified convergence and Go bounds | `spec/levy.yaml` and `spec/navier.yaml` now state the exact existing convergence bounds, geometry, partial-sum lengths and reasons. `convergence_bounds_have_spec_reasons` enforces their presence. `tests/levy.rs::long_plate_centre_approaches_strip_deflection` and `tests/validation_report.rs::navier_and_levy_agree_at_the_centre` pass. The superseded 4096-epsilon Go test is removed; `fresh_points_go_binding_within_row_bound_of_rust` alone compares Go with Rust at `k * eps * scale`. No fixture or test tolerance was enlarged. |
| F9 / D5.8 | Repaired | `tests/sverif.rs::wasm_wrapper_raises_each_injected_status_in_both_types` passes twelve probes: kinds 2, 3 and 4, both unencoded and with an argument-position byte, in f64 and f32. A stand-in module drives the real load/call/error path. Each probe requires PlatesShellsError, exact status, kind name, input and reason. The stand-in is confined to one Node child; the real module's live-status test remains. |

## SKIPPED statements and other no decisions

- The skipped upstream read is the same unresolved F4 inventory gap. No source is
  represented as read. No external download or paid-standard read was attempted.
- The skipped oracle draw in the initial definition document was completed by the
  earlier fresh-point task: `fresh_points_f32` and `fresh_points_f64` replay the
  generated independent points. Their committed provenance names
  `tools/sverif/fresh_points.py`; no numerical expectation was typed or copied from
  the crate. Both tests pass again in this repair run. Regeneration is unnecessary
  for documentation and binding-error-path repairs.
- `cargo public-api` was historically SKIPPED because it was not installed. It is
  an optional inventory tool, not a numerical route. The scope compile calls,
  source declarations, spec check and number-form inventory provide the local
  API checks; absence of this tool is not claimed as a successful execution.
- The no decisions D1.8, D5.8, D6.1, D6.3, D6.9, D7.4 and D7.9 map to the rows above.
  Historical no/SKIPPED records in report.md and dod.md describe their original
  runs; they are not deleted or rewritten as if those runs had passed.
- No ignored finding regression needs enabling. The current checkout has one
  intentionally ignored helper, `tests/plain_api_unchanged.rs::dump_plain_api`:
  it emits compatibility pins for `tools/oracle/gen_plain_api.py`, which invokes
  it with `--ignored`. It is an output generator, not a hidden correctness test;
  removing its marker alone would break that generator. It remains outside the
  finding repairs, with its explicit reason. This repair adds no ignore or lint
  exception.
- The old C `fill` mutation timeout already has a reason in
  `docs/mutants/capi-1-take.md`: deleting the boundary predicate causes an endless
  loop at zero. The four equivalent float/Levy mutants have bit-level/sign reasons
  in `docs/mutants/3-float-levy.md`. They are not unexplained misses or new repairs.

## Focused validation

`cargo test --offline --locked -j 2 --test sverif --test levy --test validation_report`:
37, 5 and 2 passed respectively, zero failed or ignored; per-file test times
35.05 s, 0.17 s and 2.57 s. New documentation and status probes run in under one second.
`tools/check_specs.py`, `tools/lint/check_fn_docs.py` and `tools/check_fixtures.py`
also pass. The bibliography generator has thirteen standard-library regression checks;
its new explicit-field check fails against the base generator and passes after repair.
All 62 Rust doc examples pass, and the same 37/5/2 focused suites also pass
without default features. Focused Clippy, Ruff and formatting checks pass.
The full project gate is reserved to factory merge tests by the session
instructions; this document does not claim a new GATE GREEN result.

## Author post-check repairs

All five Refurb findings in `tools/sverif/mutation_scope.py` are repaired:
FURB173 uses an environment union, and the four FURB109 sites iterate tuples.
`refurb tools/sverif/mutation_scope.py` reported all five findings before the
repair and exits zero afterward. Ruff check with
`tools/lint/ruff-baseline.toml` and Ruff format check also pass.
`cargo test --offline --locked -j 2 --test sverif fresh_points_f -- --test-threads=1`
passes both precision tests (two passed, zero failed or ignored).
A focused mocked subprocess check confirms that inherited environment values
survive, target and PATH overrides take precedence, an empty PATH is supported,
and the parent environment remains unchanged. The operation inventory still
contains nineteen entries. These changes preserve numerical results and do not
require regenerating the mutation report.
