package platesshells

import (
	"errors"
	"math"
	"testing"
)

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
	p1, err1 := NewPlate(70e9, 0.002, 0.33)
	p2, err2 := NewPlate(70e9, 0.004, 0.33)
	if err1 != nil || err2 != nil || math.Abs(p2.D/p1.D-8) > 1e-14 {
		t.Fatalf("ratio %v %v", err1, err2)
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
	if err != nil || math.Float64bits(p.D) != math.Float64bits(1) {
		t.Fatalf("d %v %v", p, err)
	}
	q, err := NewPlate[float32](16, 1, 0.5)
	if err != nil || math.Abs(float64(q.D)-16.0/9) > 1e-6 {
		t.Fatalf("d32 %v %v", q, err)
	}
	_, err = NewPlate(0.0, 1.0, 0.3)
	wantName(t, err, "e")
	_, err = NewPlate(1.0, math.NaN(), 0.3)
	wantName(t, err, "h")
	_, err = NewPlate[float32](1, 1, -1)
	wantName(t, err, "nu")
	_, err = NewPlate(1.0, 1.0, 0.500001)
	wantName(t, err, "nu")
	_, err = NewPlate[float32](1e30, 1e4, 0.3)
	wantName(t, err, "h")
}

func TestEdgeString(t *testing.T) {
	if EdgeSimplySupported.String() != "SimplySupported" || EdgeClamped.String() != "Clamped" || Edge(9).String() != "Edge(unknown)" {
		t.Fatal("Edge.String")
	}
}
