package platesshells

import "math"

// SphericalDomeWeight gives [n_meridian, n_hoop] = [-g R/c, g R(1/c-cos(phi))],
// c=2 cos²(phi/2), with tension positive, in force/length. g is force/shell area,
// radius is length and phi is radians. InvalidInputError names, in order, "g"
// unless finite, "radius" unless finite and positive, or "phi" unless in [0,pi).
func SphericalDomeWeight[T Float](g, radius, phi T) ([2]T, error) {
	for _, err := range []error{checkFinite("g", g), checkPositive("radius", radius), checkRange("phi", phi, 0, T(math.Pi))} {
		if err != nil {
			return [2]T{}, err
		}
	}
	if phi >= T(math.Pi) {
		return [2]T{}, &InvalidInputError{Name: "phi", Reason: "must be less than pi"}
	}
	hc := cos(phi * 0.5)
	c := 2 * (hc * hc)
	return [2]T{-(g * radius) / c, g * radius * (1/c - cos(phi))}, nil
}

// SphericalDomeSnow gives [-s R/2, -(s R/2) cos(2 phi)], tension positive,
// in force/length. s is force/horizontal area, radius is length, phi is radians.
// InvalidInputError names, in order, "s" unless finite, "radius" unless finite
// and positive, or "phi" unless finite and in [0,pi/2].
func SphericalDomeSnow[T Float](s, radius, phi T) ([2]T, error) {
	for _, err := range []error{checkFinite("s", s), checkPositive("radius", radius), checkRange("phi", phi, 0, T(math.Pi)*0.5)} {
		if err != nil {
			return [2]T{}, err
		}
	}
	return [2]T{-(s * radius) / 2, -(s * radius / 2 * cos(2*phi))}, nil
}

// ConicalRoofWeight gives [-g s/(2 cos(alpha)), -g s sin²(alpha)/cos(alpha)],
// tension positive, in force/length. g is force/shell area, s is generator length,
// alpha is the apex half angle in radians. InvalidInputError names, in order,
// "g" unless finite, "alpha" unless finite in [0,pi/2), or "s" unless finite >=0.
func ConicalRoofWeight[T Float](g, alpha, s T) ([2]T, error) {
	if err := checkFinite("g", g); err != nil {
		return [2]T{}, err
	}
	halfPi := T(math.Pi) * 0.5
	if err := checkRange("alpha", alpha, 0, halfPi); err != nil {
		return [2]T{}, err
	}
	if alpha >= halfPi {
		return [2]T{}, &InvalidInputError{Name: "alpha", Reason: "must be less than pi / 2"}
	}
	if err := checked("s", "must be finite and in its stated range", isFinite(s) && s >= 0); err != nil {
		return [2]T{}, err
	}
	c, sa := cos(alpha), sin(alpha)
	return [2]T{-(g * s / c / 2), -(g * s * (sa * sa) / c)}, nil
}
