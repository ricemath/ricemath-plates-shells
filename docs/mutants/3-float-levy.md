Previously uncaught: 4; killed by this row: 0; equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| `src/float.rs:119:29`, `f64_to_f32` | first `\|` to `^` | `0x7f80_0000` sets only bits 23–30 and `fraction >> 29` of a 52-bit fraction sets only bits 0–22, so the operands share no set bit and OR equals XOR. |
| `src/float.rs:124:48`, `f64_to_f32` | `\|` to `^` | `fraction` is masked with `0x000f_ffff_ffff_ffff`, so bit 52 is always clear and `fraction \| (1 << 52)` equals `fraction ^ (1 << 52)`. |
| `src/float.rs:128:42`, `f64_to_f32` | `\|` to `^` | `sign` sets only bit 31, and every arm of `magnitude` is at most `0x7fff_ffff` (the NaN arm is `0x7fff_ffff` at most, and normal rounding carries at most to `0x7f80_0000`), so OR equals XOR. |
| `src/levy.rs:219:46`, `levy` | `* sg` to `/ sg` | `sg` is set at `src/levy.rs:177` to exactly `1` or `-1`, and IEEE 754 multiplication and division by ±1 give the same bits for every operand. |

These are the same four mutants that `docs/mutants/2-float-levy.md` lists as equivalent;
no test can kill them, so this row adds no killing test and changes no line of `src/`.
No location shows a fault in the real code.

`tests/mutants_3_float_levy.rs` pins the code facts above at their boundaries, so a later
change that breaks one of them is seen:

- `narrowing_matches_exact_rounding_at_branch_edges`: signed zeros, ties at 2^-150, the
  smallest and largest binary32 subnormals, the halfway point to 2^-126, the largest finite
  binary32 and the halfway point above it with both signs. The oracle parses the exact
  800-digit decimal of each binary64 value as `f32`; no fixture value is typed.
- `levy_twisting_moment_changes_sign_exactly_with_y`: for both edge kinds and both float
  types, `w`, `mx` and `my` at `-y` are bit-equal to those at `y` and `mxy` changes only its
  sign, at interior points and on the edge `y = b / 2`.

Validation with cargo-mutants 27.1.0 (`-f src/float.rs -f src/levy.rs --no-shuffle -j 4`):

- The full sweep found 278 mutants and passed the unmutated baseline (46 s of tests), but it
  could not finish in this session and was stopped.
- A focused run with `--re` on the four listed locations tested 8 mutants: 4 caught and 4
  missed. The 4 missed are exactly the four rows of the table above; there were no timeouts.
- `tools/gate.sh` exited 0 with the last line `GATE GREEN`. The two new tests run in under
  0.01 s.
