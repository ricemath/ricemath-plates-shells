package platesshells

import "math"

// NavierUniform gives [w,mx,my,mxy] for pressure q on a simply supported rectangle.
// It sums odd m,n<=terms with cmn=16q/(pi²mn), wmn=cmn sin(m pi x/a)
// sin(n pi y/b)/(D pi⁴ ((m/a)²+(n/b)²)²); moments are -D times curvature.
// size,at,w use length units, q force/area, moments force. InvalidInputError checks
// size finite >0, q finite, at inside [0,a]x[0,b], then terms >0, in that order.
func NavierUniform[T Float](plate *Plate[T], size [2]T, q T, at [2]T, terms uint32) ([4]T, error) {
	if err := navierInputs(size, "q", q); err != nil {
		return [4]T{}, err
	}
	pi := T(math.Pi)
	c0 := 16 * q / (pi * pi)
	return navierSum(plate, size, at, terms, 2, func(m, n T) T { return c0 / (m * n) })
}

// NavierPatch uses the NavierUniform sum with cmn multiplied by sin(m pi xi/a)
// sin(n pi eta/b) sin(m pi u/(2a)) sin(n pi v/(2b)), patch=[xi,eta,u,v].
// size,patch,at,w are lengths, q force/area, moments force. InvalidInputError checks
// size finite >0, q finite, patch sides finite >0 and patch inside the plate,
// at inside the plate, then terms >0, in that order. Coordinates must be finite.
func NavierPatch[T Float](plate *Plate[T], size [2]T, q T, patch [4]T, at [2]T, terms uint32) ([4]T, error) {
	if err := navierInputs(size, "q", q); err != nil {
		return [4]T{}, err
	}
	for _, err := range []error{checkPositive("patch", patch[2]), checkPositive("patch", patch[3])} {
		if err != nil {
			return [4]T{}, err
		}
	}
	for i, side := range size {
		for _, edge := range []T{patch[i] - patch[i+2]/2, patch[i] + patch[i+2]/2} {
			if err := checkRange("patch", edge, 0, side); err != nil {
				return [4]T{}, err
			}
		}
	}
	pi := T(math.Pi)
	c0 := 16 * q / (pi * pi)
	return navierSum(plate, size, at, terms, 2, func(m, n T) T {
		return c0 / (m * n) * navierSin(m, patch[0], size[0]) * navierSin(n, patch[1], size[1]) * navierSin(m, patch[2], 2*size[0]) * navierSin(n, patch[3], 2*size[1])
	})
}

// NavierPoint uses the NavierUniform sum for all m,n<=terms with coefficient
// cmn=4p/a/b sin(m pi xi/a) sin(n pi eta/b), load=[xi,eta].
// size,load,at,w are lengths, p force, moments force. InvalidInputError checks
// size finite >0, p finite, load then at finite inside the plate, then terms >0.
func NavierPoint[T Float](plate *Plate[T], size [2]T, p T, load [2]T, at [2]T, terms uint32) ([4]T, error) {
	if err := navierInputs(size, "p", p); err != nil {
		return [4]T{}, err
	}
	if err := navierPosition("load", size, load); err != nil {
		return [4]T{}, err
	}
	c0 := 4 * p / size[0] / size[1]
	return navierSum(plate, size, at, terms, 1, func(m, n T) T { return c0 * navierSin(m, load[0], size[0]) * navierSin(n, load[1], size[1]) })
}

func navierInputs[T Float](size [2]T, name string, q T) error {
	for _, side := range size {
		if err := checkPositive("size", side); err != nil {
			return err
		}
	}
	return checkFinite(name, q)
}

func navierPosition[T Float](name string, size, at [2]T) error {
	for i, side := range size {
		if err := checkRange(name, at[i], 0, side); err != nil {
			return err
		}
	}
	return nil
}

func navierSin[T Float](k, x, a T) T { return sin(T(math.Pi) * (k * x / a)) }

func navierSum[T Float](plate *Plate[T], size, at [2]T, terms uint32, step uint64, coefficient func(T, T) T) ([4]T, error) {
	if err := navierPosition("at", size, at); err != nil {
		return [4]T{}, err
	}
	if terms == 0 {
		return [4]T{}, &InvalidInputError{Name: "terms", Reason: "must be greater than 0"}
	}
	a, b, x, y := size[0], size[1], at[0], at[1]
	pi := T(math.Pi)
	pi2, nu := pi*pi, plate.Nu
	var v [4]T
	for m := uint64(1); m <= uint64(terms); m += step {
		for n := uint64(1); n <= uint64(terms); n += step {
			mf, nf := T(m), T(n)
			am, bn := mf/a, nf/b
			s2 := T(am*am) + T(bn*bn)
			g := coefficient(mf, nf) / (pi2 * (s2 * s2))
			sxy := navierSin(mf, x, a) * navierSin(nf, y, b)
			cxy := cos(pi*(mf*x/a)) * cos(pi*(nf*y/b))
			v[0] += T(g / pi2 / plate.D * sxy)
			v[1] += T(g * (T(am*am) + T(nu*(bn*bn))) * sxy)
			v[2] += T(g * (T(bn*bn) + T(nu*(am*am))) * sxy)
			v[3] += T(-(g * (1 - nu) * (am * bn) * cxy))
		}
	}
	return v, nil
}
