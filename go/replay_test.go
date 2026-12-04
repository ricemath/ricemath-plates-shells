package platesshells

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-plates-shells-rust/go/internal/fixture"
)

// kase is one fixture row, as Case of tests/common/mod.rs.
type kase struct {
	function, method, label, errName string
	args                             []float64
	index                            int
	o, scale, k, x                   float64
	hasX                             bool
}

func num(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		return math.NaN()
	}
	return v
}

func arg[T Float](c *kase, i int) T {
	if i < len(c.args) {
		return T(c.args[i])
	}
	return T(math.NaN())
}

func plateOf[T Float](c *kase) (*Plate[T], error) {
	return NewPlate(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
}

func edgeOf(c *kase) Edge {
	if c.method == "ss" {
		return EdgeSimplySupported
	}
	return EdgeClamped
}

func readCases[T Float]() (string, []kase, error) {
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	tab, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
	if err != nil {
		return name, nil, err
	}
	var cases []kase
	for _, f := range tab.Rows {
		args, err := fixture.Floats(f[3], ",")
		idx, err2 := strconv.Atoi(f[4])
		if err != nil || err2 != nil {
			return name, nil, fmt.Errorf("%s: bad row %v", name, f)
		}
		cases = append(cases, kase{
			function: f[0], method: f[1], label: f[2], args: args, index: idx, errName: f[5],
			o: num(f[6]), scale: num(f[7]), k: num(f[8]), x: num(f[9]), hasX: f[9] != "-",
		})
	}
	return name, cases, nil
}

// report is what a replay did, as Report of tests/common/mod.rs.
type report struct {
	rows, errorRows, xRows int
	worst                  float64
}

func errorMatches(want string, got error) bool {
	name, ok := strings.CutPrefix(want, "InvalidInput:")
	var e *InvalidInputError
	return ok && errors.As(got, &e) && e.Name == name
}

// replay runs f over all rows of function and method. Error rows need that error and input
// name. Route O: |y - o| <= k eps scale. Route X: |y - x| <= k eps scale + |x - o|.
func replay[T Float](t *testing.T, function, method string, f func(*kase) ([]T, error)) report {
	t.Helper()
	r, failures, err := replayRows(function, method, f)
	if err != nil {
		t.Fatal(err)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: rows %d error rows %d x rows %d worst %.3f", function, method, r.rows, r.errorRows, r.xRows, r.worst)
	return r
}

func replayRows[T Float](function, method string, f func(*kase) ([]T, error)) (r report, failures []string, err error) {
	name, cases, err := readCases[T]()
	if err != nil {
		return r, nil, err
	}
	eps := float64(epsilon[T]())
	for i := range cases {
		c := &cases[i]
		if c.function != function || c.method != method {
			continue
		}
		r.rows++
		at := fmt.Sprintf("%s %s %s %s index=%d", name, function, method, c.label, c.index)
		got, err := f(c)
		if c.errName != "-" {
			r.errorRows++
			if !errorMatches(c.errName, err) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v %v", at, c.errName, got, err))
			}
			continue
		}
		if err != nil || c.index >= len(got) {
			failures = append(failures, fmt.Sprintf("%s: expected %e, got error %v", at, c.o, err))
			continue
		}
		y := float64(got[c.index])
		bound := c.k * eps * c.scale
		r.worst = math.Max(r.worst, math.Abs(y-c.o)/(eps*c.scale))
		if math.Abs(y-c.o) > bound || math.IsNaN(y) {
			failures = append(failures, fmt.Sprintf("%s: route O: got %e, oracle %e, bound %e", at, y, c.o, bound))
		}
		if c.hasX {
			r.xRows++
			if math.Abs(y-c.x) > bound+math.Abs(c.x-c.o) {
				failures = append(failures, fmt.Sprintf("%s: route X: got %e, x %e", at, y, c.x))
			}
		}
	}
	if r.rows == 0 {
		return r, nil, fmt.Errorf("%s: no rows of %s %s", name, function, method)
	}
	return r, failures, nil
}

func TestFloatHelpers(t *testing.T) {
	if !is32[float32]() || is32[float64]() || epsilon[float32]() != 1.1920929e-07 || epsilon[float64]() != 2.220446049250313e-16 {
		t.Fatal("is32 or epsilon")
	}
	nan := math.NaN()
	if fmin(nan, 1.0) != 1 || fmax(1.0, nan) == 1 || fmin(1.0, 2.0) != 1 || fmax(1.0, 2.0) != 2 {
		t.Fatal("fmin or fmax rule")
	}
	if isFinite(math.Inf(1)) || !isNaN(nan) || abs(-2.0) != 2 || sqrt(4.0) != 2 || exp(0.0) != 1 || ln(1.0) != 0 {
		t.Fatal("wrappers")
	}
	floatHelpers2(t)
}

func floatHelpers2(t *testing.T) {
	if hypot(3.0, 4.0) != 5 || sin(0.0) != 0 || cos(0.0) != 1 || ln1p(0.0) != 0 || expm1(0.0) != 0 || lnRatio(1.0, 1.0) != 0 {
		t.Fatal("wrappers 2")
	}
	if fromF64[float32](0.1) != float32(0.1) || checkRange("r", 0.5, 0.0, 1.0) != nil || checkFinite("q", 1.0) != nil {
		t.Fatal("conversion or checks")
	}
}

func TestReplayRejectsWrongValues(t *testing.T) {
	_, failures, err := replayRows("circular_uniform", "ss", func(c *kase) ([]float64, error) {
		p, err := plateOf[float64](c)
		if err != nil {
			return nil, err
		}
		v, err := CircularUniform(p, edgeOf(c), arg[float64](c, 3), arg[float64](c, 4), arg[float64](c, 5))
		for i := range v {
			v[i] *= 1 + 1e-6
		}
		return v[:], err
	})
	if err != nil || len(failures) == 0 {
		t.Fatalf("replay accepted wrong values: %v", err)
	}
}
