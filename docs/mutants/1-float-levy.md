Previously uncaught: 2; killed by this row: 1; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `src/levy.rs:219:46`, `levy` (originally line 189) | `* sg` to `/ sg` in the twist accumulation | `sg` is exactly `+1` or `-1`, so multiplication and division by it give the same floating-point value and sign, including signed zero and infinity, with NaN remaining NaN. |

The Float mutant at `src/float.rs:103:56` changes the upper branch bound
from `Self::TWO * y` to `Self::TWO + y`. With `y = 3 * 2^60` for `f64` or `3 * 2^30` for `f32` and the next
representable value above it, `y + 2` rounds to `y`, incorrectly selecting
the quotient logarithm.
The quotient rounds before the logarithm, losing relative accuracy.

`tests/mutants_1_float_levy.rs::ln_ratio_retains_one_ulp_increment_at_nonunit_scale`
checks result bits for both `f32` and `f64`. Its reference follows from the exact
ratio `1 + 2 * epsilon / 3`, evaluated through `libm::log1p` or `libm::log1pf`.
The test does not reproduce the branch or subtract the two inputs.

`tests/mutants_1_float_levy.rs::levy_clamped_fixture_replay` also replays the
existing generated clamped Levy fixtures for both types.

Validation with cargo-mutants 27.1.0, using
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-plates-shells -f src/float.rs -f src/levy.rs --no-shuffle -j 4 -o target/mutants-float-levy`:

- Before: 226 tested, 198 caught, 2 missed, 26 unviable, no timeouts.
- After: 226 tested, 199 caught, 1 missed, 26 unviable, no timeouts.
- The sole remaining `MISSED` is the equivalent Levy mutation in the table.
- A focused run of the Float mutation also reports it caught.
- Both new tests pass in standard and no-default-features builds; the focused
  test file finishes in under one second.
- `tools/gate.sh` exits 0 with final line `GATE GREEN`, with
  `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` directed under `target/gate-cache`
  because the default staticcheck cache is read-only.
