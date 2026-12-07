# demand-daa3677c1c9e482bbd7c61e3925e3bdf
Task PLATES-CROSS-1-SVERIF: bindings::negative_radius_is_rejected_by_all_four_bindings fails under cross targets at tests/sverif.rs:922 (go probe).
Plan: read the test, find why the go probe fails under --target (likely builds a cdylib for the cross target and links host go against it), fix in tests/sverif.rs.
- 2026-12-07T23:50:52Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-daa3677c1c9e482bbd7c61e3925e3bdf.md.
- Cause hypothesis: cross runner has a reduced env (timeout not found => stripped PATH); go needs HOME/XDG_CACHE_HOME for GOCACHE/GOPATH. Test passes under qemu-s390x here with full env.
- Fix: go_probe sets GOCACHE/GOPATH into scratch when HOME etc. are absent; regression test strips HOME. Running it next.
- Confirmed: without fix, go says GOCACHE is not defined and neither XDG_CACHE_HOME nor HOME are defined. Fixed lint/format; running gate.
- 2026-12-07T23:53:53Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-daa3677c1c9e482bbd7c61e3925e3bdf.md, tests/sverif.rs.
- 2026-12-07T23:54:54Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-daa3677c1c9e482bbd7c61e3925e3bdf.md, tests/sverif.rs.
- 2026-12-07T23:55:54Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-daa3677c1c9e482bbd7c61e3925e3bdf.md, tests/sverif.rs.
- 2026-12-07T23:56:55Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-daa3677c1c9e482bbd7c61e3925e3bdf.md, tests/sverif.rs.
- Last: GATE GREEN; bindings tests pass on host and under qemu-s390x. Done.
