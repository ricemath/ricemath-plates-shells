package platesshells

import "math"

// LevyEdge is the condition at one of the edges y = -b/2 and y = +b/2 of a plate whose
// edges x = 0 and x = a are simply supported.
type LevyEdge int

// The three edge conditions of the Levy functions with mixed edges.
const (
	// LevyEdgeSimplySupported has no deflection and no bending moment.
	LevyEdgeSimplySupported LevyEdge = iota
	// LevyEdgeClamped has no deflection and no slope.
	LevyEdgeClamped
	// LevyEdgeFree has no bending moment and no Kirchhoff edge shear.
	LevyEdgeFree
)

// LevyEdgesUniform gives the partial sum [w, mx, my, mxy] over odd m <= terms for a uniform
// pressure q, with edges = [lo, hi] at y = -b/2 and y = +b/2. size = [a, b] and at = [x, y]
// are lengths in one unit, q is force/area, moments are force. InvalidInputError names
// "size", "q", "at" and "terms" in that order, and "result" for a singular system or a
// nonfinite sum.
func LevyEdgesUniform[T Float](plate *Plate[T], edges [2]LevyEdge, size [2]T, q T, at [2]T, terms uint32) ([4]T, error) {
	if err := checkLevySize(size); err != nil {
		return [4]T{}, err
	}
	if err := checkFinite("q", q); err != nil {
		return [4]T{}, err
	}
	if err := checkLevyAt(size, at, terms); err != nil {
		return [4]T{}, err
	}
	return levyLinearLoad(plate, edges, size, [2]T{q, q}, at, terms)
}

// LevyEdgesHydrostatic gives the partial sum for a pressure that is linear in y, uniform in
// x, with q = [qLo, qHi] at y = -b/2 and y = +b/2. Other arguments, result and errors are as
// for LevyEdgesUniform; "q" names either nonfinite value.
func LevyEdgesHydrostatic[T Float](plate *Plate[T], edges [2]LevyEdge, size [2]T, q [2]T, at [2]T, terms uint32) ([4]T, error) {
	if err := checkLevySize(size); err != nil {
		return [4]T{}, err
	}
	if err := checkFinite("q", q[0]); err != nil {
		return [4]T{}, err
	}
	if err := checkFinite("q", q[1]); err != nil {
		return [4]T{}, err
	}
	if err := checkLevyAt(size, at, terms); err != nil {
		return [4]T{}, err
	}
	return levyLinearLoad(plate, edges, size, q, at, terms)
}

// LevyEdgesPoint gives the partial sum over all m <= terms for a point force p at
// loadAt = [xi, eta]. xi is in [0, a] and eta is in the open interval (-b/2, b/2). The moments
// are infinite at the load point: do not evaluate them there. InvalidInputError names "size",
// "p", "load_at", "at" and "terms" in that order, and "result".
func LevyEdgesPoint[T Float](plate *Plate[T], edges [2]LevyEdge, size [2]T, p T, loadAt [2]T, at [2]T, terms uint32) ([4]T, error) {
	a, b := size[0], size[1]
	xi, eta := loadAt[0], loadAt[1]
	if err := checkLevySize(size); err != nil {
		return [4]T{}, err
	}
	for _, err := range []error{checkFinite("p", p), checkRange("load_at", xi, 0, a), checkRange("load_at", eta, -(b / 2), b/2)} {
		if err != nil {
			return [4]T{}, err
		}
	}
	if abs(eta) >= b/2 {
		return [4]T{}, &InvalidInputError{Name: "load_at", Reason: "the load must be inside the plate"}
	}
	if err := checkLevyAt(size, at, terms); err != nil {
		return [4]T{}, err
	}
	x, y := at[0], at[1]
	var acc [4]T
	for m := uint64(1); m <= uint64(terms); m++ {
		lam := T(math.Pi) * T(m) / a
		t := lam * b * 0.5
		pm := 2 * p * sin(lam*xi) / a
		mfac := pm / lam
		wfac := pm / (plate.D * (lam * lam * lam))
		yv, ok := levyYLine(plate.Nu, t, lam*eta, lam*y, edges)
		if !ok {
			return [4]T{}, levySingular()
		}
		acc = levyAccumulate(acc, plate.Nu, yv, wfac, mfac, lam*x)
	}
	return levyFinite(acc)
}

func levySingular() error {
	return &InvalidInputError{Name: "size", Reason: "the edge system is singular for this plate"}
}

func levyFinite[T Float](v [4]T) ([4]T, error) {
	for _, x := range v {
		if !isFinite(x) {
			return [4]T{}, &InvalidInputError{Name: "result", Reason: "must be finite"}
		}
	}
	return v, nil
}

func checkLevySize[T Float](size [2]T) error {
	if err := checkPositive("size", size[0]); err != nil {
		return err
	}
	return checkPositive("size", size[1])
}

func checkLevyAt[T Float](size, at [2]T, terms uint32) error {
	if err := checkRange("at", at[0], 0, size[0]); err != nil {
		return err
	}
	if err := checkRange("at", at[1], -(size[1] / 2), size[1]/2); err != nil {
		return err
	}
	if terms == 0 {
		return &InvalidInputError{Name: "terms", Reason: "must be at least 1"}
	}
	return nil
}

