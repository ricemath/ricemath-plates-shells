package platesshells

import (
	"errors"
	"math"
	"testing"
)

func annularUniformRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	v, err := AnnularUniform(p, edgeOf(c), arg[T](c, 3), arg[T](c, 4), arg[T](c, 5), arg[T](c, 6))
	return v[:], err
}

func annularInnerLoadRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	v, err := AnnularInnerLoad(p, edgeOf(c), arg[T](c, 3), arg[T](c, 4), arg[T](c, 5), arg[T](c, 6))
	return v[:], err
}

func TestAnnularUniformRowsF64AndF32(t *testing.T) {
	for _, m := range []string{"ss", "clamped"} {
		a := replay(t, "annular_uniform", m, annularUniformRow[float64])
		b := replay(t, "annular_uniform", m, annularUniformRow[float32])
		t.Logf("%s f64 %+v; f32 %+v", m, a, b)
		check(t, a.rows == 484 && a.errorRows == 4 && b.rows == 484 && b.errorRows == 4, "%s counts %+v %+v", m, a, b)
	}
}

func TestAnnularInnerLoadRowsF64AndF32(t *testing.T) {
	for _, m := range []string{"ss", "clamped"} {
		a := replay(t, "annular_inner_load", m, annularInnerLoadRow[float64])
		b := replay(t, "annular_inner_load", m, annularInnerLoadRow[float32])
		t.Logf("%s f64 %+v; f32 %+v", m, a, b)
		check(t, a.rows == 484 && a.errorRows == 4 && b.rows == 484 && b.errorRows == 4, "%s counts %+v %+v", m, a, b)
	}
}

func TestAnnularUniformAndAnnularInnerLoadFreeInnerEdgeAndOuterSupport(t *testing.T) {
	plate, err := NewPlate(12.0, 1.0, 0.3)
	check(t, err == nil, "plate: %v", err)
	a, b, q, p := 1.0, 0.3, 1.0, 1.0
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		holePressure, err := AnnularUniform(plate, edge, a, b, q, b)
		check(t, err == nil, "uniform: %v", err)
		holeLine, err := AnnularInnerLoad(plate, edge, a, b, p, b)
		check(t, err == nil, "inner: %v", err)
		check(t, math.Abs(holePressure[2]) <= 1e-12*(math.Abs(q)+math.Abs(p)), "uniform Mr(b): %v", holePressure)
		check(t, math.Abs(holeLine[2]) <= 1e-12*(math.Abs(q)+math.Abs(p)), "inner Mr(b): %v", holeLine)
		check(t, math.Abs(holePressure[4]) <= 1e-14*math.Abs(q), "uniform Qr(b): %v", holePressure)
		statics := -p / (2 * math.Pi * b)
		check(t, math.Abs(holeLine[4]-statics) <= 1e-13*math.Abs(statics), "inner Qr(b): %v", holeLine)
		rimPressure, err := AnnularUniform(plate, edge, a, b, q, a)
		check(t, err == nil, "uniform rim: %v", err)
		rimLine, err := AnnularInnerLoad(plate, edge, a, b, p, a)
		check(t, err == nil, "inner rim: %v", err)
		check(t, math.Abs(rimPressure[0]) <= 1e-15 && math.Abs(rimLine[0]) <= 1e-15, "w(a): %v %v", rimPressure, rimLine)
		index := 2
		if edge == EdgeClamped {
			index = 1
		}
		check(t, math.Abs(rimPressure[index]) <= 1e-13*math.Abs(q), "%v uniform support: %v", edge, rimPressure)
		check(t, math.Abs(rimLine[index]) <= 1e-13*math.Abs(p), "%v inner support: %v", edge, rimLine)
	}
}

func TestAnnularUniformSmallHoleApproachesTheSolidPlate(t *testing.T) {
	plate, err := NewPlate(12.0, 1.0, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		annular, err := AnnularUniform(plate, edge, 1, 1e-4, 1, 0.5)
		check(t, err == nil, "annular: %v", err)
		solid, err := CircularUniform(plate, edge, 1, 1, 0.5)
		check(t, err == nil, "solid: %v", err)
		rel := math.Abs(annular[0]-solid[0]) / math.Abs(solid[0])
		check(t, rel <= 1e-5, "%v relative deflection %v", edge, rel)
	}
}

func annularInputErrors[T Float](t *testing.T) {
	t.Helper()
	plate, err := NewPlate[T](12, 1, 0.3)
	check(t, err == nil, "plate: %v", err)
	nan, inf := math.NaN(), math.Inf(1)
	cases := []struct {
		args [4]float64
		name string
	}{
		{[4]float64{0, 0.3, 1, 0.3}, "a"},
		{[4]float64{-1, 0.3, 1, 0.3}, "a"},
		{[4]float64{nan, 0.3, 1, 0.3}, "a"},
		{[4]float64{inf, 0.3, 1, 0.3}, "a"},
		{[4]float64{1, 1, 1, 1}, "b"},
		{[4]float64{1, 2, 1, 1}, "b"},
		{[4]float64{1, 0, 1, 1}, "b"},
		{[4]float64{1, -0.3, 1, 1}, "b"},
		{[4]float64{1, nan, 1, 1}, "b"},
		{[4]float64{1, inf, 1, 1}, "b"},
		{[4]float64{1, 0.3, nan, 0.5}, "load"},
		{[4]float64{1, 0.3, inf, 0.5}, "load"},
		{[4]float64{1, 0.3, -inf, 0.5}, "load"},
		{[4]float64{1, 0.3, 1, 0.2}, "r"},
		{[4]float64{1, 0.3, 1, 2}, "r"},
		{[4]float64{1, 0.3, 1, nan}, "r"},
		{[4]float64{1, 0.3, 1, inf}, "r"},
		{[4]float64{0, 0, nan, nan}, "a"},
		{[4]float64{1, 0, nan, nan}, "b"},
		{[4]float64{1, 0.3, nan, nan}, "load"},
	}
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		for _, c := range cases {
			a, b, load, r := T(c.args[0]), T(c.args[1]), T(c.args[2]), T(c.args[3])
			for _, f := range []struct {
				call func(*Plate[T], Edge, T, T, T, T) ([5]T, error)
				name string
			}{{AnnularUniform[T], "q"}, {AnnularInnerLoad[T], "p"}} {
				want := c.name
				if want == "load" {
					want = f.name
				}
				v, err := f.call(plate, edge, a, b, load, r)
				var input *InvalidInputError
				check(t, errors.As(err, &input) && input.Name == want, "%v %s %v: want %s got %v", edge, f.name, c.args, want, err)
				check(t, v == [5]T{}, "error output: %v", v)
			}
		}
	}
}

func TestAnnularUniformAndAnnularInnerLoadRejectBadRadiiAndNonFiniteLoad(t *testing.T) {
	annularInputErrors[float64](t)
	annularInputErrors[float32](t)
}
