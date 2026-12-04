package platesshells

import "math"

// annularGeom holds dimensionless geometry in the Rust operation order.
type annularGeom[T Float] struct {
	nu, a, b, r, rho, rho2, be2, lg, lb, om, omb, den T
}

func prepareAnnular[T Float](plate *Plate[T], a, b, load T, name string, r T) (annularGeom[T], error) {
	if err := checkPositive("a", a); err != nil {
		return annularGeom[T]{}, err
	}
	if !isFinite(b) || b <= 0 || b >= a {
		return annularGeom[T]{}, &InvalidInputError{Name: "b", Reason: "must be finite and in (0, a)"}
	}
	if err := checkFinite(name, load); err != nil {
		return annularGeom[T]{}, err
	}
	if err := checkRange("r", r, b, a); err != nil {
		return annularGeom[T]{}, err
	}
	nu, rho, be := plate.Nu, r/a, b/a
	lg, lb := lnRatio(r, a), lnRatio(b, a)
	rho2, be2 := rho*rho, be*be
	om, omb := (a-r)/a*((a+r)/a), (a-b)/a*((a+b)/a)
	den := T((1+nu)*be2) + (1 - nu)
	return annularGeom[T]{nu, a, b, r, rho, rho2, be2, lg, lb, om, omb, den}, nil
}

// AnnularUniform gives [w, slope, mr, mt, qr] under pressure q on the ring b <= r <= a,
// with a free inner edge and outer support edge. Use consistent length and force units:
// q is force/area, w is length, slope = dw/dr, moments are force, qr is force/length.
// With rho=r/a, beta=b/a, L=ln(r/a), the slope is
// q a^3/(16D) (rho^3 - 4 beta^2 rho L + c1 rho + c2/rho).
// The constants enforce mr(b)=0 and slope(a)=0 (clamped) or mr(a)=0 (supported).
// w = -integral_r^a slope(s) ds, mr = -D(d(slope)/dr+nu slope/r), mt = -D(slope/r+nu d(slope)/dr),
// and qr = -q(r^2-b^2)/(2r), evaluated with grouped gaps near the edge.
// InvalidInputError names "a" unless finite and > 0, "b" unless finite in (0,a),
// "q" unless finite, or "r" unless finite in [b,a], checked in that order.
func AnnularUniform[T Float](plate *Plate[T], edge Edge, a, b, q, r T) ([5]T, error) {
	g, err := prepareAnnular(plate, a, b, q, "q", r)
	if err != nil {
		return [5]T{}, err
	}
	nu, rho, rho2, be2 := g.nu, g.rho, g.rho2, g.be2
	lg, lb, om, omb := g.lg, g.lb, g.om, g.omb
	var c1, c2 T
	if edge == EdgeClamped {
		rhs1 := be2 * (T(4*(1+nu)*lb) + (1 - nu))
		c2 = -(T(rhs1+(1+nu)) * be2) / g.den
		c1 = -1 - c2
	} else {
		c2 = -(be2 * (T((3+nu)*omb) + T(4*(1+nu)*be2*lb))) / ((1 - nu) * omb)
		c1 = (T(4*be2) - (3 + nu) + T((1-nu)*c2)) / (1 + nu)
	}
	kk := q / plate.D * a * a * a / 16
	m := q * a * a / 16
	w := -(a * kk) * (T(om*(1+rho2)/4) + T(be2*om) + T(2*be2*rho2*lg) + T(c1*om/2) - T(c2*lg))
	slope := kk * (T(rho*rho2) - T(4*be2*rho*lg) + T(c1*rho) + c2/rho)
	mr := -(m * (T((3+nu)*rho2) - T(4*be2*(T((1+nu)*lg)+1)) + T((1+nu)*c1) - T((1-nu)*c2/rho2)))
	mt := -(m * (T((1+T(3*nu))*rho2) - T(4*be2*(T((1+nu)*lg)+nu)) + T((1+nu)*c1) + T((1-nu)*c2/rho2)))
	qr := -(q * a / 2) * ((r - b) / a * ((r + b) / a) / rho)
	return [5]T{w, slope, mr, mt, qr}, nil
}

// AnnularInnerLoad gives [w, slope, mr, mt, qr] for total force p spread on the free
// inner edge b; the outer edge a has support edge. Use consistent length and force units:
// p is force, w is length, slope = dw/dr, moments are force, qr is force/length.
// With rho=r/a and L=ln(r/a), slope = p a/(4 pi D) (rho L + c1 rho + c2/rho).
// The constants enforce mr(b)=0 and slope(a)=0 (clamped) or mr(a)=0 (supported).
// w = -integral_r^a slope(s) ds, mr = -D(d(slope)/dr+nu slope/r), mt = -D(slope/r+nu d(slope)/dr),
// and qr = -p/(2 pi r). The force p is a total force, not a force per length.
// InvalidInputError names "a" unless finite and > 0, "b" unless finite in (0,a),
// "p" unless finite, or "r" unless finite in [b,a], checked in that order.
func AnnularInnerLoad[T Float](plate *Plate[T], edge Edge, a, b, p, r T) ([5]T, error) {
	g, err := prepareAnnular(plate, a, b, p, "p", r)
	if err != nil {
		return [5]T{}, err
	}
	nu := g.nu
	var c1, c2 T
	if edge == EdgeClamped {
		c2 = (T((1+nu)*g.lb) + 1) * g.be2 / g.den
		c1 = -c2
	} else {
		c2 = (1 + nu) * g.lb * g.be2 / ((1 - nu) * g.omb)
		c1 = (-1 + T((1-nu)*c2)) / (1 + nu)
	}
	m := p / (4 * fromF64[T](math.Pi))
	kk := m * g.a / plate.D
	w := -(g.a * kk) * (-(g.om / 4) - T(g.rho2*g.lg/2) + T(c1*g.om/2) - T(c2*g.lg))
	slope := kk * (T(g.rho*g.lg) + T(c1*g.rho) + c2/g.rho)
	mr := -(m * (T((1+nu)*g.lg) + 1 + T((1+nu)*c1) - T((1-nu)*c2/g.rho2)))
	mt := -(m * (T((1+nu)*g.lg) + nu + T((1+nu)*c1) + T((1-nu)*c2/g.rho2)))
	qr := -(p / (2 * fromF64[T](math.Pi))) / g.r
	return [5]T{w, slope, mr, mt, qr}, nil
}
