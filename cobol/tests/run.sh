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
cobc -x -Wall -fstatic-call -I cobol/copybooks -o "$out/example_u" cobol/examples/example_u.cob \
  target/release/libricemath_plates_shells_capi.a -lm -ldl -lpthread
"$out/example_u"
cobc -x -Wall -fstatic-call -I cobol/copybooks -o "$out/replay_uncertain" cobol/tests/replay_uncertain.cob cobol/tests/shim.c \
  target/release/libricemath_plates_shells_capi.a -lm -ldl -lpthread
"$out/replay_uncertain" tests/data/uncertain_reference.tsv
cobc -x -Wall -fstatic-call -I cobol/copybooks -o "$out/replay_offcentre" cobol/tests/replay_offcentre.cob cobol/tests/shim.c \
  target/release/libricemath_plates_shells_capi.a -lm -ldl -lpthread
"$out/replay_offcentre" tests/data/circular_offcentre.tsv
