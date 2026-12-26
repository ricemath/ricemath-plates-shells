# Methods: annular_edges

Axisymmetric annular plates with an independent condition on each edge: supported (`w = Mr = 0`), clamped (`w = w' = 0`), guided (`w' = Qr = 0`) or free (`Mr = Qr = 0`). With `x = r / a` and `B = b / a`, the plate equation is `L(L w) = q a^4 / D` with `L w = w'' + w' / x`. The homogeneous basis is `1, x^2, ln x, x^2 ln x`; four edge equations fix the four coefficients (solved with partial pivoting after normalising the radii). Thin rings use series in `t = ln(x / B)` for the columns (32 terms, 48 for the pressure part). Work is in binary64 for both float types. Both edges guided or free are rejected: a rigid translation remains.

## annular_uniform_edges

The pressure `q` on the whole annulus. The particular solution is `x^4 / 64` in the scale `q a^4 / D`. Result `[w, slope, mr, mt, qr]` at `r`. Range: `a > b > 0`, `r` in `[b, a]`, `q` finite.

**Derivation.** Define `L f=f''+f'/x`, `x=r/a`, `B=b/a` and
`w=(q a^4/D)u(x)`. The equation is `L(Lu)=1`, and for any power
`L x^k=k^2 x^(k-2)`, so `L(L x^4)=64`. Integrating the homogeneous
equation twice gives the basis `1,x^2,ln(x),x^2 ln(x)`.
Hence `u=x^4/64+sum c_j f_j`. At each edge impose the appropriate
pair: support `u=u''+nu u'/x=0`; clamp `u=u'=0`; guided
`u'=(Lu)'=0`; free `u''+nu u'/x=(Lu)'=0`.
For each condition `B_i`, the coefficients solve
`sum B_i(f_j)c_j=-B_i(x^4/64)`, four equations in four unknowns.
The implemented basis is an invertible recombination scaled by
`span=-ln(B)` with `t=ln(x/B)`:
`1`, `t/span`, `(exp(2t)-1-2t)/span^2`,
`(t exp(2t)-exp(2t)+1+t)/span^3`.
The implemented particular is
`B^4[exp(4t)+4exp(2t)-5-4t-8t exp(2t)]/64`.
It differs from `x^4/64` only by homogeneous terms, so the equation and
edge solution are unchanged. Its first three derivatives vanish at `B`;
the code evaluates the same exponential remainders by series for small
`t`. Partial-pivot elimination solves the four edge equations.
Finally scale `u,u'` by `q a^4/D,q a^3/D`, moments by
`-q a^2(u''+nu u'/x)` and its exchanged-curvature form, and shear by
`-q a(Lu)'`. At least one edge must restrain deflection; invalid geometry
and a singular system are rejected. Legacy free-inner cases delegate to
the two-constant solution above.

## annular_ring

A ring force `P` on the circle `r = c`. The particular solution is `H(x - C) ((x^2 + C^2) ln(x / C) - x^2 + C^2) / 4` in the scale `P a^2 / (2 pi D)`; it and its first two derivatives are continuous and `(L w)'` jumps by `1 / C`, which gives the shear jump `-P / (2 pi c)`. The shear at the ring is the outer limit. Range: `a > b > 0`, `c` and `r` in `[b, a]`.

**Derivation.** Set `C=c/a` and `w=P a^2 u/(2 pi D)`.
A ring force requires `(x(Lu)')'=delta(x-C)`. Integrate across the ring:
`[(Lu)']=1/C`, while `u,u',u''` remain continuous. The function
`J=((x^2+C^2)ln(x/C)-x^2+C^2)/4` satisfies
`J'=[2x ln(x/C)-x+C^2/x]/4`,
`J''=[2ln(x/C)+1-C^2/x^2]/4`, `LJ=ln(x/C)`, `(LJ)'=1/x`.
Thus its value, slope and curvature vanish at `C`. Take `u=H(x-C)J`
plus the four homogeneous basis functions stated above. It has precisely
the required jump, no additional singular forces, and zero distributed
pressure away from the ring. Apply the same four edge functionals to
obtain `sum B_i(f_j)c_j=-B_i(HJ)`. If the ring is at the inner edge,
the prescribed inner flux is `1/B` for free or guided conditions;
subtracting it on the right side avoids cancelling that applied force.
An outer-boundary ring is treated by the same edge equations and the
right-hand shear value at that radius. The code's remainder form is
`C^2[t exp(2t)-exp(2t)+1+t]/4`, `t=ln(x/C)`, equal to `J`.
Dimensional shear is `-P(Lu)'/(2 pi a)`, so the shear jump is
`-P/(2 pi c)` and carries the whole force. Deflection, slope and moments
use the same derivative scalings as the pressure solution with its new
scale. `c=b` with a free inner and supported or clamped outer edge uses
the equivalent inner-force closed form.