func levyLinearLoad[T Float](plate *Plate[T], edges [2]LevyEdge, size, rho, at [2]T, terms uint32) ([4]T, error) {
	a, b := size[0], size[1]
	var acc [4]T
	for m := uint64(1); m <= uint64(terms); m += 2 {
		mf := T(m)
		lam := T(math.Pi) * mf / a
		t := lam * b * 0.5
		c := T(4) / (mf * T(math.Pi))
		mfac := c / (lam * lam)
		wfac := mfac / (plate.D * (lam * lam))
		yv, ok := levyYLinear(plate.Nu, t, lam*at[1], edges, rho)
		if !ok {
			return [4]T{}, levySingular()
		}
		acc = levyAccumulate(acc, plate.Nu, yv, wfac, mfac, lam*at[0])
	}
	return levyFinite(acc)
}

func levyAccumulate[T Float](acc [4]T, nu T, y [4]T, wfac, mfac, lx T) [4]T {
	sx, cx := sin(lx), cos(lx)
	return [4]T{
		acc[0] + T(wfac*y[0]*sx),
		acc[1] + T(mfac*(y[0]-T(nu*y[2]))*sx),
		acc[2] + T(mfac*(T(nu*y[0])-y[2])*sx),
		acc[3] - T((1-nu)*mfac*y[1]*cx),
	}
}

// levyGauss solves the n by n system with partial pivoting; false for a zero or NaN pivot.
func levyGauss[T Float](a [][]T, b []T) ([]T, bool) {
	n := len(b)
	for col := 0; col < n; col++ {
		p, best := col, abs(a[col][col])
		for r := col + 1; r < n; r++ {
			if v := abs(a[r][col]); v > best {
				best, p = v, r
			}
		}
		if isNaN(best) || best <= 0 {
			return nil, false
		}
		a[col], a[p] = a[p], a[col]
		b[col], b[p] = b[p], b[col]
		piv := a[col][col]
		for r := col + 1; r < n; r++ {
			f := a[r][col] / piv
			for c := col; c < n; c++ {
				a[r][c] = a[r][c] - T(f*a[col][c])
			}
			b[r] = b[r] - T(f*b[col])
		}
	}
	x := make([]T, n)
	for i := n - 1; i >= 0; i-- {
		s := b[i]
		for j := i + 1; j < n; j++ {
			s = s - T(a[i][j]*x[j])
		}
		x[i] = s / a[i][i]
	}
	return x, true
}

func levyBasis[T Float](u, u0, u1 T) [4][4]T {
	v, r := u-u0, u1-u
	ev, er := exp(-v), exp(-r)
	return [4][4]T{
		{ev, -ev, ev, -ev},
		{v * ev, (1 - v) * ev, (v - 2) * ev, (3 - v) * ev},
		{er, er, er, er},
		{r * er, (r - 1) * er, (r - 2) * er, (r - 3) * er},
	}
}

func levyCond[T Float](kind LevyEdge, i int, d [4]T, nu T) T {
	switch {
	case i == 0 && kind != LevyEdgeFree:
		return d[0]
	case kind == LevyEdgeSimplySupported:
		return d[2]
	case kind == LevyEdgeClamped:
		return d[1]
	case i == 0:
		return d[2] - T(nu*d[0])
	}
	return d[3] - T((2-nu)*d[1])
}

func levyEdgeRows[T Float](a [][]T, b []T, row0, col0 int, kind LevyEdge, bas [4][4]T, particular [4]T, nu T) {
	for i := 0; i < 2; i++ {
		for k, bk := range bas {
			a[row0+i][col0+k] = levyCond(kind, i, bk, nu)
		}
		b[row0+i] = -levyCond(kind, i, particular, nu)
	}
}

func levyEval[T Float](c []T, bas [4][4]T, particular [4]T) [4]T {
	out := particular
	for k, bk := range bas[:len(c)] {
		for i, d := range bk {
			out[i] = out[i] + T(c[k]*d)
		}
	}
	return out
}

func levyMatrix[T Float](n int) ([][]T, []T) {
	a := make([][]T, n)
	for i := range a {
		a[i] = make([]T, n)
	}
	return a, make([]T, n)
}

func levyYLinear[T Float](nu, t, u T, edges [2]LevyEdge, rho [2]T) ([4]T, bool) {
	slope := (rho[1] - rho[0]) / (2 * t)
	atU := func(s T) [4]T { return [4]T{rho[0] + T(slope*(s+t)), slope, 0, 0} }
	a, b := levyMatrix[T](4)
	levyEdgeRows(a, b, 0, 0, edges[0], levyBasis(-t, -t, t), atU(-t), nu)
	levyEdgeRows(a, b, 2, 0, edges[1], levyBasis(t, -t, t), atU(t), nu)
	c, ok := levyGauss(a, b)
	if !ok {
		return [4]T{}, false
	}
	return levyEval(c, levyBasis(u, -t, t), atU(u)), true
}

func levyYLine[T Float](nu, t, ue, u T, edges [2]LevyEdge) ([4]T, bool) {
	var zero4 [4]T
	a, b := levyMatrix[T](8)
	levyEdgeRows(a, b, 0, 0, edges[0], levyBasis(-t, -t, ue), zero4, nu)
	levyEdgeRows(a, b, 2, 4, edges[1], levyBasis(t, ue, t), zero4, nu)
	b1, b2 := levyBasis(ue, -t, ue), levyBasis(ue, ue, t)
	for order := 0; order < 4; order++ {
		row := 4 + order
		for k := 0; k < 4; k++ {
			a[row][k] = -b1[k][order]
			a[row][4+k] = b2[k][order]
		}
		if order == 3 {
			b[row] = 1
		}
	}
	x, ok := levyGauss(a, b)
	if !ok {
		return [4]T{}, false
	}
	if u <= ue {
		return levyEval(x[:4], levyBasis(u, -t, ue), zero4), true
	}
	return levyEval(x[4:], levyBasis(u, ue, t), zero4), true
}
