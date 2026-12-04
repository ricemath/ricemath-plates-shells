package platesshells

import (
	"errors"
	"math"
	"testing"
)

func circularPointRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	v, err := CircularPoint(p, edgeOf(c), arg[T](c, 3), arg[T](c, 4), arg[T](c, 5))
	return v[:], err
}

func circularPatchRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	v, err := CircularPatch(p, edgeOf(c), arg[T](c, 3), arg[T](c, 4), arg[T](c, 5), arg[T](c, 6))
	return v[:], err
}

func TestCircularPointRowsF64AndF32(t *testing.T) {
	for _, m := range []string{"ss", "clamped"} {
		a := replay(t, "circular_point", m, circularPointRow[float64])
		b := replay(t, "circular_point", m, circularPointRow[float32])
		t.Logf("%s f64 %+v; f32 %+v", m, a, b)
		check(t, a.rows == 154 && a.errorRows == 4 && b.rows == 154 && b.errorRows == 4, "counts: %+v %+v", a, b)
	}
}

func TestCircularPatchRowsF64AndF32(t *testing.T) {
	for _, m := range []string{"ss", "clamped"} {
		a := replay(t, "circular_patch", m, circularPatchRow[float64])
		b := replay(t, "circular_patch", m, circularPatchRow[float32])
		t.Logf("%s f64 %+v; f32 %+v", m, a, b)
		check(t, a.rows == 544 && a.errorRows == 4 && b.rows == 544 && b.errorRows == 4, "counts: %+v %+v", a, b)
	}
}

func TestCircularPatchCoveringThePlateMatchesUniform(t *testing.T) {
	p, err := NewPlate(12.0, 1.0, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		for _, r := range []float64{0, 0.3, 0.9, 1} {
			got, err := CircularPatch(p, edge, 1, 2.5, 1, r)
			check(t, err == nil, "patch: %v", err)
			want, err := CircularUniform(p, edge, 1, 2.5, r)
			check(t, err == nil, "uniform: %v", err)
			for i := range got {
				check(t, math.Abs(got[i]-want[i]) <= 1e-13, "%v r=%g component %d: %g vs %g", edge, r, i, got[i], want[i])
			}
		}
	}
}

func TestCircularPointAndCircularPatchShearMatchesStatics(t *testing.T) {
	p, err := NewPlate(12.0, 1.0, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		for _, r := range []float64{0.5, 0.8} {
			point, err := CircularPoint(p, edge, 1, 4, r)
			check(t, err == nil, "point: %v", err)
			check(t, math.Abs(2*math.Pi*r*point[4]+4) <= 4e-12, "point shear: %v", point)
			disk, err := CircularPatch(p, edge, 1, 6, 0.4, r)
			check(t, err == nil, "patch: %v", err)
			load := 6 * math.Pi * 0.4 * 0.4
			check(t, math.Abs(2*math.Pi*r*disk[4]+load) <= 1e-12*load, "patch shear: %v", disk)
		}
	}
}

func TestCircularPointLoadEdgeConditions(t *testing.T) {
	p, err := NewPlate(12.0, 1.0, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		v, err := CircularPoint(p, edge, 1, 3, 1)
		check(t, err == nil, "point: %v", err)
		i := 2
		if edge == EdgeClamped {
			i = 1
		}
		check(t, math.Abs(v[0]) <= 3e-14 && math.Abs(v[i]) <= 3e-14, "support: %v", v)
	}
}

func circularLoadRejectedInputs[T Float](t *testing.T) {
	t.Helper()
	p, err := NewPlate[T](12, 1, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, edge := range []Edge{EdgeSimplySupported, EdgeClamped} {
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1), 2} {
			v, err := CircularPoint(p, edge, 1, 1, T(bad))
			var input *InvalidInputError
			check(t, errors.As(err, &input) && input.Name == "r" && v == [5]T{}, "point radius %g: %v", bad, err)
			v, err = CircularPatch(p, edge, 1, 1, T(bad), 0.5)
			check(t, errors.As(err, &input) && input.Name == "c" && v == [5]T{}, "patch radius %g: %v", bad, err)
		}
		for _, c := range []struct {
			a, load, radius float64
			name            string
		}{
			{0, math.NaN(), math.NaN(), "a"},
			{-1, 1, 0.5, "a"},
			{math.NaN(), 1, 0.5, "a"},
			{math.Inf(1), 1, 0.5, "a"},
			{1, math.NaN(), math.NaN(), "load"},
			{1, math.Inf(1), 0.5, "load"},
			{1, math.Inf(-1), 0.5, "load"},
		} {
			_, err := CircularPoint(p, edge, T(c.a), T(c.load), T(c.radius))
			var input *InvalidInputError
			name := c.name
			if name == "load" {
				name = "p"
			}
			check(t, errors.As(err, &input) && input.Name == name, "point order: %v", err)
			_, err = CircularPatch(p, edge, T(c.a), T(c.load), T(c.radius), T(math.NaN()))
			if c.name == "load" {
				name = "q"
			}
			check(t, errors.As(err, &input) && input.Name == name, "patch order: %v", err)
		}
		for _, r := range []float64{-1, 2, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := CircularPatch(p, edge, 1, 1, 0.4, T(r))
			var input *InvalidInputError
			check(t, errors.As(err, &input) && input.Name == "r", "patch r: %v", err)
		}
	}
}

func TestCircularPointAndCircularPatchRejectedInputs(t *testing.T) {
	circularLoadRejectedInputs[float64](t)
	circularLoadRejectedInputs[float32](t)
}
