package platesshells

import "math"

// radial is a mode value and its first two derivatives with respect to x.
type radial[T Float] struct{ u, d1, d2 T }

func (m *radial[T]) add3(u, d1, d2 T) {
	m.u, m.d1, m.d2 = m.u+u, m.d1+d1, m.d2+d2
}

// power adds v, a term proportional to x^p.
func (m *radial[T]) power(v, p, x T) {
	m.add3(v, v*p/x, v*p*(p-1)/(x*x))
}

// edgePair gives the coefficients of x^n and x^(n+2) that cancel the edge state k.
func edgePair[T Float](clamped bool, nu, n T, k [3]T) (e, f T) {
	if clamped {
		f = (n*k[0] - k[1]) / 2
	} else {
		m1 := n * (n - 1 + nu)
		m2 := (n + 2) * (n + 1 + nu)
		f = (m1*k[0] - k[2] - nu*k[1]) / (m2 - m1)
	}
	return -k[0] - f, f
}

// hLow is the jump part of the modes n=0 and n=1, with its first two derivatives.
func hLow[T Float](n int, y T) [3]T {
	l := ln(y)
	if n == 0 {
		return [3]T{
			(1 + l + (l-1)*y*y) / 4,
			(1/y + y*(2*l-1)) / 4,
			(2*l + 1 - 1/(y*y)) / 4,
		}
	}
	return [3]T{
		(y*y*y - 1/y - 4*y*l) / 16,
		(3*y*y + 1/(y*y) - 4*l - 4) / 16,
		(6*y - 2/(y*y*y) - 4/y) / 16,
	}
}

func lowMode[T Float](n int, clamped bool, nu, xi, x T) radial[T] {
	nf := T(n)
	edge := hLow(n, 1/xi)
	a, b := edgePair(clamped, nu, nf, [3]T{xi * xi * edge[0], xi * edge[1], edge[2]})
	var m radial[T]
	xn := T(1)
	if n == 1 {
		xn = x
	}
	m.power(a*xn, nf, x)
	m.power(b*xn*x*x, nf+2, x)
	if x > xi {
		h := hLow(n, x/xi)
		m.add3(xi*xi*h[0], xi*h[1], h[2])
	}
	return m
}

// highMode is the mode n>=2. pow is [xi^n, x^n, q^n] with q=xi/x for x>=xi, else x/xi.
func highMode[T Float](n int, clamped bool, nu T, pow [3]T, xs [2]T) radial[T] {
	s, xn, rn := pow[0], pow[1], pow[2]
	xi, x := xs[0], xs[1]
	nf := T(n)
	c1 := -(1 / (8 * nf * (nf - 1)))
	c2 := 1 / (8 * nf * (nf + 1))
	ch, dh := -(c2 * xi * xi), -c1
	k := [3]T{ch + dh, -(nf * ch) + (2-nf)*dh, nf*(nf+1)*ch + (nf-1)*(nf-2)*dh}
	e, f := edgePair(clamped, nu, nf, k)
	var m radial[T]
	m.power(e*s*xn, nf, x)
	m.power(f*s*xn*x*x, nf+2, x)
	if x >= xi {
		m.power(ch*rn, -nf, x)
		m.power(dh*x*x*rn, 2-nf, x)
	} else {
		z := x / xi
		m.power(-(c1 * xi * xi * rn), nf, x)
		m.power(-(c2 * xi * xi * rn * z * z), nf+2, x)
	}
	return m
}

func checkOffcentre[T Float](a, p, c T, at [2]T, terms int) error {
	if err := checkPositive("a", a); err != nil {
		return err
	}
	if err := checkFinite("p", p); err != nil {
		return err
	}
	if err := checkRange("c", c, 0, a); err != nil {
		return err
	}
	if c >= a {
		return &InvalidInputError{Name: "c", Reason: "must be finite and in [0, a)"}
	}
	if err := checkPositive("at", at[0]); err != nil {
		return err
	}
	if err := checkFinite("at", at[1]); err != nil {
		return err
	}
	if at[0] > a {
		return &InvalidInputError{Name: "at", Reason: "r must be finite and in (0, a]"}
	}
	if at[0] == c && cos(at[1]) == 1 {
		return &InvalidInputError{Name: "at", Reason: "the moments are infinite at the load point"}
	}
	if terms < 1 {
		return &InvalidInputError{Name: "terms", Reason: "must be at least 1"}
	}
	return nil
}

// CircularOffcentre gives [w, mr, mt, mrt] of a solid circular plate of radius a under the
// force p at the radius c, at the point at=[r, theta] (theta in radians from the load line).
// The result is a partial sum of a Fourier series over the harmonics 0..terms; use more
// terms when r is close to c. With c=0 it is the CircularPoint result with mrt=0.
// InvalidInputError names "a" unless finite and positive, "p" unless finite, "c" unless
// finite in [0,a), "at" unless r is in (0,a], theta is finite and the point is not the
// load point, "terms" unless at least 1, or "result" if a value is not finite.
func CircularOffcentre[T Float](plate *Plate[T], edge Edge, a, p, c T, at [2]T, terms int) ([4]T, error) {
	if err := checkOffcentre(a, p, c, at, terms); err != nil {
		return [4]T{}, err
	}
	if c == 0 {
		v, err := CircularPoint(plate, edge, a, p, at[0])
		return [4]T{v[0], v[2], v[3], 0}, err
	}
	nu := plate.Nu
	x, xi := at[0]/a, c/a
	ratio := x / xi
	if x >= xi {
		ratio = xi / x
	}
	ct, st := cos(at[1]), sin(at[1])
	s, xn, rn, cn, sn := T(1), T(1), T(1), T(1), T(0)
	var sw, sr, sh, sq T
	for n := 0; n <= terms; n++ {
		nf := T(n)
		var m radial[T]
		if n < 2 {
			m = lowMode(n, edge == EdgeClamped, nu, xi, x)
		} else {
			m = highMode(n, edge == EdgeClamped, nu, [3]T{s, xn, rn}, [2]T{xi, x})
		}
		e := T(2)
		if n == 0 {
			e = 1
		}
		tan := m.d1/x - nf*nf*m.u/(x*x)
		sw += e * m.u * cn
		sr += e * (m.d2 + nu*tan) * cn
		sh += e * (tan + nu*m.d2) * cn
		sq += e * nf * (m.u/(x*x) - m.d1/x) * sn
		s, xn, rn = s*xi, xn*x, rn*ratio
		cn, sn = cn*ct-sn*st, sn*ct+cn*st
	}
	twoPi := 2 * fromF64[T](math.Pi)
	k := -(p / twoPi)
	out := [4]T{p * a * a / (twoPi * plate.D) * sw, k * sr, k * sh, k * (1 - nu) * sq}
	for _, v := range out {
		if !isFinite(v) {
			return [4]T{}, &InvalidInputError{Name: "result", Reason: "the result is outside the finite range"}
		}
	}
	return out, nil
}
