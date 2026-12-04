package platesshells

import "math"

// CircularPoint gives [w, slope, mr, mt, qr] under a central force p at radius r.
// Lengths a and r use one unit; p is force, w is length, slope is dimensionless,
// moments are force and qr is force/length. With rho=r/a, lg=ln(r/a), om=1-rho^2,
// k=p*a^2/(16*pi*D), clamped w=k*(2*rho^2*lg+om); simply supported
// w=k*((3+nu)/(1+nu)*om+2*rho^2*lg). Both have qr=-p/(2*pi*r).
// InvalidInputError names "a" unless finite and positive, "p" unless finite,
// or "r" unless finite in (0,a], checked in that order. Moments diverge at r=0.
func CircularPoint[T Float](plate *Plate[T], edge Edge, a, p, r T) ([5]T, error) {
	for _, err := range []error{checkPositive("a", a), checkFinite("p", p), checkPositive("r", r), checkRange("r", r, 0, a)} {
		if err != nil {
			return [5]T{}, err
		}
	}
	nu, pi := plate.Nu, fromF64[T](math.Pi)
	rho, lg := r/a, lnRatio(r, a)
	om := (a - r) / a * ((a + r) / a)
	k := p / (16 * pi) * (a * a) / plate.D
	m4, sk := p/(4*pi), p/(4*pi)*r/plate.D
	if edge == EdgeClamped {
		return [5]T{
			k * (T(2*rho*rho*lg) + om), sk * lg,
			-(m4 * (1 + T((1+nu)*lg))), -(m4 * (nu + T((1+nu)*lg))), -(p / (2 * pi)) / r,
		}, nil
	}
	cc := (3 + nu) / (1 + nu)
	return [5]T{
		k * (T(cc*om) + T(2*rho*rho*lg)), sk * (lg - 1/(1+nu)),
		-(m4 * (1 + nu) * lg), m4 * ((1 - nu) - T((1+nu)*lg)), -(p / (2 * pi)) / r,
	}, nil
}

// CircularPatch gives [w, slope, mr, mt, qr] under pressure q on the central disk r<=c.
// Lengths a, c and r use one unit; q is force/area, w is length, slope is dimensionless,
// moments are force and qr is force/length. With g=c/a, rho=r/a and lg=ln(c/a),
// k1=4*g^2*lg-g^4 (clamped), or ((1-nu)*g^4+4*g^2*((1+nu)*lg-1))/(1+nu).
// Inside slope=q*a^3/(16*D)*rho*(rho^2+k1); outside replace rho*(rho^2+k1)
// by g^4/rho+4*g^2*rho*ln(r/c)+k1*rho. Shear is -q*r/2 inside, -q*c^2/(2*r) outside.
// InvalidInputError names "a" unless finite and positive, "q" unless finite,
// "c" unless finite in (0,a], or "r" unless finite in [0,a], checked in that order.
func CircularPatch[T Float](plate *Plate[T], edge Edge, a, q, c, r T) ([5]T, error) {
	for _, err := range []error{checkPositive("a", a), checkFinite("q", q), checkPositive("c", c), checkRange("c", c, 0, a), checkRange("r", r, 0, a)} {
		if err != nil {
			return [5]T{}, err
		}
	}
	nu, g, rho, lg := plate.Nu, c/a, r/a, lnRatio(c, a)
	g2, rho2 := g*g, rho*rho
	g4 := g2 * g2
	k1 := T(4*g2*lg) - g4
	if edge != EdgeClamped {
		k1 = (T((1-nu)*g4) + T(4*g2*(T((1+nu)*lg)-1))) / (1 + nu)
	}
	kk, m16 := q/plate.D*a*a*a/16, q*a*a/16
	omg := (a - c) / a * ((a + c) / a)
	if r <= c {
		wg := -(a * kk) * (-T((g4+T(2*g2))*lg) + T((k1/2-g2)*omg))
		d2 := (c - r) / a * ((c + r) / a)
		w := wg - T(a*kk*(d2*((g2+rho2)/4+k1/2)))
		slope := kk * rho * (rho2 + k1)
		mr := -(m16 * (T((3+nu)*rho2) + T((1+nu)*k1)))
		mt := -(m16 * (T((1+T(3*nu))*rho2) + T((1+nu)*k1)))
		return [5]T{w, slope, mr, mt, -(q * r) / 2}, nil
	}
	lr, lrg := lnRatio(r, a), lnRatio(r, c)
	om := (a - r) / a * ((a + r) / a)
	w := -(a * kk) * (-T(g4*lr) - T(2*g2*lg) - T(2*g2*rho2*lrg) + T((k1/2-g2)*om))
	slope := kk * (g4/rho + T(4*g2*rho*lrg) + T(k1*rho))
	mr := -(m16 * (T(4*g2*(T((1+nu)*lrg)+1)) + T((1+nu)*k1) - (1-nu)*g4/rho2))
	mt := -(m16 * (T(4*g2*(T((1+nu)*lrg)+nu)) + T((1+nu)*k1) + (1-nu)*g4/rho2))
	return [5]T{w, slope, mr, mt, -(q * c * (c / r)) / 2}, nil
}
