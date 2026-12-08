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

	"github.com/ricemath/ricemath-plates-shells-rust/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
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
		tab, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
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
	tab, err := fixture.Read("../tests/fixtures/cases.tsv")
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
