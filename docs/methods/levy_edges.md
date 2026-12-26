# Methods: levy_edges

Plate `0 <= x <= a`, `-b/2 <= y <= b/2`, edges `x = 0, a` simply supported, each edge `y = +-b/2` simply supported, clamped or free. `w = sum over m of (c / (D lam^4)) Y(lam y) sin(lam x)`, `lam = m pi / a`, with `Y'''' - 2 Y'' + Y = rho` in the scaled variable. Edge conditions: simply supported `Y = Y'' = 0`; clamped `Y = Y' = 0`; free `Y'' - nu Y = 0` and `Y''' - (2 - nu) Y' = 0`. The result is a partial sum of `terms` terms of `[w, mx, my, mxy]`. Digits are lost for `b / a` below about 0.1. Range: `a`, `b` > 0, `x` in `[0, a]`, `y` in `[-b/2, b/2]`, `terms >= 1`.

## levy_edges_uniform

Uniform pressure `q` (`rho = 1`, coefficient `4 q / (m pi)` for odd `m`).

**Derivation.** Expand in `sin(lam x)`, `lam=m pi/a`. Integration
against sine gives `c=4/(m pi)` for odd `m` and zero for even `m`.
With `u=lam y` and `w_m=c Y(u)sin(lam x)/(D lam^4)`, the plate
equation is `Y''''-2Y''+Y=q`. A particular solution is `Y=q`.
The homogeneous roots `+1,-1`, each double, give four independent
functions `exp(-v),v exp(-v),exp(-r),r exp(-r)`, with
`v=u+t`, `r=t-u`, `t=lam b/2`. Shifts and rescalings preserve the
homogeneous solution space and avoid large exponentials.
For each edge functional `B_i`, solve
`sum B_i(f_j)c_j=-B_i(q)`. Support uses `Y=Y''=0`, clamping
`Y=Y'=0`. For a free edge the moment law gives `Y''-nu Y=0`;
Kirchhoff shear `-D(w_yyy+(2-nu)w_xxy)` gives
`Y'''-(2-nu)Y'=0`. These are exactly the four rows in `y_linear`.
The derivatives of the solved basis give `Y,Y',Y''`. The moment laws
then give `Mx=c(Y-nu Y'')sin(lam x)/lam^2`,
`My=c(nu Y-Y'')sin(lam x)/lam^2` and
`Mxy=-(1-nu)c Y' cos(lam x)/lam^2`, as accumulated by the code.
Each returned field is the finite sum over odd `m<=terms`.

## levy_edges_hydrostatic

A pressure linear in `y`; the same method with the matching right side.

**Derivation.** Apply the same sine projection, scaling, homogeneous
basis and edge functionals as for `levy_edges_uniform`.
The pressure becomes `rho(u)=q_lo+(q_hi-q_lo)(u+t)/(2t)`.
Because its second and fourth derivatives vanish,
`(d^4/du^4-2d^2/du^2+1)rho=rho`: the particular solution is the
linear pressure itself, with derivative `(q_hi-q_lo)/(2t)`.
Insert `[rho,rho',0,0]` into each of the four edge rows and solve for
the homogeneous coefficients. This proves `y_linear` with unequal end
pressures. The same derivative scaling gives all four output fields;
`q_lo=q_hi` reduces exactly to uniform pressure, and either signed end
pressure is admitted. The input pressures are values at `y=-b/2,+b/2`.

## levy_edges_point

A point force at `(xi, eta)`, `eta` in `(-b/2, b/2)`: the jump `[Y'''] = 1` at the load line and the coefficient `P_m = 2 P sin(lam xi) / a`.

**Derivation.** Sine orthogonality for a force `P` at `(xi,eta)` gives
`P_m=2P sin(lam xi)/a` and modal equation
`W''''-2lam^2 W''+lam^4 W=P_m delta(y-eta)/D`.
Set `u=lam y`, `ue=lam eta`, `W=P_m Y/(D lam^3)`.
Since `delta(y-eta)=lam delta(u-ue)`, the equation becomes
`Y''''-2Y''+Y=delta(u-ue)`. On both sides use the four homogeneous
functions from the uniform case, shifted to the ends of their own
intervals. Absence of higher delta derivatives requires continuous
`Y,Y',Y''`; integration across `ue` requires `[Y''']=1`.
Four exterior edge conditions plus these four matching conditions form
the eight equations in `y_line`. Evaluating the appropriate interval
solution gives continuous displacement and moments at the load line.
Moment scaling is `P_m/lam` rather than `c/lam^2`, because of the new
`W` scale; applying the same derivative laws gives `accumulate`.
All modes `m=1..=terms` occur. The load line is strictly between the
`y` edges; the observation point may lie on it for the finite sum.
