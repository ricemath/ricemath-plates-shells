# Methods: circular_load

Both functions give `[w, slope, mr, mt, qr]` at the radius `r` of a solid circular plate of radius `a`, clamped or simply supported, with the signs of `circular_uniform`. Write `rho = r / a`, `lg = ln(r / a)`, `D = plate.d`.

## circular_point

A central point force `p`. Clamped: `w = p a^2 (2 rho^2 lg + 1 - rho^2) / (16 pi D)`, `slope = p r lg / (4 pi D)`, `mr = -p (1 + (1 + nu) lg) / (4 pi)`, `mt = -p (nu + (1 + nu) lg) / (4 pi)`. Simply supported: `w = p a^2 ((3 + nu) / (1 + nu) (1 - rho^2) + 2 rho^2 lg) / (16 pi D)`, `slope = p r (lg - 1 / (1 + nu)) / (4 pi D)`, `mr = -p (1 + nu) lg / (4 pi)`, `mt = p ((1 - nu) - (1 + nu) lg) / (4 pi)`. Both: `qr = -p / (2 pi r)`.

The code writes `1 - rho^2` as `(a - r) / a * ((a + r) / a)` and uses a logarithm of a ratio that is accurate near 1. Range: `a` > 0, `p` finite, `r` in `(0, a]` (the moments are infinite at the centre). Errors: `InvalidInput` for `a`, `p`, `r`.

Source: derived from the axisymmetric plate equation; no text read; no full derivation here. Open gap.

## circular_patch

A uniform pressure `q` on the central disk `r <= c`. With `g = c / a`, the slope is `(q a^3 / (16 D)) (rho^3 + k1 rho)` for `r <= c` (in terms of `rho = r / a`) and `(q a^3 / (16 D)) (g^4 / rho + 4 g^2 rho ln(r / c) + k1 rho)` for `r > c`. The constant is `k1 = 4 g^2 ln(g) - g^4` (clamped) or `((1 - nu) g^4 + 4 g^2 ((1 + nu) ln g - 1)) / (1 + nu)` (simply supported). The deflection is the integral of the slope from `r` to `a`; the moments and `qr` follow in closed form (the formulas are in the module comment of `src/circular_load.rs`).

Range: `a` > 0, `q` finite, `c` in `(0, a]`, `r` in `[0, a]`. Errors: `InvalidInput` for `a`, `q`, `c`, `r`.

Source: derived from the axisymmetric plate equation; no text read; no full derivation here. Open gap.
