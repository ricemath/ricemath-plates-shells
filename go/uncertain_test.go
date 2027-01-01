package platesshells

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func floats(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func closeTo(t *testing.T, got, want float64, label string) {
	t.Helper()
	if math.Abs(got-want) > 1e-9*math.Max(math.Abs(want), 1e-13) {
		t.Fatalf("%s: got %v want %v", label, got, want)
	}
}

func propagateByName(t *testing.T, name string, edge Edge, x, u []float64) ([]Result[float64], error) {
	t.Helper()
	switch name {
	case "circular_uniform":
		return CircularUniformPropagate(edge, x, u, nil)
	case "circular_point":
		return CircularPointPropagate(edge, x, u, nil)
	case "circular_patch":
		return CircularPatchPropagate(edge, x, u, nil)
	case "annular_uniform":
		return AnnularUniformPropagate(edge, x, u, nil)
	case "annular_inner_load":
		return AnnularInnerLoadPropagate(edge, x, u, nil)
	case "sphere_pressure":
		return SpherePressurePropagate(x, u, nil)
	case "cylinder_pressure":
		return CylinderPressurePropagate(x, u, nil)
	case "cone_pressure":
		return ConePressurePropagate(x, u, nil)
	case "ellipsoid_pressure":
		return EllipsoidPressurePropagate(x, u, nil)
	case "torus_pressure":
		return TorusPressurePropagate(x, u, nil)
	case "spherical_dome_weight":
		return SphericalDomeWeightPropagate(x, u, nil)
	case "spherical_dome_snow":
		return SphericalDomeSnowPropagate(x, u, nil)
	case "conical_roof_weight":
		return ConicalRoofWeightPropagate(x, u, nil)
	case "plate":
		return NewPlatePropagate(x, u, nil)
	}
	t.Fatalf("unknown function %s", name)
	return nil, nil
}

func TestUncertainReferenceCopyEqualsRepositoryTable(t *testing.T) {
	a, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	b := repoFile(t, "tests/data/uncertain_reference.tsv")
	if !bytes.Equal(a, b) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func TestUncertainReferenceReplay(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		edge := EdgeClamped
		if f[1] == "ss" {
			edge = EdgeSimplySupported
		}
		out, err := propagateByName(t, f[0], edge, floats(t, f[2]), floats(t, f[3]))
		if err != nil {
			t.Fatalf("%s: %v", f[0], err)
		}
		i := mustInt(t, f[4])
		for j, want := range floats(t, f[6]) {
			closeTo(t, out[i].Gradient[j], want, f[0]+" gradient")
		}
		std := mustFloat(t, f[7])
		closeTo(t, out[i].StdDev, std, f[0]+" std_dev")
		rows++
	}
	if rows != 77 {
		t.Fatalf("replayed %d rows", rows)
	}
}

func TestUncertainValueHasPlainBitsAndExactGivesZero(t *testing.T) {
	plate, err := NewPlateU(Exact(12.0), Exact(1.0), Exact(0.3))
	if err != nil {
		t.Fatal(err)
	}
	got, err := CircularUniformU(plate, EdgeClamped, Exact(2.0), Exact(3.0), Exact(0.7))
	if err != nil {
		t.Fatal(err)
	}
	want, err := CircularUniform(plate.Plain, EdgeClamped, 2, 3, 0.7)
	if err != nil {
		t.Fatal(err)
	}
	for i := range want {
		if math.Float64bits(got[i].Value) != math.Float64bits(want[i]) || got[i].StdDev != 0 {
			t.Fatalf("output %d: %v want %v", i, got[i], want[i])
		}
	}
	m, err := SpherePressureU(Measured[float64]{2, 0.1}, Measured[float64]{3, 0.2})
	if err != nil {
		t.Fatal(err)
	}
	plain, err := SpherePressure(2.0, 3.0)
	if err != nil {
		t.Fatal(err)
	}
	if m[0].Value != plain[0] || m[1].StdDev <= 0 || m[0].Gradient != nil {
		t.Fatalf("%v", m)
	}
}

func TestUncertainErrorsCorrelationAndWarnings(t *testing.T) {
	var sd *StdDevError
	for _, s := range []float64{-1, math.NaN(), math.Inf(1)} {
		if _, err := NewMeasured(1.0, s); !errors.As(err, &sd) || sd.Input != "" {
			t.Fatalf("std %v: %v", s, err)
		}
	}
	_, err := SpherePressurePropagate([]float64{2, 3}, []float64{-0.1, 0.2}, nil)
	if !errors.As(err, &sd) || sd.Input != "p" || !strings.Contains(err.Error(), "std_dev") {
		t.Fatalf("got %v", err)
	}
	var ce *CorrelationError
	for _, r := range [][][]float64{{{1, 0.2}, {0.3, 1}}, {{0.9, 0}, {0, 1}}, {{1, 1.01}, {1.01, 1}}, {{1, math.NaN()}, {math.NaN(), 1}}} {
		if _, rerr := SpherePressurePropagate([]float64{2, 3}, []float64{0.1, 0.2}, r); !errors.As(rerr, &ce) {
			t.Fatalf("matrix %v: %v", r, rerr)
		}
	}
	for _, c := range []struct{ rho, want float64 }{{1, 0.35}, {-1, 0.05}, {0, 0.25}} {
		cout, cerr := SpherePressurePropagate([]float64{2, 3}, []float64{0.1, 0.2}, [][]float64{{1, c.rho}, {c.rho, 1}})
		if cerr != nil {
			t.Fatal(cerr)
		}
		closeTo(t, cout[0].StdDev, c.want, "correlation")
	}
	var in *InvalidInputError
	if _, ierr := SpherePressurePropagate([]float64{2, -3}, []float64{0, 0}, nil); !errors.As(ierr, &in) || in.Name != "radius" {
		t.Fatalf("got %v", ierr)
	}
	out, err := SpherePressurePropagate([]float64{2, 3}, []float64{0, 1.6}, nil)
	if err != nil || out[0].Warning == nil || out[0].Warning.Input != "radius" ||
		!strings.Contains(out[0].String(), "near_limit: radius") {
		t.Fatalf("warning: %v %v", out, err)
	}
}

func TestUncertainPatchSeamCornerWarns(t *testing.T) {
	x := []float64{12, 1, 0.3, 2, 3, 1, 1.001}
	u := []float64{0, 0, 0, 0, 0, 0.0005, 0.0005}
	out, err := CircularPatchPropagate(EdgeClamped, x, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	for i, r := range out {
		if r.Err == nil && (r.Warning == nil || r.Warning.Input != "r/c") {
			t.Fatalf("output %d: %v", i, r)
		}
	}
}

// mustFloat parses a fixture float or fails the test.
func mustFloat(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// mustInt parses a fixture integer or fails the test.
func mustInt(t *testing.T, s string) int {
	t.Helper()
	v, err := strconv.Atoi(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// mustUint32 parses a fixture unsigned integer or fails the test.
func mustUint32(t *testing.T, s string) uint32 {
	t.Helper()
	v, err := strconv.ParseUint(s, 10, 32)
	if err != nil {
		t.Fatal(err)
	}
	return uint32(v)
}

func TestDeviationOverflowCases(t *testing.T) {
	zeroDeviation := deviation([]float64{1e200, 1}, []float64{0, 1}, [][]float64{{1, 0}, {0, 1}})
	if zeroDeviation != 1 {
		t.Fatalf("zero deviation overflow case: got %v want 1", zeroDeviation)
	}
	negativeCorrelation := deviation([]float64{1e200, 1e200}, []float64{1, 1}, [][]float64{{1, -0.5}, {-0.5, 1}})
	if math.Abs(negativeCorrelation/1e200-1) > 4*math.Nextafter(1, 2)-4 {
		t.Fatalf("negative correlation case: got %v want 1e200", negativeCorrelation)
	}
	ordinary := deviation([]float64{3, 4}, []float64{0.1, 0.2}, [][]float64{{1, 0}, {0, 1}})
	if math.Abs(ordinary-math.Sqrt(0.73)) > math.Nextafter(1, 2)-1 {
		t.Fatalf("ordinary case: got %v want sqrt(0.73)", ordinary)
	}
}
