# Methods: circular

## circular_uniform

Calculates `[w, slope, mr, mt, qr]` at the radius `r` of a solid circular plate of radius `a` under the uniform pressure `q`, with a clamped or simply supported edge. `w` is a length, `slope = dw/dr` has no unit, `mr` and `mt` are moments per length, `qr` is a force per length.

Equations, with `s = (a - r)(a + r)`, `D = plate.d`:

- clamped: `w = q s^2 / (64 D)`, `slope = -q r s / (16 D)`, `mr = q ((3 + nu) s - 2 a^2) / 16`, `mt = q ((1 + 3 nu) s - 2 nu a^2) / 16`.
- simply supported: `w = q s (4 a^2 / (1 + nu) + s) / (64 D)`, `slope = -q r (2 a^2 / (1 + nu) + s) / (16 D)`, `mr = q (3 + nu) s / 16`, `mt = q (2 (1 - nu) a^2 + (1 + 3 nu) s) / 16`.
- both: `qr = -q r / 2`.

The moments are `Mr = -D (w'' + nu w' / r)` and `Mt = -D (w' / r + nu w'')`. The code writes `a^2 - r^2` as `s` so the value near the edge is exact. Range: `a` finite and > 0, `q` finite, `r` in `[0, a]`, and `a^2` and `q a^4 / D` finite in the type. Errors: `InvalidInput` for `a`, `q`, `r`.

**Derivation.** Put `v = w'` and `Lw = w'' + w'/r`. With positive
`w` along positive pressure, ring equilibrium is `2 pi r Qr = -q pi r^2`
and `Qr = -D (Lw)'`; hence `(Lw)' = q r/(2D)`. Integrating gives
`v' + v/r = q r^2/(4D) + K`, then `(r v)' = q r^3/(4D) + K r`.
A finite centre excludes the `1/r` integration term, so
`v = q r^3/(16D) + C r`. Clamping imposes `C = -q a^2/(16D)`.
For a supported edge, `v'(a) + nu v(a)/a = 0` instead gives
`C = -q a^2 (3+nu)/(16D(1+nu))`. In either case
`w = -integral_r^a v(t) dt = -q(a^4-r^4)/(64D) - C(a^2-r^2)/2`.
Substitution yields the two stated deflections. Differentiating `v` gives
`Mr = -D(3q r^2/(16D)+C + nu(q r^2/(16D)+C))` and
`Mt = -D(q r^2/(16D)+C + nu(3q r^2/(16D)+C))`, which reduce to
the listed moments with `s = a^2-r^2`. At zero radius use the limit
`v/r = C`; both moments coincide. `D = E h^3/(12(1-nu^2))` has units
force times length, so the results have the stated units.
