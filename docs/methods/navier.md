# Methods: navier

The plate is `0 <= x <= a`, `0 <= y <= b` (`size = [a, b]`) with four simply supported edges. The result `[w, mx, my, mxy]` at `at = [x, y]` is the partial sum over `m = 1..=terms`, `n = 1..=terms` of the double sine series. The terms are
`w = sum q_mn sin(m pi x / a) sin(n pi y / b) / (pi^4 D (m^2 / a^2 + n^2 / b^2)^2)`, `Mx = -D (w_xx + nu w_yy)`, `My = -D (w_yy + nu w_xx)`, `Mxy = -D (1 - nu) w_xy`. The loop runs `m` outside and `n` inside; the order of each term is in the module comment of `src/navier.rs`. The series converges slowly; the caller chooses `terms`. Range: `a`, `b` > 0, loads finite, the patch and the load point inside the plate, `at` inside, `terms >= 1`.

## navier_uniform

Uniform pressure `q`: `q_mn = 16 q / (pi^2 m n)` for odd `m` and `n`, zero otherwise.

Source: book of Timoshenko and Woinowsky-Krieger, not read; no full derivation here. Open gap.

## navier_patch

Pressure `q` on the rectangle of centre `(xi, eta)` and sides `u`, `v` (`patch = [xi, eta, u, v]`): `q_mn = 16 q / (pi^2 m n) sin(m pi xi / a) sin(n pi eta / b) sin(m pi u / (2 a)) sin(n pi v / (2 b))`.

Source: as above. Open gap.

## navier_point

Point force `p` at `load = [xi, eta]`: `q_mn = 4 p sin(m pi xi / a) sin(n pi eta / b) / (a b)`.

Source: as above. Open gap.
