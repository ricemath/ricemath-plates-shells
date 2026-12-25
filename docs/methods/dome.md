# Methods: dome

All three give `[N_phi, N_theta]`, force per length, of a shell of revolution under a load per area. Negative values are compression.

## spherical_dome_weight

Weight `g` per shell area, dome radius `radius`, angle `phi` from the crown. `N_phi = -g R / (1 + cos phi)`, `N_theta = g R (1 / (1 + cos phi) - cos phi)`. The code writes `1 + cos phi` as `2 cos^2(phi / 2)`. Range: `g` finite, `radius` > 0, `phi` in `[0, pi)`. Errors: `InvalidInput` for `g`, `radius`, `phi`.

Source: book of Timoshenko and Woinowsky-Krieger, not read; no full derivation here. Open gap.

## spherical_dome_snow

Snow load `s` per horizontal area. `N_phi = -s R / 2`, `N_theta = -(s R / 2) cos(2 phi)`. Range: `s` finite, `radius` > 0, `phi` in `[0, pi/2]`. Errors: `InvalidInput`.

Source: as above. Open gap.

## conical_roof_weight

Weight `g` per shell area, half-angle `alpha` (in `[0, pi/2)`), slant distance `s >= 0` from the apex. `N_s = -g s / (2 cos alpha)`, `N_theta = -g s sin^2(alpha) / cos(alpha)`. Errors: `InvalidInput` for `g`, `alpha`, `s`.

Source: as above. Open gap.
