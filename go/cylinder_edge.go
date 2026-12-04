package platesshells

// CylinderEdge gives [w, slope, mx, qx] at distance x>=0 from a long cylinder's loaded edge.
// Use consistent length and force units: radius, x, plate.H and w are lengths,
// loads=[m0,q0] has moment/length and force/length, slope is dimensionless.
// With beta^4=3*(1-nu^2)/(radius^2*h^2), f1=exp(-beta*x)*cos(beta*x),
// f2=exp(-beta*x)*sin(beta*x), w=(beta*m0*(f2-f1)-q0*f1)/(2*beta^3*D),
// mx=m0*(f1+f2)+q0/beta*f2, qx=q0*(f1-f2)-2*beta*m0*f2.
// InvalidInputError names "radius" unless finite and positive, "m0" or "q0"
// unless finite, or "x" unless finite and nonnegative, checked in that order.
func CylinderEdge[T Float](plate *Plate[T], radius T, loads [2]T, x T) ([4]T, error) {
	m0, q0 := loads[0], loads[1]
	for _, err := range []error{checkPositive("radius", radius), checkFinite("m0", m0), checkFinite("q0", q0), checked("x", "must be finite and in its stated range", isFinite(x) && x >= 0)} {
		if err != nil {
			return [4]T{}, err
		}
	}
	nu, h, d := plate.Nu, plate.H, plate.D
	be := sqrt(sqrt(3*((1-nu)*(1+nu)))) / sqrt(radius*h)
	bx := be * x
	e := exp(-bx)
	f1, f2 := e*cos(bx), e*sin(bx)
	w := (T(be*m0*(f2-f1)) - T(q0*f1)) / (2 * be * be * be * d)
	slope := (T(2*be*m0*f1) + T(q0*(f1+f2))) / (2 * be * be * d)
	mx := T(m0*(f1+f2)) + T(q0/be*f2)
	qx := T(q0*(f1-f2)) - T(2*be*m0*f2)
	return [4]T{w, slope, mx, qx}, nil
}
