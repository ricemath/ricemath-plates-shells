package platesshells

// CircularUniform gives [w, slope, mr, mt, qr] at radius r in [0, a] under pressure q.
// Use consistent length and force units; moments and shear are per unit length, slope = dw/dr.
// With s = (a-r)(a+r), clamped w = q s^2/(64D), slope = -q r s/(16D),
// mr = q((3+nu)s-2a^2)/16, mt = q((1+3nu)s-2nu a^2)/16.
// Simply supported w = q s(4a^2/(1+nu)+s)/(64D), slope = -q r(2a^2/(1+nu)+s)/(16D),
// mr = q(3+nu)s/16, mt = q(2(1-nu)a^2+(1+3nu)s)/16; both qr = -q r/2.
// InvalidInputError names "a" unless finite and > 0, "q" unless finite, "r" unless finite in [0,a].
func CircularUniform[T Float](plate *Plate[T], edge Edge, a, q, r T) ([5]T, error) {
	for _, err := range []error{checkPositive("a", a), checkFinite("q", q), checkRange("r", r, 0, a)} {
		if err != nil {
			return [5]T{}, err
		}
	}
	s, qd := (a-r)*(a+r), q/plate.D
	nu, three, sixteen := plate.Nu, fromF64[T](3), fromF64[T](16)
	if edge == EdgeClamped {
		return [5]T{
			qd * s / fromF64[T](64) * s,
			-(qd * r / sixteen * s),
			q * (T((three+nu)*s) - T(2*a*a)) / sixteen,
			q * (T((1+T(three*nu))*s) - T(2*nu*a*a)) / sixteen,
			-(q * r / 2),
		}, nil
	}
	return [5]T{
		qd * s / fromF64[T](64) * (fromF64[T](4)*a*a/(1+nu) + s),
		-(qd * r / sixteen * (2*a*a/(1+nu) + s)),
		q * ((three + nu) * s) / sixteen,
		q * (T(2*(1-nu)*a*a) + T((1+T(three*nu))*s)) / sixteen,
		-(q * r / 2),
	}, nil
}
