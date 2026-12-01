# CYLINDER-EDGE-BENDING

Write `cylinder_edge` from the operation order in `src/cylinder_edge.rs` (decaying edge solution), with replay and route P tests in `tests/cylinder_edge.rs`, then set `spec/cylinder_edge.yaml` to `implemented`.

No other files: the signature, check order (radius, m0, q0, x) and the float operation order are fixed by the stub so the fixture bounds stay valid. Tests first, so they fail while the function is missing.

- Next: add `tests/cylinder_edge.rs` and confirm it does not compile, then fill in the function.
