package platesshells

import (
	"math"
	"testing"
)

func uniformRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	v, err := CircularUniform(p, edgeOf(c), arg[T](c, 3), arg[T](c, 4), arg[T](c, 5))
	return v[:], err
}

func TestCircularUniformRowsF64AndF32(t *testing.T) {
	for _, m := range []string{"ss", "clamped"} {
		a := replay(t, "circular_uniform", m, uniformRow[float64])
		b := replay(t, "circular_uniform", m, uniformRow[float32])
		check(t, a.rows == 230 && a.errorRows == 5 && b.rows == 230 && b.errorRows == 5, "%s counts %+v %+v", m, a, b)
	}
}

func TestCircularUniformCentreDeflectionRatioAndEdgeConditions(t *testing.T) {
	for _, nu := range []float64{0, 0.3, 0.49} {
		p, err := NewPlate(2.0e11, 0.01, nu)
		if err != nil {
			t.Fatal(err)
		}
		s, err := CircularUniform(p, EdgeSimplySupported, 0.4, 5e3, 0)
		if err != nil {
			t.Fatal(err)
		}
		c, err := CircularUniform(p, EdgeClamped, 0.4, 5e3, 0)
		if err != nil {
			t.Fatal(err)
		}
		se, err := CircularUniform(p, EdgeSimplySupported, 0.4, 5e3, 0.4)
		if err != nil {
			t.Fatal(err)
		}
		ce, err := CircularUniform(p, EdgeClamped, 0.4, 5e3, 0.4)
		if err != nil {
			t.Fatal(err)
		}
		check(t, !(math.Abs(s[0]/c[0]-(5+nu)/(1+nu)) > 1e-14), "ratio nu=%v", nu)
		check(t, !(se[0] != 0 || se[2] != 0 || ce[0] != 0 || ce[1] != 0), "edge values %v %v", se, ce)
	}
}

func TestCircularUniformShearFromStatics(t *testing.T) {
	p, err := NewPlate[float32](70e9, 0.003, 0.33)
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range []float32{0.05, 0.2, 0.3} {
		v, err := CircularUniform(p, EdgeClamped, 0.3, 1200, r)
		if err != nil {
			t.Fatal(err)
		}
		total := 2 * math.Pi * float64(r) * float64(v[4])
		check(t, math.Abs(total+1200*math.Pi*float64(r)*float64(r)) <= 1e-3, "shear r=%v: %v", r, total)
	}
}

func TestCircularUniformCentreAndEdgeValues(t *testing.T) {
	p, err := NewPlate(12.0, 1.0, 0.0)
	if err != nil {
		t.Fatal(err)
	}
	at := func(e Edge, r float64) [5]float64 {
		t.Helper()
		v, err := CircularUniform(p, e, 2, 64, r)
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
	c, e, s, s0 := at(EdgeClamped, 0), at(EdgeClamped, 2), at(EdgeSimplySupported, 2), at(EdgeSimplySupported, 0)
	check(t, !(c[0] != 16 || e[0] != 0 || e[1] != 0 || s[0] != 0 || s[2] != 0 || s0[0] != 80), "values %v %v %v %v", c, e, s, s0)
}

func TestCircularUniformInputErrors(t *testing.T) {
	p, err := NewPlate[float32](1, 1, 0.3)
	if err != nil {
		t.Fatal(err)
	}
	for name, c := range map[string][3]float32{"a": {0, 1, 0}, "q": {1, float32(math.NaN()), 0}, "r": {1, 1, 1.5}} {
		_, err := CircularUniform(p, EdgeClamped, c[0], c[1], c[2])
		check(t, errorMatches("InvalidInput:"+name, err), "want %s, got %v", name, err)
	}
}
