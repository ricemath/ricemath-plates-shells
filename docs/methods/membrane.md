# Methods: membrane

Membrane forces of a thin shell of revolution under an inner pressure `p`. `N_phi` is the force per length along the meridian, `N_theta` the hoop force per length. `r1` and `r2` are the two principal radii of the wall. Units: `p` is force per area, lengths are lengths, results are force per length.

Equations used below. The Laplace equation: `N_phi / r1 + N_theta / r2 = p`. The cap equilibrium: cut the shell at a parallel circle; the pressure on the cap, along the axis, is balanced by the meridian force on the circle. The equations are stated here as starting points; they are standard mechanics, not a copy of a text.

## sphere_pressure

Calculates `[N_phi, N_theta]` of a closed sphere of radius `radius`.

**Definition.** The result is `[p R / 2, p R / 2]` with `R = radius`.

**Derivation.** A cut at the angle `phi` has the radius `R sin(phi)`. The pressure on the
cap acts on the projected disc of area `pi R^2 sin^2(phi)`. The meridian force acts on the
circle of length `2 pi R sin(phi)` and its axial part is `N_phi sin(phi)`. So `N_phi 2 pi R
sin^2(phi) = p pi R^2 sin^2(phi)` and `N_phi = p R / 2`. With `r1 = r2 = R` the Laplace
equation gives `N_theta = R (p - N_phi / R) = p R / 2`.

Steps of the code: check `p` finite and `radius` finite and > 0, then `n = p * radius / 2`, then the result `[n, n]`. A result that is not finite is an error. Errors: `InvalidInput` for `p` or `radius`.

## cylinder_pressure

Calculates `[N_axial, N_hoop]` of a closed thin cylinder of radius `radius`, away from its ends.

**Derivation.** Cut across the cylinder. The pressure on the end disc is `p pi R^2` and the
wall force is `N_x 2 pi R`, so `N_x = p R / 2`. The axial radius of curvature is infinite
(`1 / r1 = 0`) and `r2 = R`, so the Laplace equation gives `N_theta = p R`.

Steps of the code: check `p` finite and `radius` > 0; the result is `[p * radius / 2, p * radius]`. Errors: `InvalidInput` for `p` or `radius`.

## cone_pressure

Calculates `[N_phi, N_theta]` of a closed cone wall under inner pressure. `alpha` is the angle between the wall and the axis, `r0` the radius of the parallel circle where the result is wanted.

**Derivation.** The cap on that circle has the projected area `pi r0^2`. The meridian force
acts on the length `2 pi r0` and its axial part is `N_phi cos(alpha)`, so `N_phi = p r0 / (2
cos(alpha))`. The meridian is a straight line (`1 / r1 = 0`) and the normal radius is `r2 =
r0 / cos(alpha)`, so `N_theta = p r0 / cos(alpha)`. For `alpha = 0` the result is that of
the cylinder.

Steps of the code: check `p` and `alpha` finite, `alpha` in `[0, pi/2)`, `r0` > 0; `c = cos(alpha)`; result `[p * r0 / c / 2, p * r0 / c]`. Errors: `InvalidInput` for `p`, `alpha`, `r0`.

## ellipsoid_pressure

Calculates `[N_phi, N_theta]` of an ellipsoid of revolution with semi-axes `a` (equator) and `b` (polar) at the angle `phi` from the axis.

Equations: `r2 = a^2 / sqrt(a^2 sin^2(phi) + b^2 cos^2(phi))`, `N_phi = p r2 / 2`, `N_theta = p r2 (b^2 - (a - b)(a + b) sin^2(phi)) / (2 b^2)`.

Steps of the code: check `p` finite, `a`, `b` > 0, `phi` in `[0, pi]`; `s = sin(phi)`; `gg = hypot(a s, b cos(phi))`; `r2 = a / gg * a`; the two results as in the equations. Errors: `InvalidInput` for the four inputs.

**Derivation.** Let `phi` measure the outward normal's angle from the axis. For the ellipse
`r^2/a^2+z^2/b^2=1`, the normal is parallel to `(r/a^2,z/b^2)`. Put `G=sqrt(a^2
sin^2(phi)+b^2 cos^2(phi))`; solving these two equations gives `r=a^2 sin(phi)/G`, `z=b^2
cos(phi)/G`. Thus `r2=r/sin(phi)=a^2/G`, by continuity at the poles. Differentiate the
parametrization: the arc length per normal angle is `r1=a^2 b^2/G^3=r2^3 b^2/a^4`. The axial
pressure resultant on a cap is `p pi r^2`, so `2 pi r N_phi sin(phi)=p pi r^2` gives
`N_phi=p r2/2`. Normal balance `N_phi/r1+N_theta/r2=p` then gives `N_theta=p
r2(1-r2/(2r1))`. Since `r2/r1=G^2/b^2=1+(a^2-b^2)sin^2(phi)/b^2`, this reduces to the code's
hoop expression. `hypot(a sin(phi),b cos(phi))` evaluates `G`; `(a-b)(a+b)` evaluates
`a^2-b^2`. Both axes must be positive; `phi` includes both poles by continuity, and `a=b`
gives sphere forces. The normal angle is distinct from the ellipse's parametric angle.

## torus_pressure

Calculates `[N_phi, N_theta]` of a torus with tube radius `a` and centre-line radius `r0`, at the angle `phi` round the tube.

Equations: `r = r0 + a sin(phi)`, `N_phi = p a (r + r0) / (2 r)`, `N_theta = p a / 2`.

Steps of the code: check `p` finite, `a` > 0, `r0` finite and > `a`, `phi` finite; compute `r`; the result as in the equations. Errors: `InvalidInput` for `p`, `a`, `r0`, `phi`.

**Derivation.** Write `r=r0+a sin(phi)` with `r0>a>0`. The meridian radius is `r1=a`, and
the circumferential radius is `r2=r/sin(phi)`. The pressure on the segment between the crown
circle `r0` and the cut has axial resultant `p pi(r^2-r0^2)`. At the crown the meridian
tangent is horizontal, so it contributes no vertical force. Thus `2 pi r N_phi sin(phi)=p
pi(r^2-r0^2)`. Factor `r^2-r0^2=(r-r0)(r+r0)=a sin(phi)(r+r0)` to obtain `N_phi=p
a(r+r0)/(2r)`. In normal balance, `N_theta=(p-N_phi/a)r/sin(phi)=p(r-r0)/(2 sin(phi))=p
a/2`. These expressions extend continuously through `sin(phi)=0`; `r0>a` ensures no
denominator vanishes for any finite angle. Both forces have units force per length.
Reversing pressure reverses their signs.
