package platesshells

import (
	"bytes"
	"errors"
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/plates-shells/internal/fixture"
)

// offcentreReplay reads testdata/circular_offcentre.tsv (a copy of tests/data/circular_offcentre.tsv) and checks every row
// whose number of terms is at most maxTerms, at the tolerance of tests/circular_offcentre.rs.
func offcentreReplay[T Float](t *testing.T, maxTerms int) int {
	t.Helper()
	tab, err := fixture.Read("testdata/circular_offcentre.tsv")
	if err != nil {
		t.Fatal(err)
	}
	eps := float64(epsilon[T]())
	checked := 0
	for _, f := range tab.Rows {
		args, perr := fixture.Floats(f[3], ",")
		index, ierr := strconv.Atoi(f[4])
		if perr != nil || ierr != nil || len(args) != 9 {
			t.Fatalf("bad row %v", f)
		}
		terms := int(args[8])
		if terms > maxTerms {
			continue
		}
		edge := map[bool]Edge{true: EdgeClamped, false: EdgeSimplySupported}[f[1] == "clamped"]
		plate, perr := NewPlate(T(args[0]), T(args[1]), T(args[2]))
		if perr != nil {
			t.Fatal(perr)
		}
		got, cerr := CircularOffcentre(plate, edge, T(args[3]), T(args[4]), T(args[5]), [2]T{T(args[6]), T(args[7])}, terms)
		if cerr != nil {
			t.Fatalf("%v: %v", f, cerr)
		}
		oracle, scale, k := num(f[6]), num(f[7]), num(f[8])
		if d := math.Abs(float64(got[index]) - oracle); !(d <= k*eps*scale) {
			t.Errorf("%s %s %s index %d: got %e, oracle %e", f[0], f[1], f[2], index, float64(got[index]), oracle)
		}
		checked++
	}
	return checked
}

func TestCircularOffcentreCopyEqualsRepositoryTable(t *testing.T) {
	a, err := os.ReadFile("testdata/circular_offcentre.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if b := repoFile(t, "tests/data/circular_offcentre.tsv"); b != nil && !bytes.Equal(a, b) {
		t.Fatal("go/testdata/circular_offcentre.tsv differs from tests/data/circular_offcentre.tsv")
	}
}

func TestCircularOffcentreReplayFloat64(t *testing.T) {
	if n := offcentreReplay[float64](t, math.MaxInt); n != 432 {
		t.Fatalf("checked %d rows, want 432", n)
	}
}

func TestCircularOffcentreReplayFloat32(t *testing.T) {
	if n := offcentreReplay[float32](t, 200); n <= 200 {
		t.Fatalf("checked %d rows, want more than 200", n)
	}
}

func TestCircularOffcentreInvalidInput(t *testing.T) {
	plate, _ := NewPlate(12.0, 1.0, 0.3)
	nan := math.NaN()
	cases := []struct {
		name  string
		a, c  float64
		at    [2]float64
		terms int
	}{
		{"a", -1, 0.5, [2]float64{0.25, 1}, 20},
		{"c", 1, 1, [2]float64{0.25, 1}, 20},
		{"at", 1, 0.5, [2]float64{1.5, 1}, 20},
		{"at", 1, 0.5, [2]float64{0.5, 0}, 20},
		{"at", 1, 0.5, [2]float64{0.25, nan}, 20},
		{"terms", 1, 0.5, [2]float64{0.25, 1}, 0},
	}
	for _, c := range cases {
		_, err := CircularOffcentre(plate, EdgeClamped, c.a, 1, c.c, c.at, c.terms)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != c.name || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("want InvalidInputError %s, got %v", c.name, err)
		}
	}
	if _, err := CircularOffcentre(plate, EdgeClamped, 1, nan, 0.5, [2]float64{0.25, 1}, 5); err == nil || !strings.Contains(err.Error(), "p") {
		t.Errorf("p: got %v", err)
	}
}

func TestCircularOffcentreCentreLoad(t *testing.T) {
	plate, _ := NewPlate(12.0, 1.0, 0.3)
	got, err := CircularOffcentre(plate, EdgeClamped, 2, 3, 0, [2]float64{0.7, 1.1}, 12)
	want, _ := CircularPoint(plate, EdgeClamped, 2, 3, 0.7)
	if err != nil || got != [4]float64{want[0], want[2], want[3], 0} {
		t.Errorf("got %v %v, want %v", got, err, want)
	}
}
