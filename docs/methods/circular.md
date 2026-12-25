# Methods: circular

## circular_uniform

Calculates `[w, slope, mr, mt, qr]` at the radius `r` of a solid circular plate of radius `a` under the uniform pressure `q`, with a clamped or simply supported edge. `w` is a length, `slope = dw/dr` has no unit, `mr` and `mt` are moments per length, `qr` is a force per length.

Equations, with `s = (a - r)(a + r)`, `D = plate.d`:

- clamped: `w = q s^2 / (64 D)`, `slope = -q r s / (16 D)`, `mr = q ((3 + nu) s - 2 a^2) / 16`, `mt = q ((1 + 3 nu) s - 2 nu a^2) / 16`.
- simply supported: `w = q s (4 a^2 / (1 + nu) + s) / (64 D)`, `slope = -q r (2 a^2 / (1 + nu) + s) / (16 D)`, `mr = q (3 + nu) s / 16`, `mt = q (2 (1 - nu) a^2 + (1 + 3 nu) s) / 16`.
- both: `qr = -q r / 2`.

The moments are `Mr = -D (w'' + nu w' / r)` and `Mt = -D (w' / r + nu w'')`. The code writes `a^2 - r^2` as `s` so the value near the edge is exact. Range: `a` finite and > 0, `q` finite, `r` in `[0, a]`, and `a^2` and `q a^4 / D` finite in the type. Errors: `InvalidInput` for `a`, `q`, `r`.

Source: the closed forms were derived from the axisymmetric plate equation `D (1/r) d/dr (r d/dr ((1/r) d/dr (r w'))) = q` and checked against a high-precision numerical solution. No text was read and the derivation is not written out in full here. Open gap.
