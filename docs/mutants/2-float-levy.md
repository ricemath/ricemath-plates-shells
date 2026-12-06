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
