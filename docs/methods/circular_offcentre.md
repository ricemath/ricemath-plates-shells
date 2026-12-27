# Methods: circular_offcentre

## circular_offcentre

Calculates `[w, mr, mt, mrt]` at `(r, theta)` of a solid circular plate (radius `a`, simply supported or clamped) under a point force `p` at radius `c` on the line `theta = 0`.

Equation: the load is `p / (2 pi c) delta(r - c) (1 + 2 sum cos(n theta))`, so `w = (p a^2 / (2 pi D)) sum e_n u_n(x) cos(n theta)` with `x = r / a`, `e_0 = 1`, `e_n = 2`. Each `u_n` is the regular pair `x^n`, `x^(n+2)` plus a jump part `xi^2 h_n(x / xi)` (`xi = c / a`) of the radial biharmonic equation; the jump of `u'''` at `x = xi` is `1 / xi`. The edge conditions at `x = 1` fix the regular pair: clamped `u = u' = 0`; simply supported `u = 0`, `u'' + nu u' = 0`. For `n >= 2` the code uses decaying terms outside the load circle and the ratio `(x / xi)^n` inside, so no large terms cancel; the angle uses the recurrence for `cos(n theta)` and `sin(n theta)`.

The sum is the partial sum for `n = 0 ..= terms`; it converges like `(min(r, c) / max(r, c))^n`. Range: `a` > 0, `p` finite, `c` in `[0, a)`, `r` in `(0, a]` and not the load point, `terms >= 1`. Errors: `InvalidInput` for `a`, `p`, `c`, `at`, `terms`. For `c = 0` it gives the result of `circular_point` and `mrt = 0`.

**Derivation.** In polar coordinates a force at `(c,0)` is `p delta(r-c)delta(theta)/c`.
Fourier orthogonality gives `delta(theta)=(1+2 sum_{n>=1}cos(n theta))/(2 pi)`. Put `x=r/a`,
`xi=c/a`, `L_n u=u''+u'/x-n^2 u/x^2`. Substitution of `w=p a^2/(2 pi D) sum e_n u_n(x)cos(n
theta)` into the plate equation gives `L_n(L_n u_n)=delta(x-xi)/xi`. For powers, `L_n
x^k=(k^2-n^2)x^(k-2)`, so the four roots are `n,-n,n+2,2-n`. Repeated roots at `n=0,1`
introduce logarithms. Regularity at zero retains `x^n,x^(n+2)`. Integrating at `xi` requires
`[u_n''']=1/xi` and continuous `u_n,u_n',u_n''`. Set the exterior jump term to `xi^2
h_n(x/xi)`. The four matching conditions become `h(1)=h'(1)=h''(1)=0`, `h'''(1)=1`. Solving
these four linear equations in the power basis gives
`h_n=[(y^(2-n)-y^n)/(n(n-1))+(y^(n+2)-y^(-n))/(n(n+1))]/8` for `n>=2`; the repeated-root
solutions give `h_0=[1+ln(y)+(ln(y)-1)y^2]/4` and `h_1=[y^3-y^(-1)-4y ln(y)]/16`. These
satisfy the four matching equations directly on differentiation. Let `[k0,k1,k2]` be the
jump term's edge value and derivatives, and write `u=e x^n+f x^(n+2)+jump`. Zero deflection
gives `e=-k0-f`. For a clamp, zero slope gives `f=(n k0-k1)/2`. For support, define
`m1=n(n-1+nu)`, `m2=(n+2)(n+1+nu)`; zero radial moment gives `f=(m1 k0-k2-nu k1)/(m2-m1)`.
These are `edge_pair`. Regrouping the growing powers of the jump into the regular pair
leaves the decaying exterior powers used by `high_mode`. For each mode the tangential
curvature is `u'/x-n^2 u/x^2`; apply the polar moment laws stated above, with angular
derivatives of cosine, to obtain all three moments and their signs. The physical factors are
`p a^2/(2 pi D)` for deflection and `-p/(2 pi)` for bending moments. The code sums
`n=0..=terms`, with the Fourier weights `1,2,2,...`. This is a finite load projection;
convergence at equal radii away from the force need not be geometric. At `c=0` only the
axisymmetric mode survives and the code delegates to `circular_point`; the load point itself
is excluded for infinite moments.
