package platesshells

import (
	"errors"
	"math"
	"testing"
)

func TestPlateFloatHelpers(t *testing.T) {
	testFloatHelpers[float64](t)
	testFloatHelpers[float32](t)
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	nan := fromF64[T](math.NaN())
	for _, pair := range [][2]T{{abs(T(-2)), 2}, {sqrt(T(4)), 2}, {ln(T(1)), 0}, {ln_1p(T(0)), 0}, {hypot(T(3), T(4)), 5}, {exp(T(0)), 1}, {exp_m1(T(0)), 0}, {sin(T(0)), 0}, {cos(T(0)), 1}, {lnRatio(T(1), T(1)), 0}, {lnRatio(T(8), T(1)), ln(T(8))}, {fmin(nan, T(2)), 2}, {fmax(nan, T(2)), 2}} {
		if pair[0] != pair[1] {
			t.Fatalf("float helper: %v", pair)
		}
	}
	if !isNaN(fmin(T(2), nan)) || !isNaN(fmax(T(2), nan)) || fmin(T(1), T(2)) != 1 || fmax(T(2), T(1)) != 2 {
		t.Fatal("min/max must preserve Rust comparison and NaN rules")
	}
}

func plateRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	return []T{p.D}, nil
}

func TestPlateRowsF64AndF32(t *testing.T) {
	a := replay(t, "plate", "-", plateRow[float64])
	b := replay(t, "plate", "-", plateRow[float32])
	if a.rows != 13 || a.errorRows != 6 || b.rows != 13 || b.errorRows != 6 {
		t.Fatalf("counts %+v %+v", a, b)
	}
}

func TestPlateRigidityScalesWithTheCubeOfTheThickness(t *testing.T) {
	p1, _ := NewPlate(70e9, 0.002, 0.33)
	p2, _ := NewPlate(70e9, 0.004, 0.33)
	if math.Abs(p2.D/p1.D-8) > 1e-14 {
		t.Fatal("ratio")
	}
}

func wantName(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Fatalf("want input %q, got %v", name, err)
	}
}

func TestPlateRigidityAndChecks(t *testing.T) {
	p, err := NewPlate(12.0, 1.0, 0.0)
	if err != nil || p.D != 1 {
		t.Fatalf("d %v %v", p, err)
	}
	q, err := NewPlate[float32](16, 1, 0.5)
	if err != nil || math.Abs(float64(q.D)-16.0/9) > 1e-6 {
		t.Fatalf("d32 %v %v", q, err)
	}
	for _, c := range []struct {
		e, h, nu float64
		name     string
	}{{0, 1, 0.3, "e"}, {1, math.NaN(), 0.3, "h"}, {1, 1, -1, "nu"}, {1, 1, 0.500001, "nu"}} {
		_, err = NewPlate(c.e, c.h, c.nu)
		wantName(t, err, c.name)
	}
	_, err = NewPlate[float32](1e30, 1e4, 0.3)
	wantName(t, err, "h")
	if EdgeSimplySupported.String() != "SimplySupported" || EdgeClamped.String() != "Clamped" || Edge(9).String() != "Edge(unknown)" {
		t.Fatal("Edge.String")
	}
}
