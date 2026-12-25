# Methods: levy_edges

Plate `0 <= x <= a`, `-b/2 <= y <= b/2`, edges `x = 0, a` simply supported, each edge `y = +-b/2` simply supported, clamped or free. `w = sum over m of (c / (D lam^4)) Y(lam y) sin(lam x)`, `lam = m pi / a`, with `Y'''' - 2 Y'' + Y = rho` in the scaled variable. Edge conditions: simply supported `Y = Y'' = 0`; clamped `Y = Y' = 0`; free `Y'' - nu Y = 0` and `Y''' - (2 - nu) Y' = 0`. The result is a partial sum of `terms` terms of `[w, mx, my, mxy]`. Digits are lost for `b / a` below about 0.1. Range: `a`, `b` > 0, `x` in `[0, a]`, `y` in `[-b/2, b/2]`, `terms >= 1`.

## levy_edges_uniform

Uniform pressure `q` (`rho = 1`, coefficient `4 q / (m pi)` for odd `m`).

Source: derived from the plate equation in the module doc of `src/levy_edges.rs`; no text read; no full derivation in this section. Open gap.

## levy_edges_hydrostatic

A pressure linear in `y`; the same method with the matching right side.

Source: as above. Open gap.

## levy_edges_point

A point force at `(xi, eta)`, `eta` in `(-b/2, b/2)`: the jump `[Y'''] = 1` at the load line and the coefficient `P_m = 2 P sin(lam xi) / a`.

Source: as above. Open gap.
