# Methods: levy

Plate `0 <= x <= a`, `-b/2 <= y <= b/2`, edges `x = 0, a` simply supported, uniform load `q`. The result `[w, mx, my, mxy]` at `at = [x, y]` is the partial sum over odd `m <= terms` of `w = (4 q / (m pi D lam^4)) (1 + A cosh(lam y) + B lam y sinh(lam y)) sin(lam x)`, `lam = m pi / a`, `t = lam b / 2`. The code writes each term with exponential ratios (no `cosh` or `sinh` of a large argument, so no overflow); the order is in the module comment of `src/levy.rs`. Range: `a`, `b` > 0, `q` finite, `x` in `[0, a]`, `y` in `[-b/2, b/2]`, `terms >= 1`. Errors: `InvalidInput` for `size`, `q`, `at`, `terms`.

## levy_simply_supported

Edges `y = +-b/2` simply supported: `B = 1 / (2 cosh t)`, `A = -(2 + t tanh t) / (2 cosh t)`.

**Derivation.** Expand the constant pressure in the simply supported `x` direction:
orthogonality gives `q_m=4q/(m pi)` for odd `m` and zero otherwise. Put `lam=m pi/a`, `u=lam
y`, `t=lam b/2` and `w_m=q_m Y(u)sin(lam x)/(D lam^4)`. The plate equation reduces to
`Y''''-2Y''+Y=1`. Its characteristic polynomial is `(z^2-1)^2`; symmetry in `y` leaves
`Y=1+A cosh(u)+B u sinh(u)`. At a supported edge, `Y(t)=0`; zero moment implies `Y''(t)=0`
because `Y(t)=0`. Thus `1+A cosh(t)+B t sinh(t)=0` and `A cosh(t)+B(2 cosh(t)+t sinh(t))=0`.
Subtraction gives `B=1/(2 cosh(t))`, then `A=-(2+t tanh(t))/(2 cosh(t))`. Use `Y'=A
sinh(u)+B(sinh(u)+u cosh(u))` and `Y''=A cosh(u)+B(2 cosh(u)+u sinh(u))`. Consequently
`Mx=q_m(Y-nu Y'')sin(lam x)/lam^2`, `My=q_m(nu Y-Y'')sin(lam x)/lam^2`, `Mxy=-(1-nu)q_m Y'
cos(lam x)/lam^2`. These yield the code's `yh,y1,y2`, with `sg` restoring the odd derivative
when `u=lam abs(y)` is used. Replacing hyperbolic functions with `exp(-(t-|u|))(1 +/-
exp(-2|u|))/(1+exp(-2t))` computes their ratios to `cosh(t)` without overflow. The sum is
over odd `m<=terms`.

## levy_clamped

Edges `y = +-b/2` clamped: `B = sinh t / (t + sinh t cosh t)`, `A = -(sinh t + t cosh t) / (t + sinh t cosh t)`.

**Derivation.** The same sine expansion and substitution just derived give `Y''''-2Y''+Y=1`,
with the even solution `Y=1+A cosh(u)+B u sinh(u)`. Clamping at `u=t` imposes `1+A cosh(t)+B
t sinh(t)=0` and `A sinh(t)+B(sinh(t)+t cosh(t))=0`. Eliminating `A` gives
`B=sinh(t)/(t+sinh(t)cosh(t))`, then `A=-(sinh(t)+t cosh(t))/(t+sinh(t)cosh(t))`. The
negative edge follows by symmetry. The first and second derivatives and moment expressions
are those in the preceding section with these new constants. Divide the common denominator
by `sinh(t)cosh(t)`: `den=1+t/(sinh(t)cosh(t))=1-4t exp(-2t)/expm1(-4t)`. Ratios to
`cosh(t)` and `sinh(t)` then give `ch,sh,cs,ss` in the code, and substitution gives its
`yh,y1,y2`. This algebra preserves the modal solution for large `t` without evaluating
growing hyperbolic functions. The origin is mid-width, and odd modes through `terms` are
retained.
