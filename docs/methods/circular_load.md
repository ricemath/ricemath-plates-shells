# Methods: circular_load

Both functions give `[w, slope, mr, mt, qr]` at the radius `r` of a solid circular plate of radius `a`, clamped or simply supported, with the signs of `circular_uniform`. Write `rho = r / a`, `lg = ln(r / a)`, `D = plate.d`.

## circular_point

A central point force `p`. Clamped: `w = p a^2 (2 rho^2 lg + 1 - rho^2) / (16 pi D)`, `slope = p r lg / (4 pi D)`, `mr = -p (1 + (1 + nu) lg) / (4 pi)`, `mt = -p (nu + (1 + nu) lg) / (4 pi)`. Simply supported: `w = p a^2 ((3 + nu) / (1 + nu) (1 - rho^2) + 2 rho^2 lg) / (16 pi D)`, `slope = p r (lg - 1 / (1 + nu)) / (4 pi D)`, `mr = -p (1 + nu) lg / (4 pi)`, `mt = p ((1 - nu) - (1 + nu) lg) / (4 pi)`. Both: `qr = -p / (2 pi r)`.

The code writes `1 - rho^2` as `(a - r) / a * ((a + r) / a)` and uses a logarithm of a ratio that is accurate near 1. Range: `a` > 0, `p` finite, `r` in `(0, a]` (the moments are infinite at the centre). Errors: `InvalidInput` for `a`, `p`, `r`.

**Derivation.** Away from the force, ring balance and the shear law give `Qr = -p/(2 pi r)`
and `(w''+w'/r)' = p/(2 pi D r)`. Integration gives `v = p r ln(r/a)/(4 pi D) + C r + K/r`.
Regular deflection at the centre excludes `K/r`; the point moment singularity is allowed.
Clamping gives `C=0`; imposing `v'(a)+nu v(a)/a=0` gives `C=-p/(4 pi D(1+nu))` for a
supported rim. An antiderivative is `p(r^2 ln(r/a)/2-r^2/4)/(4 pi D)+C r^2/2`. Subtract its
value at `a` to enforce `w(a)=0`, obtaining the two stated deflections in `rho`. Since
`v'=p(ln(r/a)+1)/(4 pi D)+C` and `v/r=p ln(r/a)/(4 pi D)+C`, the moment laws give the listed
`mr,mt`. The shear carries total force `p`; `r=0` is excluded because its moments diverge.
`p` has units of force; no pressure acts away from the centre.

## circular_patch

A uniform pressure `q` on the central disk `r <= c`. With `g = c / a`, the slope is `(q a^3 / (16 D)) (rho^3 + k1 rho)` for `r <= c` (in terms of `rho = r / a`) and `(q a^3 / (16 D)) (g^4 / rho + 4 g^2 rho ln(r / c) + k1 rho)` for `r > c`. The constant is `k1 = 4 g^2 ln(g) - g^4` (clamped) or `((1 - nu) g^4 + 4 g^2 ((1 + nu) ln g - 1)) / (1 + nu)` (simply supported). The deflection is the integral of the slope from `r` to `a`; the moments and `qr` follow in closed form (the formulas are in the module comment of `src/circular_load.rs`).

Range: `a` > 0, `q` finite, `c` in `(0, a]`, `r` in `[0, a]`. Errors: `InvalidInput` for `a`, `q`, `c`, `r`.

**Derivation.** Let `rho=r/a`, `g=c/a`, `K=q a^3/(16D)`. Ring balance gives `Qr=-q r/2`
inside and `Qr=-q c^2/(2r)` outside. Integrate `(Lw)'=-Qr/D` in each region. The regular
interior slope is `K(rho^3+k1 rho)`; the exterior slope has the form `K(A/rho+4g^2 rho
ln(rho/g)+B rho)`. Matching slope and curvature at `rho=g` gives `A=g^4`, `B=k1`: their
values there are `K(g^3+k1 g)` and `(K/a)(3g^2+k1)` on both sides. At `rho=1`, zero slope
gives `k1=4g^2 ln(g)-g^4`. Alternatively zero radial moment gives
`(1+nu)k1=(1-nu)g^4+4g^2((1+nu)ln(g)-1)`. Slope antiderivatives in `rho`, divided by `K`,
are `F_in=rho^4/4+k1 rho^2/2` and `F_out=g^4 ln(rho)+2g^2 rho^2 ln(rho/g)+(k1/2-g^2)rho^2`.
Thus `w=a K(F_out(rho)-F_out(1))` outside; inside use `w(c)+a K(F_in(rho)-F_in(g))`.
Expanding these differences gives `wg`, `d2` and `om` in the code. Applying `-D(v'+nu v/r)`
and `-D(v/r+nu v')` gives its moments. The centre limit is finite; `c=a` reduces to the
uniform-load case. There is no ring force at `c`, since `Qr` is continuous there.
