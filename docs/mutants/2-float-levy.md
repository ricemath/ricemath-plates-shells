Previously uncaught: 7; killed by this row: 3; equivalent: 4.

| Location | Mutation | Reason |
|---|---|---|
| `src/float.rs:119:29`, `f64_to_f32` | first `\|` to `^` | `fraction >> 29` occupies bits 0–22 and `0x7f80_0000` occupies bits 23–30, so OR and XOR join disjoint bits identically. |
| `src/float.rs:124:48`, `f64_to_f32` | `\|` to `^` | The fraction mask clears bit 52, so adding the implicit leading bit with OR or XOR gives the same significand. |
| `src/float.rs:128:42`, `f64_to_f32` | `\|` to `^` | `sign` occupies only bit 31 and every magnitude branch produces at most `0x7fff_ffff` (normal rounding reaches at most infinity), so the operands have no common set bit. |
| `src/levy.rs:219:46`, `levy` | `* sg` to `/ sg` | `sg` is exactly +1 or -1, so multiplying or dividing by it preserves the same value and sign, including signed zero, infinities and NaNs. |

The other three mutations are distinguished through the public `Float::from_f64`
API in `tests/mutants_2_float_levy.rs`:

- `src/float.rs:119:41`, `>>` to `<<`: the NaN test checks retained payload
  bits, including the first retained bit of a signaling NaN.
- `src/float.rs:119:48`, second `|` to `&`: the same test checks both
  infinities and NaNs, including quieting a payload below binary32 precision.
- `src/float.rs:120:9`, delete arm `1151..`: the overflow test checks finite
  binary64 values exactly at and above 2^128, with both signs, and the largest
  finite binary32 value as a finite control.

The expected conversion bits follow directly from the binary32 and binary64
representations; no fixture values were added or changed. The Levy replay uses
only the existing independent generated references for both float types.
No production code is changed.

Validation with cargo-mutants 27.1.0:

- The initial full sweep tested 278 mutations: 245 caught, the seven listed in
  this task missed, 26 unviable, and no timeouts.
- A focused post-change run of exactly those seven mutations, using
  `--re` to select their locations and `-- --test mutants_2_float_levy`,
  completed with three caught, four missed, no unviable mutations and no
  timeouts; all four misses are in the equivalence table above.
- The unmutated focused test file passed all three tests in 0.50 seconds;
  the gate also passed them in standard and no-default-features modes.
- Both runs of `tools/gate.sh` exited 0 with the final line `GATE GREEN`; writable cache
  directories were selected through environment variables under `target/`.
- The requested second full sweep was started, with test optimization selected
  through environment variables, but has not completed within this session;
  the focused seven-mutant run supplies direct evidence for every listed mutation.
