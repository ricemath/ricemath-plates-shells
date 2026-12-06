package platesshells

import (
	"math"
	"testing"
)

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	nan := fromF64[T](math.NaN())
	for _, pair := range [][2]T{{abs(T(-2)), 2}, {sqrt(T(4)), 2}, {ln(T(1)), 0}, {ln1p(T(0)), 0}, {hypot(T(3), T(4)), 5}, {exp(T(0)), 1}, {expM1(T(0)), 0}, {sin(T(0)), 0}, {cos(T(0)), 1}, {lnRatio(T(1), T(1)), 0}, {lnRatio(T(8), T(1)), ln(T(8))}, {fmin(nan, T(2)), 2}, {fmax(nan, T(2)), 2}} {
		check(t, pair[0] == pair[1], "float helper: %v", pair)
	}
	check(t, isNaN(fmin(T(2), nan)) && isNaN(fmax(T(2), nan)) && fmin(T(1), T(2)) == 1 && fmax(T(2), T(1)) == 2, "min/max must preserve Rust comparison and NaN rules")
}

func plateRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	return []T{p.D}, nil
}

func TestPlateRowsF64AndF32(t *testing.T) {
	testFloatHelpers[float64](t)
	testFloatHelpers[float32](t)
	a := replay(t, "plate", "-", plateRow[float64])
	b := replay(t, "plate", "-", plateRow[float32])
	check(t, a.rows == 13 && a.errorRows == 6 && b.rows == 13 && b.errorRows == 6, "counts %+v %+v", a, b)
}

func TestPlateRigidityScalesWithTheCubeOfTheThickness(t *testing.T) {
	p1, err := NewPlate(70e9, 0.002, 0.33)
	if err != nil {
		t.Fatal(err)
	}
	p2, err := NewPlate(70e9, 0.004, 0.33)
	if err != nil {
		t.Fatal(err)
	}
	check(t, !(math.Abs(p2.D/p1.D-8) > 1e-14), "ratio")
}

func TestPlateRigidityAndChecks(t *testing.T) {
	p, err := NewPlate(12.0, 1.0, 0.0)
	check(t, err == nil && p.D == 1, "d %v %v", p, err)
	q, err := NewPlate[float32](16, 1, 0.5)
	check(t, !(err != nil || math.Abs(float64(q.D)-16.0/9) > 1e-6), "d32 %v %v", q, err)
	for name, v := range map[string][][3]float64{"e": {{0, 1, 0.3}}, "h": {{1, math.NaN(), 0.3}}, "nu": {{1, 1, -1}, {1, 1, 0.500001}}} {
		for _, c := range v {
			_, err = NewPlate(c[0], c[1], c[2])
			check(t, errorMatches("InvalidInput:"+name, err), "want %s, got %v", name, err)
		}
	}
	_, err = NewPlate[float32](1e30, 1e4, 0.3)
	check(t, errorMatches("InvalidInput:h", err), "rigidity overflow: %v", err)
	check(t, EdgeSimplySupported.String() == "SimplySupported" && EdgeClamped.String() == "Clamped" && Edge(9).String() == "Edge(unknown)", "Edge.String")
}
