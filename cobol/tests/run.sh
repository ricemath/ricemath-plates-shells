#!/usr/bin/env bash
# Build the COBOL replay over the static C library and run it on the fixture file.
# Needs cobc (GnuCOBOL 3 or later) and target/release/libricemath_plates_shells_capi.a.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/cobol
mkdir -p "$out"
cobc -x -Wall -fstatic-call -I cobol/copybooks -o "$out/replay" cobol/tests/replay.cob cobol/tests/shim.c \
  target/release/libricemath_plates_shells_capi.a -lm -ldl -lpthread
"$out/replay" tests/fixtures/cases.tsv
cobc -x -Wall -fstatic-call -I cobol/copybooks -o "$out/example" cobol/examples/example.cob \
  target/release/libricemath_plates_shells_capi.a -lm -ldl -lpthread
"$out/example"
cobc -x -Wall -fstatic-call -I cobol/copybooks -o "$out/replay_edges" cobol/tests/replay_edges.cob cobol/tests/shim.c \
  target/release/libricemath_plates_shells_capi.a -lm -ldl -lpthread
"$out/replay_edges" "tests/data/annular_edges.tsv tests/data/levy_edges.tsv"
