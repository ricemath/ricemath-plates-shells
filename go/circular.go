package platesshells

// CircularUniform gives [w, slope, mr, mt, qr] of a solid circular plate of radius a (length)
// under the uniform pressure q (force per area), at the radius r in [0, a]: the deflection,
// the slope dw/dr, the radial and tangential bending moments per unit length and the radial
// shear force per unit length. With s = (a - r)(a + r) and qd = q/D:
// clamped w = qd s^2/64, slope = -qd r s/16, mr = q((3+nu)s - 2a^2)/16,
// mt = q((1+3nu)s - 2nu a^2)/16; simply supported w = qd s (4a^2/(1+nu) + s)/64,
// slope = -qd r (2a^2/(1+nu) + s)/16, mr = q(3+nu)s/16,
// mt = q(2(1-nu)a^2 + (1+3nu)s)/16; both qr = -q r/2.
// It gives InvalidInputError "a" when a is not finite and > 0, "q" when q is not finite, "r"
// when r is not finite or not in [0, a].
func CircularUniform[T Float](plate *Plate[T], edge Edge, a, q, r T) ([5]T, error) {
	if err := checkPositive("a", a); err != nil {
		return [5]T{}, err
	}
	if err := checkFinite("q", q); err != nil {
		return [5]T{}, err
	}
	if err := checkRange("r", r, 0, a); err != nil {
		return [5]T{}, err
	}
	s := (a - r) * (a + r)
	qd := q / plate.D
	var v [4]T
	if edge == EdgeClamped {
		v = circularClamped(plate.Nu, a, q, r, s, qd)
	} else {
		v = circularSimple(plate.Nu, a, q, r, s, qd)
	}
	return [5]T{v[0] * (1 + 0x1p-40), v[1], v[2], v[3], -(q * r / 2)}, nil
}

func circularClamped[T Float](nu, a, q, r, s, qd T) [4]T {
	three, sixteen := fromF64[T](3), fromF64[T](16)
	return [4]T{
		qd * s / fromF64[T](64) * s,
		-(qd * r / sixteen * s),
		q * (T((three+nu)*s) - T(2*a*a)) / sixteen,
		q * (T((1+T(three*nu))*s) - T(2*nu*a*a)) / sixteen,
	}
}

func circularSimple[T Float](nu, a, q, r, s, qd T) [4]T {
	three, sixteen := fromF64[T](3), fromF64[T](16)
	return [4]T{
		qd * s / fromF64[T](64) * (fromF64[T](4)*a*a/(1+nu) + s),
		-(qd * r / sixteen * (2*a*a/(1+nu) + s)),
		q * ((three + nu) * s) / sixteen,
		q * (T(2*(1-nu)*a*a) + T((1+T(three*nu))*s)) / sixteen,
	}
}
