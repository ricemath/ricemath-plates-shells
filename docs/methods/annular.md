# Methods: annular

Both functions give `[w, slope, mr, mt, qr]` at `r` of an annular plate (outer radius `a` with a clamped or simply supported edge, inner radius `b`, inner edge free), with the signs of `circular_uniform`.

Method: the slope `phi = w'` is a particular solution plus `c1 rho + c2 / rho` (`rho = r / a`). The two constants follow from `Mr(b) = 0` and the outer edge condition (a 2 by 2 system solved in closed form). The shear `qr` follows from statics and `w = -integral of phi from r to a`. The exact order of operations is in the module comment of `src/annular.rs`.

## annular_uniform

The pressure `q` on `b <= r <= a`. Particular slope part: `rho^3 - 4 (b/a)^2 rho ln(r/a)`. Shear: `qr = -(q / 2) (r - b)(r + b) / r`.

Range: `a` > 0, `b` in `(0, a)`, `q` finite, `r` in `[b, a]`. Errors: `InvalidInput` for `a`, `b`, `q`, `r` in this order.

**Derivation.** Write `x=r/a`, `B=b/a`, `v=w'`, `K=q a^3/(16D)`. The load enclosed by a
circle is `q pi(r^2-b^2)`; hence `Qr=-q(r^2-b^2)/(2r)` and `(v'+v/r)'=q(r-b^2/r)/(2D)`. Two
integrations give `v=K F(x)` with `F=x^3-4B^2 x ln(x)+c1 x+c2/x`. The two homogeneous slope
terms are retained because the centre is outside the annulus. The radial moment divided by
`-q a^2/16` is `G=(3+nu)x^2-4B^2((1+nu)ln(x)+1)+(1+nu)c1-(1-nu)c2/x^2`. The free inner edge
requires `G(B)=0`. The outer equation is `1+c1+c2=0` for clamping or
`(3+nu)-4B^2+(1+nu)c1-(1-nu)c2=0` for support. Eliminate `c1` using the outer equation. The
resulting denominators are `(1+nu)B^2+(1-nu)` and `(1-nu)(1-B^2)` respectively, giving the
`c1,c2` in the module. Explicitly, for clamping,
`c2=-B^2[B^2(4(1+nu)ln(B)+1-nu)+(1+nu)]/[(1+nu)B^2+1-nu]`
and `c1=-1-c2`. For support,
`c2=-B^2[(3+nu)(1-B^2)+4(1+nu)B^2 ln(B)]/[(1-nu)(1-B^2)]`
and `c1=[4B^2-(3+nu)+(1-nu)c2]/(1+nu)`. Integrate `F` using `int x ln(x) dx=x^2 ln(x)/2-x^2/4` and `int
dx/x=ln(x)`. Specifically, `w=-a K[(1-x^4)/4+B^2(1-x^2)+2B^2 x^2 ln(x) +c1(1-x^2)/2-c2
ln(x)]`, exactly the code with `om=1-x^2`. `Mr=-D(v'+nu v/r)` gives `G`; exchanging the two
curvatures gives `Mt` in the module. The shear is zero at `b` and carries precisely the
pressure on the annulus inside `r`. Both edge equations are nonsingular for the admitted
`0<B<1`, `-1<nu<=1/2`.

## annular_inner_load

The total force `p` spread along the inner edge. Particular slope part: `rho ln(r/a)`. Shear: `qr = -p / (2 pi r)`.

Range: `a` > 0, `b` in `(0, a)`, `p` finite, `r` in `[b, a]`. Errors: `InvalidInput` for `a`, `b`, `p`, `r`.

**Derivation.** A circle inside the material encloses total inner force `p`, so `Qr=-p/(2 pi
r)` and `(w''+w'/r)'=p/(2 pi D r)`. With `x=r/a`, `B=b/a`, `K=p a/(4 pi D)`, integration
gives `v=K[x ln(x)+c1 x+c2/x]`. The radial moment divided by `-p/(4 pi)` is
`G=(1+nu)ln(x)+1+(1+nu)c1-(1-nu)c2/x^2`. Set `G(B)=0`. At the outer edge, clamping gives
`c1+c2=0`, hence `c2=B^2((1+nu)ln(B)+1)/((1+nu)B^2+1-nu)`. Support instead gives
`1+(1+nu)c1-(1-nu)c2=0`, hence `c2=(1+nu)B^2 ln(B)/((1-nu)(1-B^2))`. These equations give
the code's `c1` in each case. Integrating the slope with zero outer deflection gives `w=-a
K[-(1-x^2)/4-x^2 ln(x)/2+c1(1-x^2)/2-c2 ln(x)]`. Differentiating the slope and using the two
moment laws gives the stated moments. The inner moment vanishes, while its nonzero shear
supplies the prescribed force: `2 pi b Qr(b)=-p`. Thus the word free refers here to
rotation, with the specified applied inner line force.
