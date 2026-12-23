package platesshells

import "math"

// dual is a value with its exact first derivatives for up to seven inputs.
type dual struct {
	v float64
	g [7]float64
}

func konst(v float64) dual { return dual{v: v} }

func variable(v float64, i int) dual {
	d := dual{v: v}
	d.g[i] = 1
	return d
}

func (a dual) chain(v, slope float64) dual {
	r := dual{v: v}
	for i, g := range a.g {
		r.g[i] = g * slope
	}
	return r
}

func (a dual) neg() dual { return a.chain(-a.v, -1) }
func (a dual) sin() dual { return a.chain(math.Sin(a.v), math.Cos(a.v)) }
func (a dual) cos() dual { return a.chain(math.Cos(a.v), -math.Sin(a.v)) }
func (a dual) sqrt() dual {
	v := math.Sqrt(a.v)
	return a.chain(v, 0.5/v)
}

func (a dual) add(b dual) dual {
	r := dual{v: a.v + b.v}
	for i := range r.g {
		r.g[i] = a.g[i] + b.g[i]
	}
	return r
}
func (a dual) sub(b dual) dual { return a.add(b.neg()) }
func (a dual) mul(b dual) dual {
	r := dual{v: a.v * b.v}
	for i := range r.g {
		r.g[i] = a.g[i]*b.v + b.g[i]*a.v
	}
	return r
}

func (a dual) div(b dual) dual {
	v := a.v / b.v
	r := dual{v: v}
	for i := range r.g {
		r.g[i] = (a.g[i] - b.g[i]*v) / b.v
	}
	return r
}

// lnRatio is ln(a/b) with the stable branch of the plain code.
func (a dual) lnRatio(b dual) dual {
	r := dual{v: lnRatio(a.v, b.v)}
	for i := range r.g {
		r.g[i] = a.g[i]/a.v - b.g[i]/b.v
	}
	return r
}

type kind int

const (
	kUniform kind = iota
	kPoint
	kPatch
	kAnnular
	kInner
	kSphere
	kCylinder
	kCone
	kEllipsoid
	kTorus
	kWeight
	kSnow
	kRoof
	kPlate
)

func (k kind) names() []string {
	switch k {
	case kUniform:
		return []string{"e", "h", "nu", "a", "q", "r"}
	case kPoint:
		return []string{"e", "h", "nu", "a", "p", "r"}
	case kPatch:
		return []string{"e", "h", "nu", "a", "q", "c", "r"}
	case kAnnular:
		return []string{"e", "h", "nu", "a", "b", "q", "r"}
	case kInner:
		return []string{"e", "h", "nu", "a", "b", "p", "r"}
	case kSphere, kCylinder:
		return []string{"p", "radius"}
	case kCone:
		return []string{"p", "alpha", "r0"}
	case kEllipsoid:
		return []string{"p", "a", "b", "phi"}
	case kTorus:
		return []string{"p", "a", "r0", "phi"}
	case kWeight:
		return []string{"g", "radius", "phi"}
	case kSnow:
		return []string{"s", "radius", "phi"}
	case kRoof:
		return []string{"g", "alpha", "s"}
	case kPlate:
		return []string{"e", "h", "nu"}
	}
	return nil
}

// seam is the signed distance to the one interior seam (r = c of the patch load).
func (k kind) seam(x *[7]dual) (dual, bool) {
	if k == kPatch {
		return x[6].sub(x[5]), true
	}
	return dual{}, false
}

type limit struct {
	d    dual
	name string
}

func (k kind) limits(x *[7]dual) []limit {
	a, b, c, d, e, f, g := x[0], x[1], x[2], x[3], x[4], x[5], x[6]
	one, half, two, pi := konst(1), konst(0.5), konst(2), konst(math.Pi)
	mat := []limit{{a, "e"}, {b, "h"}, {c.add(one), "nu"}, {half.sub(c), "nu"}}
	switch k {
	case kSphere, kCylinder:
		return []limit{{b, "radius"}}
	case kCone:
		return []limit{{b, "alpha"}, {pi.mul(half).sub(b), "alpha"}, {c, "r0"}}
	case kEllipsoid:
		return []limit{{b, "a"}, {c, "b"}, {d, "phi"}, {pi.sub(d), "phi"}}
	case kTorus:
		return []limit{{b, "a"}, {c.sub(b), "r0"}}
	case kWeight:
		return []limit{{b, "radius"}, {c, "phi"}, {pi.sub(c), "phi"}}
	case kSnow:
		return []limit{{b, "radius"}, {c, "phi"}, {pi.mul(half).sub(c), "phi"}}
	case kRoof:
		return []limit{{b, "alpha"}, {pi.mul(half).sub(b), "alpha"}, {c, "s"}}
	case kPlate:
		return mat
	case kUniform:
		return append(mat, limit{d, "a"}, limit{f, "r"}, limit{d.sub(f), "r"})
	case kPoint:
		return append(mat, limit{d, "a"}, limit{f, "r"}, limit{d.sub(f), "r"},
			limit{f.sub(half.mul(d)), "r/a"})
	case kPatch:
		return append(mat, limit{d, "a"}, limit{f, "c"}, limit{d.sub(f), "c"},
			limit{g, "r"}, limit{d.sub(g), "r"}, limit{f.sub(half.mul(d)), "c/a"},
			limit{g.sub(half.mul(d)), "r/a"}, limit{g.sub(two.mul(f)), "r/c"})
	case kAnnular, kInner:
		return append(mat, limit{d, "a"}, limit{e, "b"}, limit{d.sub(e), "b"},
			limit{g.sub(e), "r"}, limit{d.sub(g), "r"}, limit{e.sub(half.mul(d)), "b/a"},
			limit{g.sub(half.mul(d)), "r/a"})
	}
	return nil
}

