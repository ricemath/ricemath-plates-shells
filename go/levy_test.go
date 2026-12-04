package platesshells

import (
	"math"
	"testing"
)

type levySolver[T Float] func(*Plate[T], [2]T, T, [2]T, uint32) ([4]T, error)

func levyRows[T Float](t *testing.T) {
	for i, f := range []levySolver[T]{LevySimplySupported[T], LevyClamped[T]} {
		r := replay(t, []string{"levy_simply_supported", "levy_clamped"}[i], "-", func(c *kase) ([]T, error) {
			p, err := plateOf[T](c)
			if err != nil {
				return nil, err
			}
			v, err := f(p, [2]T{arg[T](c, 3), arg[T](c, 4)}, arg[T](c, 5), [2]T{arg[T](c, 6), arg[T](c, 7)}, uint32(c.args[8]))
			return v[:], err
		})
		check(t, r.rows == 244 && r.errorRows == 4, "counts: %+v", r)
	}
}

func TestLevySimplySupportedLevyClampedRowsF64AndF32(t *testing.T) {
	levyRows[float64](t)
	levyRows[float32](t)
}

func TestLevySimplySupportedLevyClampedProperties(t *testing.T) {
	p, err := NewPlate(12., 1., 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, f := range []levySolver[float64]{LevySimplySupported[float64], LevyClamped[float64]} {
		t.Run("deflection_vanishes_at_both_edges", func(t *testing.T) {
			for _, x := range []float64{0, 0.6, 1, 2} {
				for _, y := range []float64{-1.5, 1.5} {
					v, err := f(p, [2]float64{2, 3}, 1, [2]float64{x, y}, 41)
					check(t, err == nil && math.Abs(v[0]) <= 1e-12*16/p.D, "edge: %v %v", v, err)
				}
			}
		})
		t.Run("reflection_preserves_deflection_and_bending_and_reverses_twist", func(t *testing.T) {
			a, ea := f(p, [2]float64{2, 3}, 1, [2]float64{0.6, 0.4}, 41)
			b, eb := f(p, [2]float64{2, 3}, 1, [2]float64{0.6, -0.4}, 41)
			b[3] = -b[3]
			check(t, ea == nil && eb == nil && a == b, "reflection: %v %v", a, b)
		})
		t.Run("long_plate_centre_approaches_strip_deflection", func(t *testing.T) {
			v, err := f(p, [2]float64{1, 20}, 1, [2]float64{0.5, 0}, 201)
			check(t, err == nil && math.Abs(v[0]/(5/(384*p.D))-1) <= 1e-6, "strip: %v %v", v, err)
		})
	}
}

func levyInvalid[T Float](t *testing.T) {
	p, err := NewPlate[T](12, 1, 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, f := range []levySolver[T]{LevySimplySupported[T], LevyClamped[T]} {
		for _, c := range []struct {
			size  [2]float64
			q     float64
			at    [2]float64
			terms uint32
			name  string
		}{
			{[2]float64{2, 3}, 1, [2]float64{0.6, 0.4}, 0, "terms"},
			{[2]float64{2, 3}, 1, [2]float64{0.6, 1.6}, 41, "at"},
			{[2]float64{0, 3}, 1, [2]float64{}, 41, "size"},
			{[2]float64{2, 0}, 1, [2]float64{}, 41, "size"},
			{[2]float64{math.NaN(), 3}, math.NaN(), [2]float64{math.NaN(), 0}, 0, "size"},
			{[2]float64{2, math.Inf(1)}, 1, [2]float64{}, 41, "size"},
			{[2]float64{2, 3}, math.NaN(), [2]float64{math.NaN(), 0}, 0, "q"},
			{[2]float64{2, 3}, math.Inf(1), [2]float64{}, 41, "q"},
			{[2]float64{2, 3}, 1, [2]float64{math.NaN(), 0}, 0, "at"},
			{[2]float64{2, 3}, 1, [2]float64{0, math.NaN()}, 41, "at"},
			{[2]float64{2, 3}, 1, [2]float64{-0.1, 0}, 41, "at"},
			{[2]float64{2, 3}, 1, [2]float64{2.1, 0}, 41, "at"},
			{[2]float64{2, 3}, 1, [2]float64{0, -1.6}, 41, "at"},
			{[2]float64{2, -1}, math.NaN(), [2]float64{}, 0, "size"},
			{[2]float64{2, 3}, 1, [2]float64{0, math.Inf(-1)}, 0, "at"},
		} {
			v, err := f(p, [2]T{T(c.size[0]), T(c.size[1])}, T(c.q), [2]T{T(c.at[0]), T(c.at[1])}, c.terms)
			check(t, errorMatches("InvalidInput:"+c.name, err) && v == [4]T{}, "%+v: %v", c, err)
		}
	}
}

func TestLevySimplySupportedLevyClampedInvalidInputsAndCheckOrder(t *testing.T) {
	levyInvalid[float64](t)
	levyInvalid[float32](t)
}
