package platesshells

import "math"

// AnnularEdge is the axisymmetric edge condition of an annular plate edge.
type AnnularEdge int

// The four edge conditions, in the order of the Rust enum.
const (
	// AnnularSimplySupported has zero deflection and radial moment.
	AnnularSimplySupported AnnularEdge = iota
	// AnnularClamped has zero deflection and radial slope.
	AnnularClamped
	// AnnularGuided has zero radial slope and shear.
	AnnularGuided
	// AnnularFree has zero radial moment and shear.
	AnnularFree
)

// AnnularUniformEdges gives [w, slope, mr, mt, qr] for uniform pressure q on the ring
// b <= r <= a with independent edges [inner, outer]. Use consistent length and force units:
// q is force/area, w is length, slope is radians, moments are force and qr is force/length.
// At least one edge must be simply supported or clamped. The work is in float64.
// InvalidInputError names "edges", "a", "b", "q" or "r" (in that order), or "result" for a
// singular system or a nonfinite result.
func AnnularUniformEdges[T Float](plate *Plate[T], edges [2]AnnularEdge, a, b, q, r T) ([5]T, error) {
	if err := validateAnnular(edges, a, b); err != nil {
		return [5]T{}, err
	}
	if err := checkFinite("q", q); err != nil {
		return [5]T{}, err
	}
	if err := checkRange("r", r, b, a); err != nil {
		return [5]T{}, err
	}
	if outer, ok := legacyAnnularEdge(edges); ok {
		return AnnularUniform(plate, outer, a, b, q, r)
	}
	aa := float64(a)
	scale := float64(q) / float64(plate.D) * aa * aa * aa * aa
	return evaluateAnnular(plate, edges, [3]float64{aa, float64(b), float64(r)}, nil, scale)
}

// AnnularRing gives [w, slope, mr, mt, qr] for a total force p spread on the ring at radius c,
// with independent edges [inner, outer]. Units and errors are as for AnnularUniformEdges;
// InvalidInputError also names "p" and "c" (finite in [b,a]). At r=c the shear is the
// outer-side limit.
func AnnularRing[T Float](plate *Plate[T], edges [2]AnnularEdge, a, b, p, c, r T) ([5]T, error) {
	if err := validateAnnular(edges, a, b); err != nil {
		return [5]T{}, err
	}
	for _, err := range []error{checkFinite("p", p), checkRange("c", c, b, a), checkRange("r", r, b, a)} {
		if err != nil {
			return [5]T{}, err
		}
	}
	if c == b {
		if outer, ok := legacyAnnularEdge(edges); ok {
			return AnnularInnerLoad(plate, outer, a, b, p, r)
		}
	}
	aa := float64(a)
	scale := float64(p) / (2 * math.Pi * float64(plate.D)) * aa * aa
	ring := float64(c) / aa
	return evaluateAnnular(plate, edges, [3]float64{aa, float64(b), float64(r)}, &ring, scale)
}

func legacyAnnularEdge(edges [2]AnnularEdge) (Edge, bool) {
	if edges[0] != AnnularFree {
		return 0, false
	}
	switch edges[1] {
	case AnnularSimplySupported:
		return EdgeSimplySupported, true
	case AnnularClamped:
		return EdgeClamped, true
	case AnnularGuided, AnnularFree:
		return 0, false
	}
	return 0, false
}

func validateAnnular[T Float](edges [2]AnnularEdge, a, b T) error {
	restrained := false
	for _, e := range edges {
		restrained = restrained || e == AnnularSimplySupported || e == AnnularClamped
	}
	if !restrained {
		return &InvalidInputError{Name: "edges", Reason: "at least one edge must restrain deflection"}
	}
	if err := checkPositive("a", a); err != nil {
		return err
	}
	if err := checkPositive("b", b); err != nil {
		return err
	}
	if b >= a {
		return &InvalidInputError{Name: "b", Reason: "must be less than a"}
	}
	return nil
}

// annularRemainders gives the three Taylor remainders of the homogeneous columns.
func annularRemainders(t float64) [3]float64 {
	if math.Abs(t) > 0.5 {
		e := math.Exp(2 * t)
		return [3]float64{math.Expm1(2*t) - 2*t, e*(t-1) + t + 1, e*(2*t-1) + 1}
	}
	power := 2 * t * t
	second, third, derivative := power, 0.0, 0.0
	for n := 3; n <= 32; n++ {
		power *= 2 * t / float64(n)
		second += power
		third += power * (float64(n)/2 - 1)
	}
	term := 2 * t * t
	for n := 2; n <= 32; n++ {
		derivative += term * float64(n-1)
		term *= 2 * t / float64(n+1)
	}
	return [3]float64{second, third, derivative}
}

func annularBasis(x, b float64) [4][4]float64 {
	lg := lnRatio(x, b)
	span := -math.Log(b)
	rem := annularRemainders(lg)
	second, third, derivative := rem[0], rem[1], rem[2]
	e := math.Exp(2 * lg)
	s2 := span * span
	s3 := s2 * span
	return [4][4]float64{
		{1, 0, 0, 0},
		{lg / span, 1 / (x * span), -1 / (x * x * span), 0},
		{second / s2, 2 * math.Expm1(2*lg) / (x * s2), (2*e + 2) / (x * x * s2), 0},
		{third / s3, derivative / (x * s3), (4*lg*e - derivative) / (x * x * s3), 4 / (b * b * x * s3)},
	}
}

