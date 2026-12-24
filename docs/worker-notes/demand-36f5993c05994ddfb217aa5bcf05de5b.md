Plan: add series_sum_aitken, series_sum_st to r/, wasm/, excel/ following existing series_sum_* functions; tests vs fixtures; docs.
R: C_rm_series added in rm_call.c, functions.R, NAMESPACE; next: R test, run r/tools/check.sh; wasm/excel blocked by owner deferral R5(f) + guard test
R: C_rm_series added; next test+docs; wasm/excel blocked by deferral R5(f) and guard test tests/convergence_bindings.rs
