package platesshells

import (
	"errors"
	"math"
	"testing"
)

func membraneRows[T Float](t *testing.T) {
	for _, c := range []struct {
		name       string
		rows, errs int
	}{{"sphere_pressure", 15, 3}, {"cylinder_pressure", 14, 2}, {"cone_pressure", 20, 4}, {"ellipsoid_pressure", 100, 4}, {"torus_pressure", 45, 5}} {
		r := replay(t, c.name, "-", func(k *kase) ([]T, error) {
			p, a, b, phi := arg[T](k, 0), arg[T](k, 1), arg[T](k, 2), arg[T](k, 3)
			var v [2]T
			var err error
			switch c.name {
			case "sphere_pressure":
				v, err = SpherePressure(p, a)
			case "cylinder_pressure":
				v, err = CylinderPressure(p, a)
			case "cone_pressure":
				v, err = ConePressure(p, a, b)
			case "ellipsoid_pressure":
				v, err = EllipsoidPressure(p, a, b, phi)
			case "torus_pressure":
				v, err = TorusPressure(p, a, b, phi)
			}
			return v[:], err
		})
		check(t, r.rows == c.rows && r.errorRows == c.errs, "counts: %+v", r)
	}
}

func TestSpherePressureCylinderPressureConePressureEllipsoidPressureTorusPressureRows(t *testing.T) {
	membraneRows[float64](t)
	membraneRows[float32](t)
}

func TestSpherePressureCylinderPressureLimits(t *testing.T) {
	for _, p := range []float64{-7, 0, 5} {
		s, err := SpherePressure(p, 2)
		check(t, err == nil, "sphere: %v", err)
		for _, phi := range []float64{0, 0.7, 1.5} {
			e, ellErr := EllipsoidPressure(p, 2, 2, phi)
			for i, v := range e {
				check(t, ellErr == nil && math.Abs(v-s[i]) <= 4*float64(epsilon[float64]())*math.Abs(s[i]), "sphere limit: %v %v", e, ellErr)
			}
		}
		c, err := ConePressure(p, 0, 2)
		cy, ce := CylinderPressure(p, 2)
		check(t, err == nil && ce == nil && c == cy, "cylinder limit: %v %v", c, cy)
	}
}

func TestEllipsoidPressureLaplaceEquilibrium(t *testing.T) {
	for _, p := range []float64{-7, 5} {
		for _, axes := range [][2]float64{{2, 1}, {1, 2}} {
			for _, phi := range []float64{0.3, 1, 1.5} {
				a, b := axes[0], axes[1]
				gg := math.Hypot(a*math.Sin(phi), b*math.Cos(phi))
				r1, r2 := a*a*b*b/(gg*gg*gg), a*a/gg
				n, err := EllipsoidPressure(p, a, b, phi)
				check(t, err == nil && math.Abs(n[0]/r1+n[1]/r2-p) <= 1e-13*math.Abs(p), "equilibrium: %v %v", n, err)
			}
		}
	}
}

func TestTorusPressureHoopForceIsConstant(t *testing.T) {
	for _, p := range []float64{-7, 0, 5} {
		for _, phi := range []float64{-1, 0, 2} {
			v, err := TorusPressure(p, 1, 3, phi)
			check(t, err == nil && v[1] == p/2, "hoop: %v %v", v, err)
		}
	}
}

func pressureError(_ [2]float64, err error) error { return err }

func assertInput(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	check(t, errors.As(err, &e) && e.Name == name && errors.Is(err, ErrInvalidInput), "want InvalidInput %s, got %v", name, err)
}

func TestSpherePressureCylinderPressureConePressureEllipsoidPressureTorusPressureInvalidInputsAndCheckOrder(t *testing.T) {
	nan, inf := math.NaN(), math.Inf(1)
	for _, c := range []struct {
		err  error
		name string
	}{
		{pressureError(SpherePressure(1., 0)), "radius"},
		{pressureError(CylinderPressure(1., 0)), "radius"},
		{pressureError(ConePressure(1., math.Pi/2, 1)), "alpha"},
		{pressureError(TorusPressure(1., 1, 1, 0)), "r0"},
		{pressureError(TorusPressure(1., 1, 0.5, 0)), "r0"},
		{pressureError(SpherePressure(nan, 0)), "p"},
		{pressureError(CylinderPressure(inf, 0)), "p"},
		{pressureError(ConePressure(nan, -1, 0)), "p"},
		{pressureError(ConePressure(1., -1, 0)), "alpha"},
		{pressureError(ConePressure(1., 0, 0)), "r0"},
		{pressureError(EllipsoidPressure(nan, 0, 0, -1)), "p"},
		{pressureError(EllipsoidPressure(1., 0, 0, -1)), "a"},
		{pressureError(EllipsoidPressure(1., 1, 0, -1)), "b"},
		{pressureError(EllipsoidPressure(1., 1, 1, -1)), "phi"},
		{pressureError(EllipsoidPressure(1., 1, 1, math.Pi+0.1)), "phi"},
		{pressureError(TorusPressure(nan, 0, 0, nan)), "p"},
		{pressureError(TorusPressure(1., 0, 0, nan)), "a"},
		{pressureError(TorusPressure(1., 1, 1, nan)), "r0"},
		{pressureError(TorusPressure(1., 1, 2, nan)), "phi"},
	} {
		assertInput(t, c.err, c.name)
	}
}
