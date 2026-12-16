# Worker notes demand-7dccc24299af49b5aecbf333dcbc5177
- Plan: the doc lists series_sum_st and series_sum_aitken as built (Rust only).
- Owner hint defers C and wasm for these two (rule R5(f)): add a doc line and a guard test that lists them as deferred and checks capi/wasm do not export them.
- Next: check capi/wasm layout and gate, then edit.
- Found C binding already built (capi + header + capi test). Wasm deferred per hint; doc line and tests/convergence_bindings.rs added. Next: run cargo test for these, then gate.
- gate failed only at cargo fmt (capi/convergence files); ran cargo fmt --all, rerunning gate.
- clippy: unsafe blocks lacked SAFETY comments in capi/src/convergence.rs; refactored. Rerunning gate.
