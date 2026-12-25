# Methods: cylinder_edge

## cylinder_edge

Calculates `[w, slope, mx, qx]` at the distance `x` from the loaded edge of a long thin circular cylinder (radius `radius`, wall `plate`) under an edge moment `m0` and an edge shear force `q0`, both per length of circumference.

Equation: `D w'''' + (E h / R^2) w = 0` with the decaying solution, `beta^4 = 3 (1 - nu^2) / (R^2 h^2)`, `Mx = -D w''`, `Qx = -D w'''`, `Mx(0) = m0`, `Qx(0) = q0`. With `e = exp(-beta x)`, `f1 = e cos(beta x)`, `f2 = e sin(beta x)`:
`w = (beta m0 (f2 - f1) - q0 f1) / (2 beta^3 D)`, `slope = (2 beta m0 f1 + q0 (f1 + f2)) / (2 beta^2 D)`, `mx = m0 (f1 + f2) + q0 f2 / beta`, `qx = q0 (f1 - f2) - 2 beta m0 f2`.

Steps: `beta` is computed as `sqrt(sqrt(3 (1 - nu)(1 + nu))) / sqrt(radius h)`, then the four lines above. Range: `radius` finite and > 0, `m0` and `q0` finite, `x` finite and >= 0. Errors: `InvalidInput` for these inputs in that order.

Source: the book of Timoshenko and Woinowsky-Krieger is the planned source; it was not read. Open gap.
