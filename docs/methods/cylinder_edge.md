# Methods: cylinder_edge

## cylinder_edge

Calculates `[w, slope, mx, qx]` at the distance `x` from the loaded edge of a long thin circular cylinder (radius `radius`, wall `plate`) under an edge moment `m0` and an edge shear force `q0`, both per length of circumference.

Equation: `D w'''' + (E h / R^2) w = 0` with the decaying solution, `beta^4 = 3 (1 - nu^2) / (R^2 h^2)`, `Mx = -D w''`, `Qx = -D w'''`, `Mx(0) = m0`, `Qx(0) = q0`. With `e = exp(-beta x)`, `f1 = e cos(beta x)`, `f2 = e sin(beta x)`:
`w = (beta m0 (f2 - f1) - q0 f1) / (2 beta^3 D)`, `slope = (2 beta m0 f1 + q0 (f1 + f2)) / (2 beta^2 D)`, `mx = m0 (f1 + f2) + q0 f2 / beta`, `qx = q0 (f1 - f2) - 2 beta m0 f2`.

Steps: `beta` is computed as `sqrt(sqrt(3 (1 - nu)(1 + nu))) / sqrt(radius h)`, then the four lines above. Range: `radius` finite and > 0, `m0` and `q0` finite, `x` finite and >= 0. Errors: `InvalidInput` for these inputs in that order.

**Derivation.** Choose `w` positive inward; the hoop force is `N_theta=-E h w/R` and its
restoring stiffness per area is `E h/R^2`. Axial beam strips therefore obey `D w''''+(E
h/R^2)w=0`. Writing `4 beta^4=E h/(D R^2)` and substituting the plate rigidity gives
`beta^4=3(1-nu^2)/(R^2 h^2)`. The decaying characteristic roots are `-beta +/- i beta`, so
`w=A f1+B f2` with the stated `f1,f2`. Their derivatives are `f1'=-beta(f1+f2)`,
`f2'=beta(f1-f2)`. Consequently `w''(0)=-2 beta^2 B`, `w'''(0)=2 beta^3(A+B)`. Using `Mx=-D
w''`, `Qx=-D w'''`, the prescribed edge values require `B=m0/(2 beta^2 D)`, `A=-(q0+beta
m0)/(2 beta^3 D)`. Substitution gives the stated `w`; the first-derivative identities give
`slope`, then two and three derivatives give the stated `mx,qx`. Thus `mx(0)=m0`,
`qx(0)=q0`, and all outputs decay at infinity. `beta` has inverse-length units, giving
length for `w` and force per length for `qx`.
