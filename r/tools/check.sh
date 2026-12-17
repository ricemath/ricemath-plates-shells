#!/usr/bin/env bash
# Build the C library, install the R package into a private library and run its tests.
# Run from the repository root. Needs Rscript, R and testthat (PATH or $HOME/.local/rlang/bin).
set -euo pipefail
cd "$(dirname "$0")/../.."
PATH="$HOME/.local/rlang/bin:$PATH"
lib="$PWD/target/r/lib"
mkdir -p "$lib"
cargo build --offline --locked -j 2 --release -p ricemath-plates-shells-capi
cargo run --offline --locked -j 2 --quiet -p ricemath-plates-shells-wasm --example fixture_results > target/r/fixture_results.tsv
export RICEMATH_PLATES_SHELLS_LIBDIR="$PWD/target/release"
R CMD INSTALL --no-docs -l "$lib" r
export R_LIBS="$lib"
export RICEMATH_PLATES_SHELLS_RESULTS="$PWD/target/r/fixture_results.tsv"
Rscript -e 'library(testthat); library(ricemathplatesshells); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
