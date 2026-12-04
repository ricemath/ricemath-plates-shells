package platesshells

import (
	"errors"
	"fmt"
	"math"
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
}

func num(s string) float64 {
	if v, ok, err := fixture.Float(s); err == nil && ok {
		return v
	}
	return math.NaN()
}

func arg[T Float](c *kase, i int) T {
	if i >= len(c.args) {
		return T(math.NaN())
	}
	return T(c.args[i])
}

func plateOf[T Float](c *kase) (*Plate[T], error) {
	return NewPlate(arg[T](c, 0), arg[T](c, 1), arg[T](c, 2))
}

func edgeOf(c *kase) Edge {
	return map[bool]Edge{true: EdgeSimplySupported, false: EdgeClamped}[c.method == "ss"]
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
	} else if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	t.Logf("%s %s: rows %d error rows %d x rows %d worst %.3f", function, method, r.rows, r.errorRows, r.xRows, r.worst)
	return r
}

func replayRows[T Float](function, method string, f func(*kase) ([]T, error)) (r report, failures []string, err error) {
	name := map[bool]string{false: "cases.tsv", true: "cases_f32.tsv"}[is32[T]()]
	tab, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		return r, nil, err
	}
	eps := float64(epsilon[T]())
	for _, fields := range tab.Rows {
		args, parseErr := fixture.Floats(fields[3], ",")
		idx, indexErr := strconv.Atoi(fields[4])
		if parseErr != nil || indexErr != nil {
			return r, failures, fmt.Errorf("%s: bad row %v", name, fields)
		}
		c := &kase{fields[0], fields[1], fields[2], fields[5], args, idx, num(fields[6]), num(fields[7]), num(fields[8]), num(fields[9])}
		if c.function != function || c.method != method {
			continue
		}
		r.rows++
		at := fmt.Sprintf("%s %s %s %s index=%d", name, function, method, c.label, c.index)
		fail := func(format string, v ...any) { failures = append(failures, at+": "+fmt.Sprintf(format, v...)) }
		got, err := f(c)
		if c.errName != "-" {
			r.errorRows++
			if !errorMatches(c.errName, err) {
				fail("expected %s, got %v %v", c.errName, got, err)
			}
			continue
		}
		if err != nil || c.index >= len(got) {
			fail("expected %e, got error %v", c.o, err)
			continue
		}
		y := float64(got[c.index])
		bound := c.k * eps * c.scale
		r.worst = math.Max(r.worst, math.Abs(y-c.o)/(eps*c.scale))
		if math.Abs(y-c.o) > bound || math.IsNaN(y) {
			fail("route O: got %e, oracle %e, bound %e", y, c.o, bound)
		}
		if !math.IsNaN(c.x) {
			r.xRows++
			if math.Abs(y-c.x) > bound+math.Abs(c.x-c.o) {
				fail("route X: got %e, x %e", y, c.x)
			}
		}
	}
	if r.rows == 0 {
		err = fmt.Errorf("%s: no rows of %s %s", name, function, method)
	}
	return r, failures, err
}

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, delta := range []float64{1e-6, math.Ldexp(1, -40)} {
		_, failures, err := replayRows("circular_uniform", "ss", func(c *kase) ([]float64, error) {
			v, err := uniformRow[float64](c)
			for i := range v {
				v[i] *= 1 + delta
			}
			return v, err
		})
		check(t, err == nil && len(failures) > 0, "replay accepted wrong values: %v", err)
		t.Logf("perturbation %g rejected with %d failed checks", delta, len(failures))
	}
}

func check(t *testing.T, ok bool, format string, args ...any) {
	t.Helper()
	if !ok {
		t.Fatalf(format, args...)
	}
}
