# Methods: circular_offcentre

## circular_offcentre

Calculates `[w, mr, mt, mrt]` at `(r, theta)` of a solid circular plate (radius `a`, simply supported or clamped) under a point force `p` at radius `c` on the line `theta = 0`.

Equation: the load is `p / (2 pi c) delta(r - c) (1 + 2 sum cos(n theta))`, so `w = (p a^2 / (2 pi D)) sum e_n u_n(x) cos(n theta)` with `x = r / a`, `e_0 = 1`, `e_n = 2`. Each `u_n` is the regular pair `x^n`, `x^(n+2)` plus a jump part `xi^2 h_n(x / xi)` (`xi = c / a`) of the radial biharmonic equation; the jump of `u'''` at `x = xi` is `1 / xi`. The edge conditions at `x = 1` fix the regular pair: clamped `u = u' = 0`; simply supported `u = 0`, `u'' + nu u' = 0`. For `n >= 2` the code uses decaying terms outside the load circle and the ratio `(x / xi)^n` inside, so no large terms cancel; the angle uses the recurrence for `cos(n theta)` and `sin(n theta)`.

The sum is the partial sum for `n = 0 ..= terms`; it converges like `(min(r, c) / max(r, c))^n`. Range: `a` > 0, `p` finite, `c` in `[0, a)`, `r` in `(0, a]` and not the load point, `terms >= 1`. Errors: `InvalidInput` for `a`, `p`, `c`, `at`, `terms`. For `c = 0` it gives the result of `circular_point` and `mrt = 0`.

Source: derived in the module doc of `src/circular_offcentre.rs`; the full derivation is not in this section. Open gap.
