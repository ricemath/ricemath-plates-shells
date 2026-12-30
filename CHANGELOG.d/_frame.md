# Release notes

- Python: declare all compiled pyo3 module names in the type stub and check stub coverage without mypy.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page in preparation each, linked in the Languages line; the gate runs `kotlin/gate.sh`, `php/gate.sh`, `swift/gate.sh` and `vb/gate.sh` when they exist.
- Licences: `NOTICE` now holds the licence texts of each crate that a compiled package contains (written by `tools/third_party_notices.py --write`; the gate runs `--check`). `libm` is listed as MIT only. The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in its licence folder; the npm package and the C archive carry the same NOTICE (checked by the gate). `go/NOTICE` is a copy of the root file, checked by a Go test.

- CI: the Alpine (musl) job gives cargo its `--config` value with double quotes (`patch.crates-io.ricemath-core.path="vendor/generated/num-core"`); the job script holds no single quote, so the shell no longer removes the quotes of the path. The gate test `tests/alpine_job_config_quote.rs` checks both.

- Package tests: `tools/gate.sh` and `release-ci.yml` now run the tests of the unpacked crate package (the gate with no python3, node or git on PATH). Tests of the repository itself (`check_pages_android`, `convergence_bindings`, `validation_report_coverage`, with `tool_present`, the sverif data, the bibliography test, `gate-neon.mjs`, `c-archives` and `data/plain_api.txt`) are left out of the package; they still run in `tools/gate.sh` on the repository.
- Python source package: `python/pyo3/Cargo.toml` names `ricemath-core` as a path dependency on `vendor/generated/num-core`, so the package made by `maturin sdist` holds that crate and a user can build it from an empty folder. The gate and the sdist job no longer copy the crate into the package after it is made.
- Source package check (`tools/python/sdist_install_check.sh`): the package is unpacked in its own empty folder, the check fails unless `vendor/generated/num-core/Cargo.toml` is in it, and the package is built and installed from there with no file copied in.
- Gate: the Ada steps put `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH, so gnatcheck runs where it is installed; `ada/gnatcheck.rules` uses the four rules `Goto_Statements`, `Abort_Statements`, `Recursive_Subprograms` and `Metrics_Cyclomatic_Complexity:20` (the old name `Goto` was unknown); the rules file is passed by absolute path; a missing AUnit is an error when gprbuild is found; `/usr/share/gpr` is added to `GPR_PROJECT_PATH`. Hand proof: a planted `goto` in `ricemath_plates_shells-annular.adb` gave `gnatcheck` exit 1 and `ricemath_plates_shells-annular.adb:32:07: goto statement`; the file was restored.
- Rust API change (for release 0.2.0; the package version is not changed): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field` and `Fraction` in `uncertain` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value can go into any ricemath library. `Measured::new` now gives the shared `num_core::measured::UncertainError`; `?` changes it into the `UncertainError` of this library with the same texts. `Measured::value` and `Measured::std_dev` take `&self`. No result, warning or error text changes.

- Gate: when the Ada gnatcheck step fails, it prints each finding (file, line, column and rule) from `gnatcheck.out`, or its output and the path it looked for, and it no longer prints findings of an earlier run.
- Add `circular_offcentre` to Go (`CircularOffcentre`), Ada (`Circular_Offcentre`), WebAssembly/JavaScript (`circularOffcentre`) and the Excel add-in (`PLATESSHELLS.CIRCULAR_OFFCENTRE`).
- Add `circular_offcentre` (a round plate under one force away from the centre) to the C library, C#, Java, Python, MATLAB/Octave, Perl, R, Fortran, COBOL and the Excel XLL.
- Python: add a source package that builds with no built C library, and wheels for free-threaded Python 3.14t; both are built by `wheels.yml` as `extra-` artifacts and are not on PyPI.
- C release: add the archive for Windows on ARM64 and level archives for x86-64-v3 and x86-64-v4 (Linux and Windows); each level build is replayed against the baseline results.
- Fortran: add `series_sum_st` and `series_sum_aitken` with a `bind(c)` term function; COBOL names them as not callable.
- R: add `series_sum_st` and `series_sum_aitken` with an R function as the term; an error in the term is raised after the C call returns. JavaScript and Excel stay deferred (owner rule R5(f)).
- Add expanded annular and Levy plate loads to C, Java, Python, MATLAB/Octave, WebAssembly/JavaScript and Excel.
- Add Java overloads with `Measured` arguments and `Propagate` methods for numbers with an uncertainty; plain Java calls do not change.
- Add MATLAB/Octave calls with struct arguments (`value`, `std_dev`) for numbers with an uncertainty; plain MATLAB calls do not change.
- Add C# overloads with `Measured` arguments and `Propagate` methods for numbers with an uncertainty; plain C# calls do not change.
- Add Go functions with the suffix U and Propagate that take and return numbers with an uncertainty.

This file lists what is new for a user of `ricemath-plates-shells` in each release.

- Perl, R, Fortran and the Excel XLL: add the five expanded plate-load functions, with checked examples; Perl and Fortran also supply float forms.

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Python: declare all compiled pyo3 module names in the type stub and check stub coverage without mypy.

