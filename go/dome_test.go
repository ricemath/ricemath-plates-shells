package platesshells

import (
	"errors"
	"math"
	"testing"
)

func domeRows[T Float](t *testing.T, name string, count int, f func(T, T, T) ([2]T, error)) {
	r := replay(t, name, "-", func(c *kase) ([]T, error) {
		v, err := f(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
		return v[:], err
	})
	check(t, r.rows == count && r.errorRows == 4, "counts: %+v", r)
}

func TestSphericalDomeWeightRowsF64AndF32(t *testing.T) {
	domeRows(t, "spherical_dome_weight", 52, SphericalDomeWeight[float64])
	domeRows(t, "spherical_dome_weight", 52, SphericalDomeWeight[float32])
}

func TestSphericalDomeSnowRowsF64AndF32(t *testing.T) {
	domeRows(t, "spherical_dome_snow", 44, SphericalDomeSnow[float64])
	domeRows(t, "spherical_dome_snow", 44, SphericalDomeSnow[float32])
}

func TestConicalRoofWeightRowsF64AndF32(t *testing.T) {
	domeRows(t, "conical_roof_weight", 52, ConicalRoofWeight[float64])
	domeRows(t, "conical_roof_weight", 52, ConicalRoofWeight[float32])
}

func TestSphericalDomeWeightCapVerticalEquilibrium(t *testing.T) {
	for _, phi := range []float64{0.2, 1, 2} {
		v, err := SphericalDomeWeight(2., 5., phi)
		rim, load := -2*math.Pi*5*math.Pow(math.Sin(phi), 2)*v[0], 2*math.Pi*25*(1-math.Cos(phi))*2
		check(t, err == nil && math.Abs(rim-load) <= 1e-13*math.Abs(load), "equilibrium: %v %v", v, err)
	}
}

func TestSphericalDomeSnowNormalEquilibrium(t *testing.T) {
	for _, phi := range []float64{0, 0.5, 1.2} {
		v, err := SphericalDomeSnow(2., 5., phi)
		check(t, err == nil && math.Abs((v[0]+v[1])/5+2*math.Pow(math.Cos(phi), 2)) <= 2e-13, "equilibrium: %v %v", v, err)
	}
}

func TestSphericalDomeWeightHoopChangesFromCompressionToTension(t *testing.T) {
	a, ea := SphericalDomeWeight(2., 5., 0.85)
	b, eb := SphericalDomeWeight(2., 5., 0.95)
	check(t, ea == nil && eb == nil && a[1] < 0 && b[1] > 0, "hoop: %v %v", a, b)
}

func TestConicalRoofWeightApexHasZeroForces(t *testing.T) {
	for _, alpha := range []float64{0, 0.5, 1.2} {
		v, err := ConicalRoofWeight(2., alpha, 0.)
		check(t, err == nil && v == [2]float64{}, "apex: %v %v", v, err)
	}
}

func domeInvalid[T Float](t *testing.T) {
	funcs := []func(T, T, T) ([2]T, error){SphericalDomeWeight[T], SphericalDomeSnow[T], ConicalRoofWeight[T]}
	for _, c := range []struct {
		i       int
		a, b, c float64
		name    string
	}{
		{0, 2, 5, math.Pi, "phi"},
		{1, 2, 5, 1.6, "phi"},
		{2, 2, math.Pi / 2, 1, "alpha"},
		{2, 2, 0.5, -1, "s"},
		{0, 2, 5, -0.1, "phi"},
		{1, 2, 5, -0.1, "phi"},
		{2, 2, -0.1, -1, "alpha"},
	} {
		_, err := funcs[c.i](T(c.a), T(c.b), T(c.c))
		var input *InvalidInputError
		check(t, errors.As(err, &input) && input.Name == c.name, "%+v: %v", c, err)
	}
	for i, f := range funcs {
		names := [3]string{"g", "radius", "phi"}
		if i == 1 {
			names[0] = "s"
		}
		if i == 2 {
			names = [3]string{"g", "alpha", "s"}
		}
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			for j, name := range names {
				args := [3]T{2, 5, -1}
				if i == 2 {
					args = [3]T{2, 0.5, -1}
				}
				if j == 0 {
					args[1] = -1 // Later invalid arguments must not hide the load error.
				}
				if j == 2 {
					args[2] = 1
				}
				args[j] = T(bad)
				_, err := f(args[0], args[1], args[2])
				var input *InvalidInputError
				check(t, errors.As(err, &input) && input.Name == name, "%v %v: %v", names, args, err)
			}
		}
		if i < 2 {
			for _, r := range []T{0, -1} {
				_, err := f(2, r, -1)
				check(t, errorMatches("InvalidInput:radius", err), "radius: %v", err)
			}
		}
	}
}

func TestSphericalDomeWeightSphericalDomeSnowConicalRoofWeightInvalidInputs(t *testing.T) {
	domeInvalid[float64](t)
	domeInvalid[float32](t)
}

func TestSphericalDomeSnowEquatorAndConicalRoofWeightAxisAreIncluded(t *testing.T) {
	a, ea := SphericalDomeSnow(2., 5., math.Pi/2)
	b, eb := ConicalRoofWeight(2., 0., 3.)
	check(t, ea == nil && eb == nil && math.Abs(a[0]+a[1]) < 1e-13 && b == [2]float64{-3, 0}, "endpoints: %v %v", a, b)
}

func domeEndpoints[T Float](t *testing.T) {
	pi := T(math.Pi)
	near := pi - epsilon[T]()*pi
	v, err := SphericalDomeWeight(T(2), T(5), near)
	check(t, err == nil && isFinite(v[0]) && v[0] < 0, "near pi: %v %v", v, err)
	a, ea := SphericalDomeSnow(T(2), T(5), pi/2)
	b, eb := ConicalRoofWeight(T(2), T(0), T(3))
	check(t, ea == nil && eb == nil && a[0] == -5 && a[1] == 5 && b == [2]T{-3, 0}, "endpoints: %v %v", a, b)
}

func TestSphericalDomeWeightSphericalDomeSnowConicalRoofWeightTypedEndpoints(t *testing.T) {
	domeEndpoints[float64](t)
	domeEndpoints[float32](t)
}
