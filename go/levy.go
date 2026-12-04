package platesshells

import "math"

// LevySimplySupported gives [w,mx,my,mxy] for a uniform pressure q, all edges
// simply supported. It sums odd m<=terms: w_m=q_m/(D lam^4) Y(lam y) sin(lam x),
// q_m=4q/(m pi), lam=m pi/a, t=lam b/2, Y(s)=1+A cosh(s)+B s sinh(s),
// B=1/(2 cosh(t)), A=-(2+t tanh(t))/(2 cosh(t)); moments are -D times curvature.
// Use consistent units: size=[a,b], at=[x,y] and w are lengths, q force/area,
// moments force. InvalidInputError checks "size" finite positive, "q" finite,
// "at" finite in [0,a] x [-b/2,b/2], then "terms" >=1, in that order.
func LevySimplySupported[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error) {
	return levy(plate, size, q, at, terms, EdgeSimplySupported)
}

// LevyClamped gives [w,mx,my,mxy] with x edges simply supported and y edges
// clamped. It uses the LevySimplySupported series with B=sinh(t)/(t+sinh(t)cosh(t)),
// A=-(sinh(t)+t cosh(t))/(t+sinh(t)cosh(t)), evaluated with exponential ratios.
// size, at and w are lengths, q force/area, moments force, in consistent units.
// InvalidInputError checks "size" finite positive, "q" finite, "at" finite in
// [0,a] x [-b/2,b/2], then "terms" >=1, in that order.
func LevyClamped[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error) {
	return levy(plate, size, q, at, terms, EdgeClamped)
}

func levyShape[T Float](t, s T, edge Edge) (T, T, T) {
	e, fs, gt := exp(-(t - s)), exp(-(2 * s)), exp(-(2 * t))
	ems, emt := expM1(-(2 * s)), expM1(-(2 * t))
	ch, sh := e*(1+fs)/(1+gt), -(e*ems)/(1+gt)
	if edge == EdgeSimplySupported {
		th := -emt / (1 + gt)
		hh := (2 + T(t*th)) / 2
		yh := (1 - T(hh*ch)) + T(s/2*sh)
		y1 := -T(hh*sh) + (sh+T(s*ch))/2
		y2 := T(s/2*sh) - T(t*th/2*ch)
		return yh, y1, y2
	}
	den := 1 - 4*t*gt/expM1(-(4*t))
	cs, ss := -(e*(1+fs))/emt, e*ems/emt
	yh := 1 - ((ch+T(t*cs))-T(s*sh))/den
	y1 := (T(s*ch) - T(t*ss)) / den
	y2 := ((ch - T(t*cs)) + T(s*sh)) / den
	return yh, y1, y2
}

func levy[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32, edge Edge) ([4]T, error) {
	a, b, x, y := size[0], size[1], at[0], at[1]
	for _, err := range []error{checkPositive("size", a), checkPositive("size", b), checkFinite("q", q), checkRange("at", x, 0, a), checkRange("at", y, -(b / 2), b/2)} {
		if err != nil {
			return [4]T{}, err
		}
	}
	if terms == 0 {
		return [4]T{}, &InvalidInputError{Name: "terms", Reason: "must be at least 1"}
	}
	sg := T(1)
	if y < 0 {
		sg = -1
	}
	var v [4]T
	// A wider counter keeps the inclusive odd range finite at MaxUint32.
	for m := uint64(1); m <= uint64(terms); m += 2 {
		mf := T(m)
		lam := T(math.Pi) * mf / a
		t, s := lam*b*0.5, lam*abs(y)
		qm2 := 4 * q / (mf * T(math.Pi)) / (lam * lam)
		wfac := qm2 / (plate.D * (lam * lam))
		yh, y1, y2 := levyShape(t, s, edge)
		sx, cx := sin(lam*x), cos(lam*x)
		v[0] = v[0] + T(wfac*yh*sx)
		v[1] = v[1] + T(qm2*(yh-T(plate.Nu*y2))*sx)
		v[2] = v[2] + T(qm2*(T(plate.Nu*yh)-y2)*sx)
		v[3] = v[3] + T(-((1 - plate.Nu) * qm2 * sg * y1 * cx))
	}
	return v, nil
}
