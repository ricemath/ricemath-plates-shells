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

// Reference values (closed forms, read: none; the identities are standard), the same as
// tests/convergence.rs: geometric sum 1/(1-r); Basel sum pi^2/6 (Euler 1734); Leibniz sum pi/4.

func geometricTerm[T Float](r T) func(uint32) T {
	t := T(1)
	return func(uint32) T {
		v := t
		t *= r
		return v
	}
}

func baselTerm[T Float](k uint32) T {
	j := T(k) + 1
	return 1 / (j * j)
}

func leibnizTerm[T Float](k uint32) T {
	d := 2*T(k) + 1
	if k%2 == 0 {
		return 1 / d
	}
	return -1 / d
}

func convergenceClose[T Float](got, want, tol T) bool {
	return abs(got-want) <= tol
}

func TestSeriesSumSTGeometricMatchesClosedForm(t *testing.T) {
	s, n, err := SeriesSumST[float64](500, 1e-12, geometricTerm(0.5))
	if err != nil {
		t.Fatal(err)
	}
	if !convergenceClose(s, 2, 1e-11) || n >= 60 {
		t.Fatalf("sum %v terms %d", s, n)
	}
}

func TestSeriesSumSTBaselErrorIsBelowTailBound(t *testing.T) {
	s, n, err := SeriesSumST[float64](2_000_000, 1e-6, baselTerm[float64])
	if err != nil {
		t.Fatal(err)
	}
	exact := math.Pi * math.Pi / 6
	if e := math.Abs(s - exact); e >= 1/float64(n) {
		t.Fatalf("err %v terms %d", e, n)
	}
}

func TestSeriesSumSTLeibnizErrorIsBelowFirstOmittedTerm(t *testing.T) {
	s, n, err := SeriesSumST[float64](10_000, 1e-3, leibnizTerm[float64])
	if err != nil {
		t.Fatal(err)
	}
	if e := math.Abs(s - math.Pi/4); e > 1/(2*float64(n)+1) {
		t.Fatalf("err %v terms %d", e, n)
	}
}

func TestSeriesSumSTZeroTermsStopAtOnce(t *testing.T) {
	s, n, err := SeriesSumST[float64](5, 1e-9, func(uint32) float64 { return 0 })
	if err != nil {
		t.Fatal(err)
	}
	if s != 0 || n != 1 {
		t.Fatalf("got %v %d", s, n)
	}
}

func TestSeriesSumAitkenGeometricIsExactAfterFourTerms(t *testing.T) {
	s, n, err := SeriesSumAitken[float64](100, 1e-12, geometricTerm(0.5))
	if err != nil {
		t.Fatal(err)
	}
	if !convergenceClose(s, 2, 1e-11) || n != 4 {
		t.Fatalf("sum %v terms %d", s, n)
	}
}

func TestSeriesSumAitkenLeibnizMatchesPiOverFour(t *testing.T) {
	s, _, err := SeriesSumAitken[float64](10_000, 1e-9, leibnizTerm[float64])
	if err != nil {
		t.Fatal(err)
	}
	if e := math.Abs(s - math.Pi/4); e >= 1e-9 {
		t.Fatalf("err %v", e)
	}
}

func TestSeriesSumAitkenFloat32Geometric(t *testing.T) {
	s, _, err := SeriesSumAitken[float32](100, 1e-5, geometricTerm[float32](0.5))
	if err != nil {
		t.Fatal(err)
	}
	if !convergenceClose(s, 2, 1e-4) {
		t.Fatalf("sum %v", s)
	}
}

func TestSeriesSumInvalidInputsGiveErrors(t *testing.T) {
	cases := []struct {
		name string
		err  error
	}{
		{"zero rel_tol", errOf2(SeriesSumST[float64](10, 0, baselTerm[float64]))},
		{"NaN rel_tol", errOf2(SeriesSumST[float64](10, math.NaN(), baselTerm[float64]))},
		{"negative rel_tol", errOf2(SeriesSumST[float64](10, -1e-6, baselTerm[float64]))},
		{"zero max_terms", errOf2(SeriesSumST[float64](0, 1e-6, baselTerm[float64]))},
		{"Aitken with 2 terms", errOf2(SeriesSumAitken[float64](2, 1e-6, baselTerm[float64]))},
		{"Aitken infinite rel_tol", errOf2(SeriesSumAitken[float64](10, math.Inf(1), baselTerm[float64]))},
	}
	for _, c := range cases {
		var input *InvalidInputError
		if !errors.As(c.err, &input) || !errors.Is(c.err, ErrInvalidInput) {
			t.Errorf("%s: got %v", c.name, c.err)
		}
	}
}

func TestSeriesSumNonFiniteTermIsAnError(t *testing.T) {
	_, _, err := SeriesSumST[float64](10, 1e-6, func(k uint32) float64 {
		if k == 3 {
			return math.NaN()
		}
		return 1
	})
	if !errors.Is(err, ErrInvalidInput) {
		t.Errorf("ST: got %v", err)
	}
	_, _, err = SeriesSumAitken[float64](10, 1e-6, func(uint32) float64 { return math.Inf(1) })
	if !errors.Is(err, ErrInvalidInput) {
		t.Errorf("Aitken: got %v", err)
	}
}

func TestSeriesSumNoConvergenceWithinMaxTermsIsAnError(t *testing.T) {
	// Terms (-2)^k: the partial sums oscillate and grow, so the small-term rule never holds.
	if _, _, err := SeriesSumST[float64](500, 1e-3, geometricTerm(-2.0)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("ST growing: got %v", err)
	}
	// The harmonic series diverges slowly; the Aitken values do not settle within 1000 terms.
	harmonic := func(k uint32) float64 { return 1 / (float64(k) + 1) }
	if _, _, err := SeriesSumAitken[float64](1000, 1e-12, harmonic); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("Aitken harmonic: got %v", err)
	}
}

func TestSeriesSumSTIsNotADivergenceTest(t *testing.T) {
	// The small-term rule stops on the harmonic series; the caller must check convergence.
	harmonic := func(k uint32) float64 { return 1 / (float64(k) + 1) }
	s, n, err := SeriesSumST[float64](1000, 1e-3, harmonic)
	if err != nil {
		t.Fatal(err)
	}
	if s <= 4 || n >= 1000 {
		t.Fatalf("sum %v terms %d", s, n)
	}
}

// errOf2 keeps the error of a three-value call, for the table of invalid inputs.
func errOf2[T Float](_ T, _ uint32, err error) error { return err }
