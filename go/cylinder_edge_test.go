package platesshells

import (
	"errors"
	"math"
	"testing"
)

func cylinderEdgeRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	v, err := CylinderEdge(p, arg[T](c, 3), [2]T{arg[T](c, 4), arg[T](c, 5)}, arg[T](c, 6))
	return v[:], err
}

func TestCylinderEdgeRowsF64AndF32(t *testing.T) {
	a := replay(t, "cylinder_edge", "-", cylinderEdgeRow[float64])
	b := replay(t, "cylinder_edge", "-", cylinderEdgeRow[float32])
	t.Logf("f64 %+v; f32 %+v", a, b)
	check(t, a.rows == 436 && a.errorRows == 4 && b.rows == 436 && b.errorRows == 4, "counts: %+v %+v", a, b)
}

func TestCylinderEdgeMomentAndShearAtTheLoadedEdge(t *testing.T) {
	p, err := NewPlate(2.1e11, 0.01, 0.3)
	check(t, err == nil, "plate: %v", err)
	v, err := CylinderEdge(p, 1, [2]float64{2, -3}, 0)
	check(t, err == nil, "edge: %v", err)
	check(t, math.Float64bits(v[2]) == math.Float64bits(2) && math.Float64bits(v[3]) == math.Float64bits(-3), "edge loads: %v", v)
}

func TestCylinderEdgeLoadsAreLinear(t *testing.T) {
	p, err := NewPlate(2.1e11, 0.01, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, x := range []float64{0.01, 0.05, 0.1} {
		both, err := CylinderEdge(p, 1, [2]float64{2, -3}, x)
		check(t, err == nil, "both: %v", err)
		moment, err := CylinderEdge(p, 1, [2]float64{2, 0}, x)
		check(t, err == nil, "moment: %v", err)
		shear, err := CylinderEdge(p, 1, [2]float64{0, -3}, x)
		check(t, err == nil, "shear: %v", err)
		for i, got := range both {
			sum := moment[i] + shear[i]
			check(t, math.Abs(got-sum) <= 1e-14*math.Max(math.Abs(got), math.Abs(sum)), "component %d at %g", i, x)
		}
	}
}

func TestCylinderEdgeDeflectionDecaysOverOneHalfWave(t *testing.T) {
	nu, h, radius := 0.3, 0.01, 1.0
	p, err := NewPlate(2.1e11, h, nu)
	check(t, err == nil, "plate: %v", err)
	beta := math.Sqrt(math.Sqrt(3*((1-nu)*(1+nu)))) / math.Sqrt(radius*h)
	w, err := CylinderEdge(p, radius, [2]float64{2, -3}, 0.02)
	check(t, err == nil, "w: %v", err)
	shifted, err := CylinderEdge(p, radius, [2]float64{2, -3}, 0.02+math.Pi/beta)
	check(t, err == nil, "shifted: %v", err)
	want := -math.Exp(-math.Pi) * w[0]
	check(t, math.Abs(shifted[0]-want) <= 1e-12*math.Abs(want), "decay: %v vs %g", shifted, want)
}

func cylinderEdgeInputErrors[T Float](t *testing.T) {
	t.Helper()
	p, err := NewPlate[T](2.1e11, 0.01, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, c := range []struct {
		radius, m, q, x float64
		name            string
	}{
		{0, 2, -3, 0, "radius"},
		{-1, 2, -3, 0, "radius"},
		{math.NaN(), 2, -3, 0, "radius"},
		{math.Inf(1), 2, -3, 0, "radius"},
		{1, math.NaN(), -3, 0, "m0"},
		{1, math.Inf(1), -3, 0, "m0"},
		{1, 2, math.NaN(), 0, "q0"},
		{1, 2, math.Inf(-1), 0, "q0"},
		{1, 2, -3, -1, "x"},
		{1, 2, -3, math.NaN(), "x"},
		{1, 2, -3, math.Inf(1), "x"},
		{0, math.NaN(), math.NaN(), -1, "radius"},
		{1, math.NaN(), math.NaN(), -1, "m0"},
		{1, 2, math.NaN(), -1, "q0"},
	} {
		v, err := CylinderEdge(p, T(c.radius), [2]T{T(c.m), T(c.q)}, T(c.x))
		var input *InvalidInputError
		check(t, errors.As(err, &input) && input.Name == c.name && v == [4]T{}, "%+v: %v", c, err)
	}
}

func TestCylinderEdgeInputErrors(t *testing.T) {
	cylinderEdgeInputErrors[float64](t)
	cylinderEdgeInputErrors[float32](t)
}
