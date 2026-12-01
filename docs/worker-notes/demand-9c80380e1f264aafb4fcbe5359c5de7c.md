Implement the five membrane pressure functions from the existing module contract.
Write replay and mechanics property tests first and confirm the missing API fails.
Keep fixture, shared API, and tooling files unchanged; change only the row files and this required note.
Run focused tests, no-default-feature tests, and the declared gate before finishing.
Read the stub, spec, seed example, and shared API; CodeGraph has zero indexed files, so used direct reads. Added replay counts and mechanics/error tests before implementation; next implement the exact operation order.
Confirmed the initial test failed with five unresolved imports. Implemented the exact formulas and ordered checks, added public examples, and changed only the spec status; all five focused tests now pass in 0.20 s. Running the full gate next.
- 2026-12-01T09:02:06Z launcher: about 60 s to the time limit of 40 minutes; 2344 s elapsed. Files changed so far: docs/worker-notes/demand-9c80380e1f264aafb4fcbe5359c5de7c.md, spec/membrane.yaml, src/membrane.rs, tests/membrane.rs.
Finished: tools/gate.sh exited 0 with GATE GREEN, including all default/no_std tests, Clippy, docs, fixture integrity, and thumbv7em-none-eabihf build. Compared against seed b8b6ef2: only the three membrane row files and this required note changed; no fixture or protected-file edits. No work remains.
