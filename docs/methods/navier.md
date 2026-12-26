# Methods: navier

The plate is `0 <= x <= a`, `0 <= y <= b` (`size = [a, b]`) with four simply supported edges. The result `[w, mx, my, mxy]` at `at = [x, y]` is the partial sum over `m = 1..=terms`, `n = 1..=terms` of the double sine series. The terms are
`w = sum q_mn sin(m pi x / a) sin(n pi y / b) / (pi^4 D (m^2 / a^2 + n^2 / b^2)^2)`, `Mx = -D (w_xx + nu w_yy)`, `My = -D (w_yy + nu w_xx)`, `Mxy = -D (1 - nu) w_xy`. The loop runs `m` outside and `n` inside; the order of each term is in the module comment of `src/navier.rs`. The series converges slowly; the caller chooses `terms`. Range: `a`, `b` > 0, loads finite, the patch and the load point inside the plate, `at` inside, `terms >= 1`.

## navier_uniform

Uniform pressure `q`: `q_mn = 16 q / (pi^2 m n)` for odd `m` and `n`, zero otherwise.

**Derivation.** Start with `D(w_xxxx+2w_xxyy+w_yyyy)=q` and
expand in `sin(m pi x/a)sin(n pi y/b)`. Every such term has zero
edge deflection and normal moment, since the normal second derivative
also contains the vanishing sine. Orthogonality gives
`q_mn=4/(ab) int_0^a int_0^b q sin(m pi x/a)sin(n pi y/b) dy dx`.
For constant `q`, the one-dimensional integrals are `2a/(m pi)` and
`2b/(n pi)` for odd indices and zero for even indices. Thus
`q_mn=16q/(pi^2 m n)` for odd `m,n`. Applying the biharmonic operator
to one sine product multiplies it by
`pi^4(m^2/a^2+n^2/b^2)^2`; division by `D` times this eigenvalue gives
the stated deflection coefficient. Two derivatives give factors
`-(m pi/a)^2`, `-(n pi/b)^2`; one of each gives
`(m pi/a)(n pi/b)` times the cosine product. The moment laws therefore
give exactly the three accumulators in `sum`. The finite loop includes
odd indices no greater than `terms` and is the exact response to that
finite sine projection, not the infinite-series solution. Sizes and
coordinates have length units, so its deflection has length units.

## navier_patch

Pressure `q` on the rectangle of centre `(xi, eta)` and sides `u`, `v` (`patch = [xi, eta, u, v]`): `q_mn = 16 q / (pi^2 m n) sin(m pi xi / a) sin(n pi eta / b) sin(m pi u / (2 a)) sin(n pi v / (2 b))`.

Difference: the integrated patch coefficient applies to every positive `m,n`.
For an off-centre patch even coefficients generally do not vanish, but
`navier_patch` calls `sum` with `step=2`, omitting all even indices.
It agrees with the full projection only for patches symmetric about both
midlines (or special zero coefficients). No numerical code is changed;
this function remains an open citation gap.

## navier_point

Point force `p` at `load = [xi, eta]`: `q_mn = 4 p sin(m pi xi / a) sin(n pi eta / b) / (a b)`.

**Derivation.** Use the sine-product eigenfunctions and moment laws
of `navier_uniform`. For `q=P delta(x-xi)delta(y-eta)`, orthogonality
instead gives `q_mn=4P sin(m pi xi/a)sin(n pi eta/b)/(ab)`.
Equivalently integrate a constant pressure over a patch: each interval
integral is `2a sin(m pi xi/a)sin(m pi u/(2a))/(m pi)`, and similarly
in `y`. In the limit `u,v -> 0`, `q u v=P`, the two small sine factors
give the same point coefficient. Divide by the same biharmonic
eigenvalue `D pi^4(m^2/a^2+n^2/b^2)^2` and differentiate term by term
for the moments. All indices `1..=terms` occur because an arbitrary
force position does not make even coefficients vanish. A force on an
edge has zero sine coefficients; finite sums at the force remain finite
although the infinite-series moments there are singular.
