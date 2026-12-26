# Methods: dome

All three give `[N_phi, N_theta]`, force per length, of a shell of revolution under a load per area. Negative values are compression.

## spherical_dome_weight

Weight `g` per shell area, dome radius `radius`, angle `phi` from the crown. `N_phi = -g R / (1 + cos phi)`, `N_theta = g R (1 / (1 + cos phi) - cos phi)`. The code writes `1 + cos phi` as `2 cos^2(phi / 2)`. Range: `g` finite, `radius` > 0, `phi` in `[0, pi)`. Errors: `InvalidInput` for `g`, `radius`, `phi`.

**Derivation.** The cap area is `2 pi R^2(1-cos(phi))` and its cut
radius is `r=R sin(phi)`. With tensile force positive, vertical balance is
`2 pi r N_phi sin(phi)=-2 pi g R^2(1-cos(phi))`.
Cancel `sin^2(phi)=(1-cos(phi))(1+cos(phi))` to obtain
`N_phi=-g R/(1+cos(phi))`. Normal balance is
`(N_phi+N_theta)/R=-g cos(phi)`, giving the stated hoop force.
The crown limit gives both forces `-g R/2`. The identity
`1+cos(phi)=2 cos^2(phi/2)` avoids cancellation near the excluded
endpoint `phi=pi`, where the forces diverge. `g` is force per shell
area, so the membrane forces are force per length.

## spherical_dome_snow

Snow load `s` per horizontal area. `N_phi = -s R / 2`, `N_theta = -(s R / 2) cos(2 phi)`. Range: `s` finite, `radius` > 0, `phi` in `[0, pi/2]`. Errors: `InvalidInput`.

**Derivation.** Snow `s` per horizontal area gives cap load
`s pi R^2 sin^2(phi)`. Vertical balance
`2 pi R sin^2(phi) N_phi=-s pi R^2 sin^2(phi)` gives
`N_phi=-s R/2`, including the crown by continuity. Conversion from
horizontal area to shell area supplies one factor `cos(phi)` and normal
projection another. Normal balance is therefore
`(N_phi+N_theta)/R=-s cos^2(phi)`, yielding
`N_theta=-s R cos(2phi)/2`. On the permitted interval `0<=phi<=pi/2`,
the rim hoop force is `+s R/2`. Signed `s` reverses both forces.

## conical_roof_weight

Weight `g` per shell area, half-angle `alpha` (in `[0, pi/2)`), slant distance `s >= 0` from the apex. `N_s = -g s / (2 cos alpha)`, `N_theta = -g s sin^2(alpha) / cos(alpha)`. Errors: `InvalidInput` for `g`, `alpha`, `s`.

**Derivation.** For slant coordinate `s`, circle radius and cap area are
`s sin(alpha)` and `pi s^2 sin(alpha)`. The meridian tangent has vertical
component `cos(alpha)`, so
`2 pi s sin(alpha) N_s cos(alpha)=-g pi s^2 sin(alpha)`.
Thus `N_s=-g s/(2 cos(alpha))`. Meridian curvature is zero,
circumferential radius is `s tan(alpha)`, and normal load is
`g sin(alpha)`. Normal balance then gives
`N_theta=-g sin(alpha) s tan(alpha)=-g s sin^2(alpha)/cos(alpha)`.
The code extends these limits continuously to `alpha=0` and `s=0`.
It excludes `alpha=pi/2`, where vertical equilibrium requires unbounded
meridian force. Compression is negative.