// evaluate gives the five outputs. side is 0 for the nominal branch, 1 for the
// inner side and 2 for the outer side of the seam.
func evaluate(k kind, edge Edge, x *[7]dual, side int) [5]dual {
	switch k {
	case kUniform:
		return uniform(edge, x)
	case kPoint:
		return point(edge, x)
	case kPatch:
		return patch(edge, x, side)
	case kAnnular, kInner:
		return annular(k, edge, x)
	case kSphere, kCylinder, kCone, kEllipsoid, kTorus, kWeight, kSnow, kRoof, kPlate:
		pair := shell(k, x)
		return [5]dual{pair[0], pair[1], konst(0), konst(0), konst(0)}
	}
	return [5]dual{}
}

// shell gives the two outputs of the membrane, dome, roof and plate-rigidity kinds.
func shell(k kind, x *[7]dual) [2]dual {
	p, a, b, phi := x[0], x[1], x[2], x[3]
	one, two, zero := konst(1), konst(2), konst(0)
	var pair [2]dual
	switch k {
	case kSphere:
		pair = [2]dual{p.mul(a).div(two), p.mul(a).div(two)}
	case kCylinder:
		pair = [2]dual{p.mul(a).div(two), p.mul(a)}
	case kCone:
		pair = [2]dual{p.mul(b).div(a.cos()).div(two), p.mul(b).div(a.cos())}
	case kEllipsoid:
		s := phi.sin()
		t := a.mul(s)
		z := b.mul(phi.cos())
		gg := t.mul(t).add(z.mul(z)).sqrt()
		r2 := a.div(gg).mul(a)
		inner := b.mul(b).sub(a.sub(b).mul(a.add(b)).mul(s).mul(s))
		pair = [2]dual{p.mul(r2).div(two), p.mul(r2).mul(inner).div(two.mul(b).mul(b))}
	case kTorus:
		r := b.add(a.mul(phi.sin()))
		pair = [2]dual{p.mul(a).mul(r.add(b)).div(two.mul(r)), p.mul(a).div(two)}
	case kWeight:
		c := b.div(two).cos()
		t := two.mul(c).mul(c)
		pair = [2]dual{p.neg().mul(a).div(t), p.mul(a).mul(one.div(t).sub(b.cos()))}
	case kSnow:
		pair = [2]dual{p.neg().mul(a).div(two), p.neg().mul(a).div(two).mul(two.mul(b).cos())}
	case kRoof:
		s := a.sin()
		pair = [2]dual{p.neg().mul(b).div(a.cos()).div(two), p.neg().mul(b).mul(s).mul(s).div(a.cos())}
	case kPlate:
		d := p.mul(a).mul(a).mul(a).div(konst(12).mul(one.sub(b)).mul(one.add(b)))
		pair = [2]dual{d, zero}
	case kUniform, kPoint, kPatch, kAnnular, kInner:
	}
	return pair
}

func rigidity(e, h, nu dual) dual {
	return e.mul(h).mul(h).mul(h).div(konst(12).mul(konst(1).sub(nu)).mul(konst(1).add(nu)))
}

