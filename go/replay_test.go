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
		got, callErr := f(c)
		if c.errName != "-" {
			r.errorRows++
			if !errorMatches(c.errName, callErr) {
				fail("expected %s, got %v %v", c.errName, got, callErr)
			}
			continue
		}
		if callErr != nil || c.index >= len(got) {
			fail("expected %e, got error %v", c.o, callErr)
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

// bindingRow dispatches the replay matrix through the public Go API.
func bindingRow[T Float](c *kase) ([]T, error) {
	switch c.function {
	case "circular_uniform":
		return uniformRow[T](c)
	case "circular_point":
		return circularPointRow[T](c)
	case "circular_patch":
		return circularPatchRow[T](c)
	case "annular_uniform":
		return annularUniformRow[T](c)
	case "annular_inner_load":
		return annularInnerLoadRow[T](c)
	case "cylinder_edge":
		return cylinderEdgeRow[T](c)
	}
	a := func(i int) T { return arg[T](c, i) }
	var membrane [2]T
	var err error
	switch c.function {
	case "sphere_pressure":
		membrane, err = SpherePressure(a(0), a(1))
	case "cylinder_pressure":
		membrane, err = CylinderPressure(a(0), a(1))
	case "cone_pressure":
		membrane, err = ConePressure(a(0), a(1), a(2))
	case "ellipsoid_pressure":
		membrane, err = EllipsoidPressure(a(0), a(1), a(2), a(3))
	case "torus_pressure":
		membrane, err = TorusPressure(a(0), a(1), a(2), a(3))
	case "spherical_dome_weight":
		membrane, err = SphericalDomeWeight(a(0), a(1), a(2))
	case "spherical_dome_snow":
		membrane, err = SphericalDomeSnow(a(0), a(1), a(2))
	case "conical_roof_weight":
		membrane, err = ConicalRoofWeight(a(0), a(1), a(2))
	default:
		return bindingPlateRow[T](c)
	}
	return membrane[:], err
}

func bindingPlateRow[T Float](c *kase) ([]T, error) {
	p, err := plateOf[T](c)
	if err != nil {
		return nil, err
	}
	a := func(i int) T { return arg[T](c, i) }
	size := [2]T{a(3), a(4)}
	var v [4]T
	switch c.function {
	case "navier_uniform":
		v, err = NavierUniform(p, size, a(5), [2]T{a(6), a(7)}, uint32(c.args[8]))
	case "navier_patch":
		v, err = NavierPatch(p, size, a(5), [4]T{a(6), a(7), a(8), a(9)}, [2]T{a(10), a(11)}, uint32(c.args[12]))
	case "navier_point":
		v, err = NavierPoint(p, size, a(5), [2]T{a(6), a(7)}, [2]T{a(8), a(9)}, uint32(c.args[10]))
	case "levy_simply_supported":
		v, err = LevySimplySupported(p, size, a(5), [2]T{a(6), a(7)}, uint32(c.args[8]))
	case "levy_clamped":
		v, err = LevyClamped(p, size, a(5), [2]T{a(6), a(7)}, uint32(c.args[8]))
	default:
		return nil, fmt.Errorf("unmapped replay function %q", c.function)
	}
	return v[:], err
}

func bindingReplayCoverage[T Float](t *testing.T) {
	t.Helper()
	// This contract is independent of the fixture contents and dispatch switches.
	functions := []string{
		"circular_uniform", "circular_point", "circular_patch",
		"annular_uniform", "annular_inner_load", "cylinder_edge",
		"sphere_pressure", "cylinder_pressure", "cone_pressure",
		"ellipsoid_pressure", "torus_pressure", "spherical_dome_weight",
		"spherical_dome_snow", "conical_roof_weight", "navier_uniform",
		"navier_patch", "navier_point", "levy_simply_supported", "levy_clamped",
	}
	for _, function := range functions {
		t.Run(function, func(t *testing.T) {
			methods := []string{"-"}
			if strings.HasPrefix(function, "circular_") || strings.HasPrefix(function, "annular_") {
				methods = []string{"ss", "clamped"}
			}
			for _, method := range methods {
				r := replay(t, function, method, bindingRow[T])
				check(t, r.rows > r.errorRows && r.errorRows > 0,
					"%s %s needs success and error rows: %+v", function, method, r)
			}
		})
	}
}

func TestBindingReplayCoverage(t *testing.T) {
	// Given all 19 functions, when both fixtures replay, then each precision has checked rows.
	t.Run("f64", bindingReplayCoverage[float64])
	t.Run("f32", bindingReplayCoverage[float32])
}
