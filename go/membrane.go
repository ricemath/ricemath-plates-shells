package platesshells

import "math"

// SpherePressure gives [p radius/2, p radius/2], meridian then hoop, in force/length.
// p is force/area, radius length. InvalidInputError checks p finite then radius finite >0.
func SpherePressure[T Float](p T, radius T) ([2]T, error) {
	for _, err := range []error{checkFinite("p", p), checkPositive("radius", radius)} {
		if err != nil {
			return [2]T{}, err
		}
	}
	n := p * radius / 2
	return [2]T{n, n}, nil
}

// CylinderPressure gives [p radius/2, p radius], axial then hoop, in force/length.
// p is force/area, radius length. InvalidInputError checks p finite then radius finite >0.
func CylinderPressure[T Float](p T, radius T) ([2]T, error) {
	v, err := SpherePressure(p, radius)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{v[0], p * radius}, nil
}

// ConePressure gives [p r0/cos(alpha)/2, p r0/cos(alpha)] in force/length.
// p is force/area, r0 length, alpha radians. InvalidInputError checks p finite,
// alpha finite in [0,pi/2), then r0 finite >0, in that order.
func ConePressure[T Float](p T, alpha T, r0 T) ([2]T, error) {
	for _, err := range []error{checkFinite("p", p), checkFinite("alpha", alpha), checked("alpha", "must be in [0, pi / 2)", alpha >= 0 && alpha < T(math.Pi)*0.5), checkPositive("r0", r0)} {
		if err != nil {
			return [2]T{}, err
		}
	}
	c := cos(alpha)
	return [2]T{p * r0 / c / 2, p * r0 / c}, nil
}

// EllipsoidPressure gives [p r2/2, p r2 (b²-(a-b)(a+b)sin²(phi))/(2b²)],
// r2=a/hypot(a sin(phi),b cos(phi))*a, in force/length. p is force/area,
// a,b lengths, phi radians. InvalidInputError checks p finite, a,b finite >0,
// then phi finite in [0,pi], in that order.
func EllipsoidPressure[T Float](p T, a T, b T, phi T) ([2]T, error) {
	for _, err := range []error{checkFinite("p", p), checkPositive("a", a), checkPositive("b", b), checkRange("phi", phi, 0, T(math.Pi))} {
		if err != nil {
			return [2]T{}, err
		}
	}
	s := sin(phi)
	gg := hypot(a*s, b*cos(phi))
	r2 := a / gg * a
	return [2]T{p * r2 / 2, p * r2 * (T(b*b) - T((a-b)*(a+b)*(s*s))) / (2 * b * b)}, nil
}

// TorusPressure gives [p a (r+r0)/(2r), p a/2], r=r0+a sin(phi), in force/length.
// p is force/area, a,r0 lengths, phi radians. InvalidInputError checks p finite,
// a finite >0, r0 finite >a, then phi finite, in that order.
func TorusPressure[T Float](p T, a T, r0 T, phi T) ([2]T, error) {
	for _, err := range []error{checkFinite("p", p), checkPositive("a", a), checkFinite("r0", r0), checked("r0", "must be greater than a", r0 > a), checkFinite("phi", phi)} {
		if err != nil {
			return [2]T{}, err
		}
	}
	r := r0 + T(a*sin(phi))
	return [2]T{p * a * (r + r0) / (2 * r), p * a / 2}, nil
}