func uniform(edge Edge, x *[7]dual) [5]dual {
	e, h, nu, a, q, r := x[0], x[1], x[2], x[3], x[4], x[5]
	d := rigidity(e, h, nu)
	one, two, three := konst(1), konst(2), konst(3)
	sixteen, sixtyFour := konst(16), konst(64)
	s := a.sub(r).mul(a.add(r))
	qd := q.div(d)
	var w, slope, mr, mt dual
	if edge == EdgeClamped {
		w = qd.mul(s).div(sixtyFour).mul(s)
		slope = qd.mul(r).div(sixteen).mul(s).neg()
		mr = q.mul(three.add(nu).mul(s).sub(two.mul(a).mul(a))).div(sixteen)
		mt = q.mul(one.add(three.mul(nu)).mul(s).sub(two.mul(nu).mul(a).mul(a))).div(sixteen)
	} else {
		w = qd.mul(s).div(sixtyFour).mul(konst(4).mul(a).mul(a).div(one.add(nu)).add(s))
		slope = qd.mul(r).div(sixteen).mul(two.mul(a).mul(a).div(one.add(nu)).add(s)).neg()
		mr = q.mul(three.add(nu).mul(s)).div(sixteen)
		mt = q.mul(two.mul(one.sub(nu)).mul(a).mul(a).add(one.add(three.mul(nu)).mul(s))).div(sixteen)
	}
	return [5]dual{w, slope, mr, mt, q.mul(r).div(two).neg()}
}

func point(edge Edge, x *[7]dual) [5]dual {
	e, h, nu, a, p, r := x[0], x[1], x[2], x[3], x[4], x[5]
	d := rigidity(e, h, nu)
	one, two, three, four, sixteen, pi := konst(1), konst(2), konst(3), konst(4), konst(16), konst(math.Pi)
	rho := r.div(a)
	lg := r.lnRatio(a)
	om := a.sub(r).div(a).mul(a.add(r).div(a))
	k := p.div(sixteen.mul(pi)).mul(a.mul(a)).div(d)
	m4 := p.div(four.mul(pi))
	sk := p.div(four.mul(pi)).mul(r).div(d)
	var w, slope, mr, mt dual
	if edge == EdgeClamped {
		w = k.mul(two.mul(rho).mul(rho).mul(lg).add(om))
		slope = sk.mul(lg)
		mr = m4.mul(one.add(one.add(nu).mul(lg))).neg()
		mt = m4.mul(nu.add(one.add(nu).mul(lg))).neg()
	} else {
		cc := three.add(nu).div(one.add(nu))
		w = k.mul(cc.mul(om).add(two.mul(rho).mul(rho).mul(lg)))
		slope = sk.mul(lg.sub(one.div(one.add(nu))))
		mr = m4.mul(one.add(nu)).mul(lg).neg()
		mt = m4.mul(one.sub(nu).sub(one.add(nu).mul(lg)))
	}
	return [5]dual{w, slope, mr, mt, p.div(two.mul(pi)).neg().div(r)}
}

func patch(edge Edge, x *[7]dual, side int) [5]dual {
	e, h, nu, a, q, c, r := x[0], x[1], x[2], x[3], x[4], x[5], x[6]
	d := rigidity(e, h, nu)
	one, two, three, four, sixteen := konst(1), konst(2), konst(3), konst(4), konst(16)
	g := c.div(a)
	rho := r.div(a)
	lg := c.lnRatio(a)
	g2 := g.mul(g)
	g4 := g2.mul(g2)
	rhoSq := rho.mul(rho)
	var k1 dual
	if edge == EdgeClamped {
		k1 = four.mul(g2).mul(lg).sub(g4)
	} else {
		k1 = one.sub(nu).mul(g4).add(four.mul(g2).mul(one.add(nu).mul(lg).sub(one))).div(one.add(nu))
	}
	kk := q.div(d).mul(a).mul(a).mul(a).div(sixteen)
	m16 := q.mul(a).mul(a).div(sixteen)
	omg := a.sub(c).div(a).mul(a.add(c).div(a))
	inner := r.v <= c.v
	if side != 0 {
		inner = side == 1
	}
	if inner {
		wg := a.mul(kk).neg().mul(g4.add(two.mul(g2)).mul(lg).neg().add(k1.div(two).sub(g2).mul(omg)))
		d2 := c.sub(r).div(a).mul(c.add(r).div(a))
		w := wg.sub(a.mul(kk).mul(d2.mul(g2.add(rhoSq).div(four).add(k1.div(two)))))
		slope := kk.mul(rho).mul(rhoSq.add(k1))
		mr := m16.mul(three.add(nu).mul(rhoSq).add(one.add(nu).mul(k1))).neg()
		mt := m16.mul(one.add(three.mul(nu)).mul(rhoSq).add(one.add(nu).mul(k1))).neg()
		return [5]dual{w, slope, mr, mt, q.mul(r).neg().div(two)}
	}
	lr := r.lnRatio(a)
	lrg := r.lnRatio(c)
	om := a.sub(r).div(a).mul(a.add(r).div(a))
	t := g4.mul(lr).neg().sub(two.mul(g2).mul(lg)).sub(two.mul(g2).mul(rhoSq).mul(lrg)).add(k1.div(two).sub(g2).mul(om))
	w := a.mul(kk).neg().mul(t)
	slope := kk.mul(g4.div(rho).add(four.mul(g2).mul(rho).mul(lrg)).add(k1.mul(rho)))
	mr := m16.mul(four.mul(g2).mul(one.add(nu).mul(lrg).add(one)).add(one.add(nu).mul(k1)).sub(one.sub(nu).mul(g4).div(rhoSq))).neg()
	mt := m16.mul(four.mul(g2).mul(one.add(nu).mul(lrg).add(nu)).add(one.add(nu).mul(k1)).add(one.sub(nu).mul(g4).div(rhoSq))).neg()
	qr := q.mul(c).mul(c.div(r)).neg().div(two)
	return [5]dual{w, slope, mr, mt, qr}
}

