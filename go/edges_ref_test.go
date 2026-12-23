package platesshells

import (
	"errors"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

// refRows reads a reference file of tests/data in place and drops comments and the header.
func refRows(t *testing.T, name string) [][]string {
	t.Helper()
	data, err := os.ReadFile(filepath.Join("..", "tests", "data", name)) //nolint:gosec // fixed test data path
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows[1:]
}

func nums(t *testing.T, s string) []float64 {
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

func annularEdgeOf(t *testing.T, s string) [2]AnnularEdge {
	t.Helper()
	m := map[string]AnnularEdge{"ss": AnnularSimplySupported, "clamped": AnnularClamped, "guided": AnnularGuided, "free": AnnularFree}
	p := strings.Split(s, ",")
	return [2]AnnularEdge{m[p[0]], m[p[1]]}
}

func annularReference[T Float](t *testing.T, file string) {
	t.Helper()
	rows := refRows(t, file)
	for _, f := range rows {
		a := nums(t, f[3])
		g := func(i int) T { return T(a[i]) }
		plate, err := NewPlate(g(0), g(1), g(2))
		if err != nil {
			t.Fatal(err)
		}
		edges := annularEdgeOf(t, f[1])
		var got [5]T
		if f[0] == "annular_ring" {
			got, err = AnnularRing(plate, edges, g(3), g(4), g(5), g(6), g(7))
		} else {
			got, err = AnnularUniformEdges(plate, edges, g(3), g(4), g(5), g(7))
		}
		if err != nil {
			t.Fatalf("%v: %v", f, err)
		}
		idx, _ := strconv.Atoi(f[4])
		o, _ := strconv.ParseFloat(f[6], 64)
		scale, _ := strconv.ParseFloat(f[7], 64)
		k, _ := strconv.ParseFloat(f[8], 64)
		if d := math.Abs(float64(got[idx]) - o); !(d <= k*float64(epsilon[T]())*scale) {
			t.Fatalf("%v: got %v diff %v", f, got[idx], d)
		}
	}
	t.Logf("%s: %d rows", file, len(rows))
}

func TestAnnularEdgesReferenceF64(t *testing.T) { annularReference[float64](t, "annular_edges.tsv") }

func TestAnnularEdgesReferenceF32(t *testing.T) {
	annularReference[float32](t, "annular_edges_f32.tsv")
}

func invalidName(err error) string {
	var e *InvalidInputError
	if errors.As(err, &e) {
		return e.Name
	}
	return ""
}

func TestAnnularEdgesInvalidInputs(t *testing.T) {
	plate, _ := NewPlate(12.0, 1.0, 0.3)
	e := [2]AnnularEdge{AnnularClamped, AnnularFree}
	_, err := AnnularUniformEdges(plate, [2]AnnularEdge{AnnularFree, AnnularGuided}, 1, 0.2, 1, 0.5)
	if invalidName(err) != "edges" {
		t.Fatalf("edges: %v", err)
	}
	_, err = AnnularUniformEdges(plate, e, 1, 1, 1, 0.5)
	if invalidName(err) != "b" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("b: %v", err)
	}
	_, err = AnnularUniformEdges(plate, e, 1, 0.2, math.NaN(), 0.5)
	if invalidName(err) != "q" {
		t.Fatalf("q: %v", err)
	}
	_, err = AnnularRing(plate, e, 1, 0.2, 1, 1.5, 0.5)
	if invalidName(err) != "c" {
		t.Fatalf("c: %v", err)
	}
	_, err = AnnularRing(plate, e, 1, 0.2, 1, 0.5, 2)
	if invalidName(err) != "r" {
		t.Fatalf("r: %v", err)
	}
}

func levyEdgeOf(t *testing.T, s string) LevyEdge {
	t.Helper()
	m := map[string]LevyEdge{"ss": LevyEdgeSimplySupported, "clamped": LevyEdgeClamped, "free": LevyEdgeFree}
	return m[s]
}

func TestLevyEdgesReference(t *testing.T) {
	rows := refRows(t, "levy_edges.tsv")
	for _, f := range rows {
		a := nums(t, f[3])
		x, _ := strconv.ParseFloat(f[4], 64)
		y, _ := strconv.ParseFloat(f[5], 64)
		terms, _ := strconv.ParseUint(f[6], 10, 32)
		idx, _ := strconv.Atoi(f[7])
		o, _ := strconv.ParseFloat(f[8], 64)
		scale, _ := strconv.ParseFloat(f[9], 64)
		plate, err := NewPlate(a[0], a[1], a[2])
		if err != nil {
			t.Fatal(err)
		}
		edges := [2]LevyEdge{levyEdgeOf(t, f[1]), levyEdgeOf(t, f[2])}
		size, at := [2]float64{a[3], a[4]}, [2]float64{x, y}
		var got [4]float64
		switch f[0] {
		case "uniform":
			got, err = LevyEdgesUniform(plate, edges, size, a[5], at, uint32(terms))
		case "hydrostatic":
			got, err = LevyEdgesHydrostatic(plate, edges, size, [2]float64{a[5], a[6]}, at, uint32(terms))
		default:
			got, err = LevyEdgesPoint(plate, edges, size, a[5], [2]float64{a[6], a[7]}, at, uint32(terms))
		}
		if err != nil {
			t.Fatalf("%v: %v", f, err)
		}
		if d := math.Abs(got[idx] - o); !(d <= 1e-10*scale) {
			t.Fatalf("%v: got %v diff %v", f, got[idx], d)
		}
	}
	t.Logf("levy_edges.tsv: %d rows", len(rows))
}

func TestLevyEdgesInvalidInputs(t *testing.T) {
	plate, _ := NewPlate(12.0, 1.0, 0.3)
	ed := [2]LevyEdge{LevyEdgeFree, LevyEdgeClamped}
	ok, at := [2]float64{2, 3}, [2]float64{1, 0.5}
	check := func(want string, err error) {
		t.Helper()
		if invalidName(err) != want {
			t.Fatalf("want %s, got %v", want, err)
		}
	}
	_, err := LevyEdgesUniform(plate, ed, [2]float64{0, 3}, 1, at, 5)
	check("size", err)
	_, err = LevyEdgesUniform(plate, ed, ok, math.NaN(), at, 5)
	check("q", err)
	_, err = LevyEdgesUniform(plate, ed, ok, 1, [2]float64{2.5, 0}, 5)
	check("at", err)
	_, err = LevyEdgesUniform(plate, ed, ok, 1, at, 0)
	check("terms", err)
	_, err = LevyEdgesHydrostatic(plate, ed, ok, [2]float64{0, math.Inf(1)}, at, 5)
	check("q", err)
	_, err = LevyEdgesPoint(plate, ed, ok, 1, [2]float64{1, 1.5}, at, 5)
	check("load_at", err)
	_, err = LevyEdgesPoint(plate, ed, ok, math.NaN(), [2]float64{1, 0}, at, 5)
	check("p", err)
}