func annularPressureParticular(x, b float64) [4]float64 {
	t := lnRatio(x, b)
	b4 := b * b * b * b
	if t == 0 {
		return [4]float64{}
	}
	var w, first, second float64
	if math.Abs(t) <= 0.5 {
		power4, power2 := 1.0, 1.0
		for n := 1; n <= 48; n++ {
			nf := float64(n)
			power4 *= 4 * t / nf
			power2 *= 2 * t / nf
			if n >= 4 {
				term := (power4 + 4*(1-nf)*power2) / 64
				w += term
				first += nf * term / t
				second += nf * (nf - 1) * term / t / t
			}
		}
	} else {
		e2 := math.Exp(2 * t)
		e4 := e2 * e2
		w = (e4 + 4*e2 - 5 - 4*t - 8*t*e2) / 64
		first = (4*e4 - 16*t*e2 - 4) / 64
		second = (16*e4 - 16*e2*(1+2*t)) / 64
	}
	return [4]float64{b4 * w, b4 * first / x, b4 * (second - first) / x / x, b * b * math.Expm1(2*t) / (2 * x)}
}

func annularParticular(x, b float64, ring *float64) [4]float64 {
	if ring == nil {
		return annularPressureParticular(x, b)
	}
	c := *ring
	if x < c {
		return [4]float64{}
	}
	lg := lnRatio(x, c)
	rem := annularRemainders(lg)
	third, derivative := rem[1], rem[2]
	factor := c * c / 4
	return [4]float64{
		factor * third,
		factor * derivative / x,
		factor * (4*lg*math.Exp(2*lg) - derivative) / (x * x),
		1 / x,
	}
}

func annularConditions(edge AnnularEdge, x, nu float64, v [4]float64) [2]float64 {
	w, slope, curvature, flux := v[0], v[1], v[2], v[3]
	moment := curvature + nu*slope/x
	switch edge {
	case AnnularSimplySupported:
		return [2]float64{w, moment}
	case AnnularClamped:
		return [2]float64{w, slope}
	case AnnularGuided:
		return [2]float64{slope, flux}
	case AnnularFree:
		return [2]float64{moment, flux}
	}
	return [2]float64{moment, flux}
}

func evaluateAnnular[T Float](plate *Plate[T], edges [2]AnnularEdge, geometry [3]float64, ring *float64, scale float64) ([5]T, error) {
	a, b, r := geometry[0], geometry[1], geometry[2]
	nu := float64(plate.Nu)
	var matrix [4][5]float64
	for k, edge := range edges {
		x := [2]float64{b / a, 1}[k]
		basis := annularBasis(x, b/a)
		rhs := annularConditions(edge, x, nu, annularParticular(x, b/a, ring))
		if k == 0 && ring != nil && *ring == x && (edge == AnnularFree || edge == AnnularGuided) {
			rhs[1] -= 1 / x
		}
		for i := 0; i < 2; i++ {
			for j := 0; j < 4; j++ {
				matrix[2*k+i][j] = annularConditions(edge, x, nu, basis[j])[i]
			}
			matrix[2*k+i][4] = -rhs[i]
		}
	}
	coefficients, ok := solveAnnular(&matrix)
	if !ok {
		return [5]T{}, &InvalidInputError{Name: "result", Reason: "singular edge system"}
	}
	out := annularParticular(r/a, b/a, ring)
	basis := annularBasis(r/a, b/a)
	for j, cf := range coefficients {
		for i := range out {
			out[i] += cf * basis[j][i]
		}
	}
	w, slope, curvature, flux := out[0], out[1], out[2], out[3]
	ms := float64(plate.D) * scale / a / a
	res := [5]float64{
		scale * w,
		scale / a * slope,
		-ms * (curvature + nu*slope/(r/a)),
		-ms * (slope/(r/a) + nu*curvature),
		-ms / a * flux,
	}
	var v [5]T
	for i, x := range res {
		v[i] = T(x)
		if !isFinite(v[i]) {
			return [5]T{}, &InvalidInputError{Name: "result", Reason: "must be finite"}
		}
	}
	return v, nil
}

func solveAnnular(m *[4][5]float64) ([4]float64, bool) {
	for col := 0; col < 4; col++ {
		pivot := col
		for i := col + 1; i < 4; i++ {
			if math.Abs(m[i][col]) >= math.Abs(m[pivot][col]) {
				pivot = i
			}
		}
		m[col], m[pivot] = m[pivot], m[col]
		value := m[col][col]
		if value == 0 || math.IsNaN(value) || math.IsInf(value, 0) {
			return [4]float64{}, false
		}
		for j := range m[col] {
			m[col][j] /= value
		}
		normalized := m[col]
		for i := range m {
			if i != col {
				factor := m[i][col]
				for j := range m[i] {
					m[i][j] -= factor * normalized[j]
				}
			}
		}
	}
	return [4]float64{m[0][4], m[1][4], m[2][4], m[3][4]}, true
}