func annular(k kind, edge Edge, x *[7]dual) [5]dual {
	e, h, nu, a, b, load, r := x[0], x[1], x[2], x[3], x[4], x[5], x[6]
	one, two, three, four, sixteen := konst(1), konst(2), konst(3), konst(4), konst(16)
	d := rigidity(e, h, nu)
	rho := r.div(a)
	be := b.div(a)
	rho2 := rho.mul(rho)
	be2 := be.mul(be)
	lg := r.lnRatio(a)
	lb := b.lnRatio(a)
	om := a.sub(r).div(a).mul(a.add(r).div(a))
	omb := a.sub(b).div(a).mul(a.add(b).div(a))
	den := one.add(nu).mul(be2).add(one.sub(nu))
	var c1, c2 dual
	if k == kAnnular {
		q := load
		if edge == EdgeClamped {
			boundary := be2.mul(four.mul(one.add(nu)).mul(lb).add(one.sub(nu)))
			c2 = boundary.add(one.add(nu)).mul(be2).neg().div(den)
			c1 = one.neg().sub(c2)
		} else {
			c2 = be2.mul(three.add(nu).mul(omb).add(four.mul(one.add(nu)).mul(be2).mul(lb))).neg().div(one.sub(nu).mul(omb))
			c1 = four.mul(be2).sub(three.add(nu)).add(one.sub(nu).mul(c2)).div(one.add(nu))
		}
		kk := q.div(d).mul(a).mul(a).mul(a).div(sixteen)
		m := q.mul(a).mul(a).div(sixteen)
		w := a.mul(kk).neg().mul(om.mul(one.add(rho2)).div(four).add(be2.mul(om)).add(two.mul(be2).mul(rho2).mul(lg)).add(c1.mul(om).div(two)).sub(c2.mul(lg)))
		slope := kk.mul(rho.mul(rho2).sub(four.mul(be2).mul(rho).mul(lg)).add(c1.mul(rho)).add(c2.div(rho)))
		mr := m.mul(three.add(nu).mul(rho2).sub(four.mul(be2).mul(one.add(nu).mul(lg).add(one))).add(one.add(nu).mul(c1)).sub(one.sub(nu).mul(c2).div(rho2))).neg()
		mt := m.mul(one.add(three.mul(nu)).mul(rho2).sub(four.mul(be2).mul(one.add(nu).mul(lg).add(nu))).add(one.add(nu).mul(c1)).add(one.sub(nu).mul(c2).div(rho2))).neg()
		qr := q.mul(a).div(two).neg().mul(r.sub(b).div(a).mul(r.add(b).div(a)).div(rho))
		return [5]dual{w, slope, mr, mt, qr}
	}
	p := load
	if edge == EdgeClamped {
		c2 = one.add(nu).mul(lb).add(one).mul(be2).div(den)
		c1 = c2.neg()
	} else {
		c2 = one.add(nu).mul(lb).mul(be2).div(one.sub(nu).mul(omb))
		c1 = one.neg().add(one.sub(nu).mul(c2)).div(one.add(nu))
	}
	m := p.div(four.mul(konst(math.Pi)))
	kk := m.mul(a).div(d)
	w := a.mul(kk).neg().mul(om.div(four).neg().sub(rho2.mul(lg).div(two)).add(c1.mul(om).div(two)).sub(c2.mul(lg)))
	slope := kk.mul(rho.mul(lg).add(c1.mul(rho)).add(c2.div(rho)))
	mr := m.mul(one.add(nu).mul(lg).add(one).add(one.add(nu).mul(c1)).sub(one.sub(nu).mul(c2).div(rho2))).neg()
	mt := m.mul(one.add(nu).mul(lg).add(nu).add(one.add(nu).mul(c1)).add(one.sub(nu).mul(c2).div(rho2))).neg()
	qr := p.div(two.mul(konst(math.Pi))).neg().div(r)
	return [5]dual{w, slope, mr, mt, qr}
}
