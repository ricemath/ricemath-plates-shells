Previously not caught: 1; killed by this row: 1; equivalent: 0.

| Location (current source) | Mutation | Result and checkable reason |
| --- | --- | --- |
| `capi/src/lib.rs:196`, `<impl Take for i32>::take` (original report: line 151) | Delete match arm `1 => Ok(Edge::Clamped)` | Killed by `clamped_edge_f64` and `clamped_edge_f32` in `capi/tests/mutants_1_take.rs`: deleting this arm sends the valid C edge value `1` to the invalid-input arm instead of returning success with the core clamped result. |

No equivalent mutants are claimed.

| Timeout location (current source) | Mutation | Loop limit |
| --- | --- | --- |
| `capi/src/lib.rs:143`, `fill` (original report: line 98) | Delete `!` in `while !text.is_char_boundary(n)` | No limit in the mutated loop: with an ASCII text `n` starts on a character boundary, decreases to zero by `saturating_sub(1)`, and remains zero forever because zero is always a character boundary. |

The real loop terminates because it decrements only while the index is inside a
UTF-8 character and zero is a boundary. Production code is unchanged. The
mutation runner reproduces the timeout with its automatic 20-second test limit.
The additional text test checks exact-capacity ASCII and multibyte truncation,
including the final nul of both fixed-size detail buffers.

Validation uses cargo-mutants 27.1.0. The first full run tested 33 mutants:
21 caught, 11 unviable, one timeout, and no MISSED mutants. The listed edge
mutation is caught; focused and final rerun results are recorded below.

The focused run restricted to `--test mutants_1_take` caught both the edge-arm
deletion and `capi/src/lib.rs:151:49`, deletion of the detail's `code` field.
An initial focused run missed the latter; asserting the literal error return
code also equals `detail.code` caught it on rerun. It is not equivalent: the
mutation leaves a zero detail code for a nonzero error return.

The final full run again tested 33 mutants: 21 caught, 11 unviable, one
`fill` timeout, and no MISSED mutants. Its exit status is 3 because the timeout
remains; production code was deliberately left unchanged as this row requires.

`tools/gate.sh` exited 0 with final line `GATE GREEN`, including workspace
and no_std tests, lint checks, Go checks, and the C99 smoke test (702 checks).
Cache directories were placed under `target/` with environment variables because
the default staticcheck cache is read-only. All four new tests passed in 0.00 s.
