Plan: add series_sum_aitken, series_sum_st to r/, wasm/, excel/ following existing series_sum_* functions; tests vs fixtures; docs.
R: C_rm_series added in rm_call.c, functions.R, NAMESPACE; next: R test, run r/tools/check.sh; wasm/excel blocked by owner deferral R5(f) + guard test
R: C_rm_series added; next test+docs; wasm/excel blocked by deferral R5(f) and guard test tests/convergence_bindings.rs
- 2026-12-24T19:17:23Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: CHANGELOG.md, docs/expansion/x45-series-convergence-helper.md, docs/pages/functions.md, docs/worker-notes/demand-36f5993c05994ddfb217aa5bcf05de5b.md, r/NAMESPACE, r/R/functions.R, r/README.md, r/src/rm_call.c, r/tests/testthat/test-series.R.