- C archives: the shared library now names itself by its install location (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program finds it next to where it is installed and not in the build folder of the maker.
- Wheels: every wheel job stages LICENSE-MIT, LICENSE-APACHE and NOTICE into the wheel (`tools/python/stage_licences.sh`) and checks each wheel for them before the upload (`tools/python/check_wheel_licences.py`); `tests/wheel_licences.rs` refuses a workflow step without them.
- CI: the GitHub gate workflow runs on push only to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on the developer's computer before merge.
- Kotlin (under construction): the page now says the package runs on Java 22 or later on a desktop or server, and not on Android. `tools/check_pages.py` fails a user page that promises Android.
Ada: the package `Ricemath_Plates_Shells.Uncertain` has functions with the plain names that take `Measured` numbers (value, `Std_Dev`) and give an `Uncertain_Result` with notes and a gradient. Plain Ada calls do not change.

C: the optional header `ricemath_platesshells_uncertain.h` adds `_u`, `_f32_u` and `_propagate` functions for numbers with an uncertainty. The plain header and the plain calls do not change.
COBOL: the copybook `RMPSUNC.cpy` (entries that end in `-U`) and the example `example_u.cob` call the `_propagate` functions for numbers with an uncertainty. A test replays `tests/data/uncertain_reference.tsv`. Plain calls do not change.


Rust: `circular_offcentre` is new: a solid circular plate (simply supported or clamped edge) under a point force away from the centre, with deflection and moments.

- Perl: add double-only `series_sum_st` and `series_sum_aitken` with safe callbacks and checked examples.

Ada: the series helpers `Series_Sum_St` and `Series_Sum_Aitken` are new, in the generic package `Ricemath_Plates_Shells.Convergence`, with the same rules and errors as Rust.

COBOL: `annular_uniform_edges`, `annular_ring`, `levy_edges_uniform`, `levy_edges_hydrostatic` and `levy_edges_point` are now documented and tested through the C library, with a replay of `tests/data/annular_edges.tsv` and `tests/data/levy_edges.tsv` and one invalid input for each.

Rust library only: `levy_edges_uniform`, `levy_edges_hydrostatic` and `levy_edges_point` (with `LevyEdge`) give the Levy series of a rectangular plate with free, clamped or simply supported edges `y = +-b/2` under a uniform, a linear or a point load.
- Add Rust annular uniform and ring loads with independent supported, clamped, guided and free edges.

MATLAB and Octave: added `series_sum_st` and `series_sum_aitken` with function handles, deferred callback errors, and nested calls.

The optional `simd` feature uses AVX2 for sphere and cylinder pressure batches on supported x86-64 processors with `std`. On ARM64 it uses NEON, with or without `std`. Other builds use scalar kernels. Results keep the scalar bits.

Rust library only: the batch functions `sphere_pressure_batch` and `cylinder_pressure_batch` take slices and give one result for each lane, with the same bits as the scalar function. The other languages do not have them.

## 0.1.2 (2026-12-14)

Rust crate `ricemath-plates-shells` and Python package `pyrmathplatesshells`.

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## 0.1.1 (2026-12-08)

Rust crate `ricemath-plates-shells` on crates.io. The Python package `pyrmathplatesshells` on PyPI and the JavaScript package `@ricemath/plates-shells` on npm have the version 0.1.1 from 2026-12-12.

- The library now has a C interface. It has 41 exported functions, error details, and an example that you can link in a static or a shared way.
- The Python package wraps the C library. It has a documented example.
- The JavaScript and TypeScript package wraps a WebAssembly module. It has type definitions and a documented Node example.
- The Perl module and the Go package are in the repository. Build them from a checkout, as `docs/perl.md` and `docs/go.md` show. They are not in a package registry.

## 0.1.0 (2026-12-08)

First release of the Rust crate on crates.io.

- Plates: `circular_uniform`, `circular_point` and `circular_patch` for solid round plates. `annular_uniform` and `annular_inner_load` for ring plates.
- Rectangular plates: `navier_uniform`, `navier_patch` and `navier_point` (four simply supported edges), and `levy_simply_supported` and `levy_clamped`.
- Shells under inner pressure: `sphere_pressure`, `cylinder_pressure`, `cone_pressure`, `ellipsoid_pressure` and `torus_pressure`.
- Domes and roofs: `spherical_dome_weight`, `spherical_dome_snow` and `conical_roof_weight`.
- Cylinder wall: `cylinder_edge` for the bending near the end of a long thin cylinder.
- Shared types: `Plate` (Young's modulus, thickness, Poisson's ratio and the flexural rigidity), `Edge` (simply supported or clamped) and `Error`. All functions work with `f32` and `f64`.
- Validation report: `docs/validation-report.json` lists the largest measured difference of each function to a high-precision reference, for `f32` and `f64`.
- The only dependency of the library is `libm`.
- Ada page: names the C library and the package Ricemath_Plates_Shells.Uncertain (13 C imports); gate check tools/check_ada_c_library.py.
- Alpine job: the crate list is set with `set --` and a one-file check, as sh knows it (no bash array). Test tests/alpine_job_sh.rs runs sh -n on the script.
