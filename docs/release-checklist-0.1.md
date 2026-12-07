# Release checklist 0.1 for the owner

This row publishes nothing. `Cargo.toml` has `version = "0.1.0"` and still has `publish = false`.

## Owner steps for the first publish

1. Remove the line `publish = false` (and its comment) from `Cargo.toml`.
2. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and read the file list.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Tag the release: `git tag v0.1.0`, then push the tag.

## Files in the package

The list below comes from `git ls-files`, not from `cargo package --list --allow-dirty`: the
session that wrote this file could not run that command (it needs approval that the session cannot
get). `Cargo.toml` has no `include` or `exclude` key, so cargo packs the files that git tracks, plus the
generated `Cargo.toml.orig` and `.cargo_vcs_info.json`. Run step 3 and compare before you publish.

- `.cargo/config.toml`, `.gitignore`, `AGENTS.md`, `CHANGELOG.md`, `CITATION.cff`, `CLAUDE.md`
- `Cargo.lock`, `Cargo.toml`, `LICENSE-APACHE`, `LICENSE-MIT`, `NOTICE`, `PLAN.md`, `PROVENANCE.md`
- `README.md`, `deny.toml`, `rust-toolchain.toml`
- `docs/metadata.toml`, `docs/validation-report.json`, `docs/release-checklist-0.1.md`
- `spec/`: `annular.yaml`, `circular.yaml`, `circular_load.yaml`, `cylinder_edge.yaml`, `dome.yaml`,
  `levy.yaml`, `membrane.yaml`, `navier.yaml`, `plate.yaml`
- `src/`: `annular.rs`, `circular.rs`, `circular_load.rs`, `cylinder_edge.rs`, `dome.rs`, `error.rs`,
  `float.rs`, `levy.rs`, `lib.rs`, `membrane.rs`, `navier.rs`, `plate.rs`
- `tests/`: `annular.rs`, `circular.rs`, `circular_load.rs`, `common/mod.rs`, `cylinder_edge.rs`,
  `doc_examples.rs`, `dome.rs`, `levy.rs`, `membrane.rs`, `navier.rs`, `plate.rs`, `replay_guard.rs`,
  `validation_report.rs`
- `tests/fixtures/`: `MANIFEST`, `cases.tsv`, `cases_f32.tsv`
- `tools/`: `check_fixtures.py`, `check_specs.py`, `gate.sh`, `lint/` (7 files), `oracle/` (4 files)

`tests/fixtures/` is in the package, and so is `tools/`. The fixture files are about 1.5 MB. The owner
decides whether the package holds them; to leave them out, add an `exclude` list to `Cargo.toml` (that
also needs the tests that read them to be left out or to skip). The README links to `docs/guide/*.md`;
those files are not tracked in git, so check these links before you publish.

## crates.io package

`Cargo.toml` now has an `include` list, so the section above ("Files in the package") is out of date:
`tools/`, `AGENTS.md`, `deny.toml` and the Go, Perl and Python folders are no longer packed. The gate
step `crates.io package: file list and size` checks the list and the size. Its output line:

    crates.io package: 67 files, archive 388119 bytes

Extra paths in `include` (after `/Cargo.toml`), and the test that reads each:

- `/docs/guide/*.md`: `tests/doc_examples.rs` (`readme_task_groups_have_indexed_guides`,
  `guide_blocks_match_runnable_tests`, `readme_and_guide_links_resolve`).
- `/docs/validation-report.json`: `tests/validation_report.rs` (it compares the report), and the guide
  links that `readme_and_guide_links_resolve` checks.
- `/docs/c-api.md`, `/docs/go.md`, `/docs/perl.md`, `/docs/python.md`, `/docs/wasm.md`: README links
  that `readme_and_guide_links_resolve` checks.
- `/PLAN.md`, `/spec/*.yaml`: guide page links that `readme_and_guide_links_resolve` checks.

Trusted publishing, after the first publish by hand:

1. crates.io: open the crate settings, Trusted Publishing, add GitHub with repository
   `ricemath/ricemath-plates-shells-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: repository settings, Environments, add the environment `crates-io` with required reviewers.
3. A later version: set `version` in `Cargo.toml`, run the gate, push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` checks, then publishes only when that version is not on crates.io.

Proof in a copy of the packed folder (step 7 of the row):

- `cargo package --allow-dirty --offline`: not run. The session that wrote this section could not
  run `cargo` outside `tools/gate.sh` (each call needs approval that the session cannot get).
- `cargo test --offline` in a copy of `target/package/ricemath-plates-shells-0.1.0/`: not run.
- Known result before the run: `tests/sverif.rs`, test `bindings::negative_radius_is_rejected_by_all_four_bindings`
  and `bindings::live_wasm_status_kinds_and_failures`, build `-p ricemath-plates-shells-capi` and reads
  `capi/`, `wasm/`, `python/` and `go/` through `CARGO_MANIFEST_DIR`. The packed crate has no workspace
  and none of these folders, so this test fails in the copy. The row does not allow these folders in
  the package and does not allow a test change; the owner decides (for example: skip the module when
  `capi/` is missing, or exclude `tests/sverif.rs`).
- Owner: run both commands by hand, then write their last lines here.

## Open points of PLAN.md ("Not measured or not done in the seed")

- The fixtures of the stub items were checked against a float mirror (numpy), not against Rust code. The
  rows of 0.1 now pass them, but the mirror itself is not a Rust check.
- The mirror uses the C library of the host; the crate uses `libm`.
- Route X exists for the Navier series only.
- Route S of the Levy series runs for `terms <= 41` and the f64 file only; route S of the Navier series
  runs for the f64 file only.
- No comparison with the tables of Timoshenko and Woinowsky-Krieger (book not read).
- The MSRV (1.85) is declared, but no 1.85 toolchain build was made.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.

## Owner decisions (the six adjustments to the plan row STRUCT-5)

1. The book of Timoshenko and Woinowsky-Krieger was not read (`read: none`); every formula comes from the
   mathematics and two independent mpmath routes.
2. The series functions take `terms` from the caller and give the partial sum; no convergence rule in 0.1.
3. Levy series: uniform load only; the two other edges both simply supported or both clamped.
4. Circular plates: central (axisymmetric) loads only; the annular plate has a free inner edge.
5. Shells: membrane theory for pressure, weight and snow, and the edge bending of a long cylinder. No
   general shell bending, buckling, vibration, orthotropic plates or large deflections.
6. Pure mechanics only (owner decision D13): no factor, clause, table or limit of a design code.

The owner can change each one.
