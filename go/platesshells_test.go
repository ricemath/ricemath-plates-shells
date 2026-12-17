package platesshells

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"testing"

	"ricemath.com/plates-shells/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b := repoFile(t, "Cargo.toml")
	m := regexp.MustCompile(`(?m)^version\s*=\s*"([^"]+)"`).FindSubmatch(b)
	if len(m) < 2 || string(m[1]) != Version {
		t.Fatalf("Version %q does not match Cargo.toml", Version)
	}
}

func TestInvalidInputError(t *testing.T) {
	var err error = &InvalidInputError{Name: "nu", Reason: "must be finite"}
	wrapped := fmt.Errorf("wrap: %w", err)
	if !errors.Is(wrapped, ErrInvalidInput) {
		t.Fatal("errors.Is with sentinel false")
	}
	if errors.Is(wrapped, errors.New("other")) {
		t.Fatal("errors.Is true for another error")
	}
	var target *InvalidInputError
	if !errors.As(wrapped, &target) || target.Name != "nu" || target.Reason != "must be finite" {
		t.Fatalf("errors.As gave %+v", target)
	}
	if got, want := err.Error(), "invalid input nu: must be finite"; got != want {
		t.Fatalf("Error() = %q, want %q", got, want)
	}
}

func TestReaderFixtures(t *testing.T) {
	for _, name := range []string{"cases.tsv", "cases_f32.tsv"} {
		tab, err := fixture.Read(filepath.Join("testdata", "fixtures", name))
		if err != nil {
			t.Fatal(err)
		}
		if len(tab.Rows) != 5565 {
			t.Fatalf("%s: %d rows, want 5565", name, len(tab.Rows))
		}
		if tab.Col("function") != 0 || tab.Col("nosuch") != -1 || tab.Col("k") < 0 {
			t.Fatalf("%s: bad columns %v", name, tab.Columns)
		}
	}
	tab, err := fixture.Read("testdata/fixtures/cases.tsv")
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"}
	if !slices.Equal(tab.Columns, want) {
		t.Fatalf("columns %v", tab.Columns)
	}
}

func TestReaderRefusesShortRow(t *testing.T) {
	p := filepath.Join(t.TempDir(), "bad.tsv")
	if err := os.WriteFile(p, []byte("# c\na\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(p); err == nil {
		t.Fatal("short row accepted")
	}
}

func TestFloatParsing(t *testing.T) {
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("dash")
	}
	if v, ok, err := fixture.Float("-inf"); err != nil || !ok || !math.IsInf(v, -1) {
		t.Fatal("-inf")
	}
	if v, ok, err := fixture.Float("nan"); err != nil || !ok || !math.IsNaN(v) {
		t.Fatal("nan")
	}
	l, err := fixture.Floats("1.5,2", ",")
	if err != nil || len(l) != 2 || l[0] != 1.5 {
		t.Fatal("list")
	}
	if l, err := fixture.Floats("-", ","); err != nil || len(l) != 0 {
		t.Fatal("empty list")
	}
}

// Series tests: closed forms only (geometric, Basel, Leibniz); no fixture values.
func seriesGeom[T Float](k uint32) T { return T(math.Pow(0.5, float64(k))) }

func TestSeriesSumSTGeometric(t *testing.T) {
	s, n, err := SeriesSumST(200, 1e-12, seriesGeom[float64])
	if err != nil || math.Abs(s-2) > 1e-9 || n == 0 {
		t.Fatalf("ST geometric: sum=%v terms=%d err=%v", s, n, err)
	}
}

func TestSeriesSumAitkenGeometricExact(t *testing.T) {
	s, _, err := SeriesSumAitken(200, 1e-12, seriesGeom[float64])
	if err != nil || math.Abs(s-2) > 1e-9 {
		t.Fatalf("Aitken geometric: sum=%v err=%v", s, err)
	}
}

func TestSeriesSumAitkenLeibnizPiOverFour(t *testing.T) {
	leib := func(k uint32) float64 { return math.Pow(-1, float64(k)) / float64(2*k+1) }
	s, _, err := SeriesSumAitken(500, 1e-8, leib)
	if err != nil || math.Abs(s-math.Pi/4) > 1e-6 {
		t.Fatalf("Aitken Leibniz: sum=%v err=%v", s, err)
	}
}

func TestSeriesSumInvalidInputsAreErrors(t *testing.T) {
	one := func(uint32) float64 { return 1 }
	nan := func(uint32) float64 { return math.NaN() }
	if _, _, err := SeriesSumST(0, 1e-6, one); err == nil {
		t.Error("ST max_terms 0 should fail")
	}
	if _, _, err := SeriesSumAitken(2, 1e-6, one); err == nil {
		t.Error("Aitken max_terms 2 should fail")
	}
	if _, _, err := SeriesSumST(10, 0, one); err == nil {
		t.Error("rel_tol 0 should fail")
	}
	if _, _, err := SeriesSumST(10, 1e-6, nan); err == nil {
		t.Error("NaN term should fail")
	}
	if _, _, err := SeriesSumST(5, 1e-30, func(uint32) float64 { return 1 }); err == nil {
		t.Error("no convergence within max_terms should fail")
	}
}
