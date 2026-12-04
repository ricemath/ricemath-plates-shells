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
	for _, method := range []string{"ss", "clamped"} {
		a := replay(t, "circular_uniform", method, uniformRow[float64])
		b := replay(t, "circular_uniform", method, uniformRow[float32])
		if a.rows != 230 || a.errorRows != 5 || b.rows != 230 || b.errorRows != 5 {
			t.Fatalf("%s counts %+v %+v", method, a, b)
		}
	}
}

func TestCircularUniformCentreDeflectionRatioAndEdgeConditions(t *testing.T) {
	for _, nu := range []float64{0, 0.3, 0.49} {
		p, _ := NewPlate(2.0e11, 0.01, nu)
		s, _ := CircularUniform(p, EdgeSimplySupported, 0.4, 5e3, 0)
		c, _ := CircularUniform(p, EdgeClamped, 0.4, 5e3, 0)
		if math.Abs(s[0]/c[0]-(5+nu)/(1+nu)) > 1e-14 {
			t.Fatalf("ratio nu=%v", nu)
		}
		se, _ := CircularUniform(p, EdgeSimplySupported, 0.4, 5e3, 0.4)
		ce, _ := CircularUniform(p, EdgeClamped, 0.4, 5e3, 0.4)
		for _, v := range []float64{se[0], se[2], ce[0], ce[1]} {
			if math.Abs(v) > 1e-300 {
				t.Fatalf("edge value %v", v)
			}
		}
	}
}

func TestCircularUniformShearFromStatics(t *testing.T) {
	p, _ := NewPlate[float32](70e9, 0.003, 0.33)
	for _, r := range []float32{0.05, 0.2, 0.3} {
		v, _ := CircularUniform(p, EdgeClamped, 0.3, 1200, r)
		total := float64(2 * math.Pi * float64(r) * float64(v[4]))
		if math.Abs(total+1200*math.Pi*float64(r)*float64(r)) > 1e-3 {
			t.Fatalf("shear r=%v: %v", r, total)
		}
	}
}

func TestCircularUniformCentreAndEdgeValues(t *testing.T) {
	p, _ := NewPlate(12.0, 1.0, 0.0)
	c, _ := CircularUniform(p, EdgeClamped, 2, 64, 0)
	e, _ := CircularUniform(p, EdgeClamped, 2, 64, 2)
	s, _ := CircularUniform(p, EdgeSimplySupported, 2, 64, 2)
	s0, _ := CircularUniform(p, EdgeSimplySupported, 2, 64, 0)
	if c[0] != 16 || e[0] != 0 || e[1] != 0 || s[0] != 0 || s[2] != 0 || s0[0] != 80 {
		t.Fatalf("values %v %v %v %v", c, e, s, s0)
	}
}

func TestCircularUniformInputErrors(t *testing.T) {
	p, _ := NewPlate[float32](1, 1, 0.3)
	_, err := CircularUniform(p, EdgeClamped, 0, 1, 0)
	wantName(t, err, "a")
	_, err = CircularUniform(p, EdgeClamped, 1, float32(math.NaN()), 0)
	wantName(t, err, "q")
	_, err = CircularUniform(p, EdgeSimplySupported, 1, 1, 1.5)
	wantName(t, err, "r")
}
