# Methods: levy

Plate `0 <= x <= a`, `-b/2 <= y <= b/2`, edges `x = 0, a` simply supported, uniform load `q`. The result `[w, mx, my, mxy]` at `at = [x, y]` is the partial sum over odd `m <= terms` of `w = (4 q / (m pi D lam^4)) (1 + A cosh(lam y) + B lam y sinh(lam y)) sin(lam x)`, `lam = m pi / a`, `t = lam b / 2`. The code writes each term with exponential ratios (no `cosh` or `sinh` of a large argument, so no overflow); the order is in the module comment of `src/levy.rs`. Range: `a`, `b` > 0, `q` finite, `x` in `[0, a]`, `y` in `[-b/2, b/2]`, `terms >= 1`. Errors: `InvalidInput` for `size`, `q`, `at`, `terms`.

## levy_simply_supported

Edges `y = +-b/2` simply supported: `B = 1 / (2 cosh t)`, `A = -(2 + t tanh t) / (2 cosh t)`.

Source: book of Timoshenko and Woinowsky-Krieger, not read; no full derivation here. Open gap.

## levy_clamped

Edges `y = +-b/2` clamped: `B = sinh t / (t + sinh t cosh t)`, `A = -(sinh t + t cosh t) / (t + sinh t cosh t)`.

Source: as above. Open gap.
