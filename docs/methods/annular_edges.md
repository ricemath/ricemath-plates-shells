# Methods: annular_edges

Axisymmetric annular plates with an independent condition on each edge: supported (`w = Mr = 0`), clamped (`w = w' = 0`), guided (`w' = Qr = 0`) or free (`Mr = Qr = 0`). With `x = r / a` and `B = b / a`, the plate equation is `L(L w) = q a^4 / D` with `L w = w'' + w' / x`. The homogeneous basis is `1, x^2, ln x, x^2 ln x`; four edge equations fix the four coefficients (solved with partial pivoting after normalising the radii). Thin rings use series in `t = ln(x / B)` for the columns (32 terms, 48 for the pressure part). Work is in binary64 for both float types. Both edges guided or free are rejected: a rigid translation remains.

## annular_uniform_edges

The pressure `q` on the whole annulus. The particular solution is `x^4 / 64` in the scale `q a^4 / D`. Result `[w, slope, mr, mt, qr]` at `r`. Range: `a > b > 0`, `r` in `[b, a]`, `q` finite.

Source: derived from the plate equation (module doc of `src/annular_edges.rs`); the derivation is not written out in full here. Open gap.

## annular_ring

A ring force `P` on the circle `r = c`. The particular solution is `H(x - C) ((x^2 + C^2) ln(x / C) - x^2 + C^2) / 4` in the scale `P a^2 / (2 pi D)`; it and its first two derivatives are continuous and `(L w)'` jumps by `1 / C`, which gives the shear jump `-P / (2 pi c)`. The shear at the ring is the outer limit. Range: `a > b > 0`, `c` and `r` in `[b, a]`.

Source: derived from the plate equation; not written out in full here. Open gap.
