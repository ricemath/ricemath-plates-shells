# Methods: plate

## Plate::new

Calculates the plate description from `e` (Young's modulus, pressure unit), `h` (thickness, length unit) and `nu` (Poisson's ratio, no unit), and its flexural rigidity `d`.

**Definition.** `D = E h^3 / (12 (1 - nu^2))`, the flexural rigidity of a thin plate. The code writes it as `((E h) h) h / (12 ((1 - nu)(1 + nu)))`, so that `1 - nu^2` has no cancellation near `nu = 1` (the code allows `nu` up to 0.5).

Steps: check `e` and `h` finite and > 0, `nu` finite and in `(-1, 0.5]`, then compute `d` and check that it is finite and > 0 in the type. Errors: `InvalidInput` with the name `"e"`, `"h"` or `"nu"`; `"h"` when `d` is not finite and > 0.
