# Methods: annular

Both functions give `[w, slope, mr, mt, qr]` at `r` of an annular plate (outer radius `a` with a clamped or simply supported edge, inner radius `b`, inner edge free), with the signs of `circular_uniform`.

Method: the slope `phi = w'` is a particular solution plus `c1 rho + c2 / rho` (`rho = r / a`). The two constants follow from `Mr(b) = 0` and the outer edge condition (a 2 by 2 system solved in closed form). The shear `qr` follows from statics and `w = -integral of phi from r to a`. The exact order of operations is in the module comment of `src/annular.rs`.

## annular_uniform

The pressure `q` on `b <= r <= a`. Particular slope part: `rho^3 - 4 (b/a)^2 rho ln(r/a)`. Shear: `qr = -(q / 2) (r - b)(r + b) / r`.

Range: `a` > 0, `b` in `(0, a)`, `q` finite, `r` in `[b, a]`. Errors: `InvalidInput` for `a`, `b`, `q`, `r` in this order.

Source: derived from the axisymmetric plate equation; no text read; no full derivation here. Open gap.

## annular_inner_load

The total force `p` spread along the inner edge. Particular slope part: `rho ln(r/a)`. Shear: `qr = -p / (2 pi r)`.

Range: `a` > 0, `b` in `(0, a)`, `p` finite, `r` in `[b, a]`. Errors: `InvalidInput` for `a`, `b`, `p`, `r`.

Source: derived from the axisymmetric plate equation; no text read; no full derivation here. Open gap.
