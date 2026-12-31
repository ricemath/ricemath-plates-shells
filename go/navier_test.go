package platesshells

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func navierRows[T Float](t *testing.T) {
	for _, c := range []struct {
		name          string
		rows, errs, x int
	}{{"navier_uniform", 100, 4, 96}, {"navier_patch", 197, 5, 192}, {"navier_point", 197, 5, 192}} {
		r := replay(t, c.name, "-", func(k *kase) ([]T, error) {
			p, err := plateOf[T](k)
			if err != nil {
				return nil, err
			}
			a := func(i int) T { return arg[T](k, i) }
			size := [2]T{a(3), a(4)}
			var v [4]T
			switch c.name {
			case "navier_uniform":
				v, err = NavierUniform(p, size, a(5), [2]T{a(6), a(7)}, uint32(k.args[8]))
			case "navier_patch":
				v, err = NavierPatch(p, size, a(5), [4]T{a(6), a(7), a(8), a(9)}, [2]T{a(10), a(11)}, uint32(k.args[12]))
			case "navier_point":
				v, err = NavierPoint(p, size, a(5), [2]T{a(6), a(7)}, [2]T{a(8), a(9)}, uint32(k.args[10]))
			}
			return v[:], err
		})
		check(t, r.rows == c.rows && r.errorRows == c.errs && r.xRows == c.x, "counts: %+v", r)
	}
}

func TestNavierUniformNavierPatchNavierPointRows(t *testing.T) {
	navierRows[float64](t)
	navierRows[float32](t)
}

func TestNavierUniformSquareSymmetryAndSupportedEdge(t *testing.T) {
	p, err := NewPlate(12., 1., 0.3)
	check(t, err == nil, "plate: %v", err)
	a, ae := NavierUniform(p, [2]float64{1, 1}, 1, [2]float64{0.2, 0.7}, 25)
	b, be := NavierUniform(p, [2]float64{1, 1}, 1, [2]float64{0.7, 0.2}, 25)
	e, ee := NavierUniform(p, [2]float64{1, 1}, 1, [2]float64{0, 0.7}, 25)
	check(t, ae == nil && be == nil && ee == nil && math.Abs(a[0]-b[0]) < 1e-15 && math.Abs(a[1]-b[2]) < 1e-14 && math.Abs(e[0]) < 1e-300 && math.Abs(e[1]) < 1e-300, "symmetry/edge: %v %v %v", a, b, e)
}

func TestNavierPatchWholePlateEqualsUniform(t *testing.T) {
	p, err := NewPlate(12., 1., 0.3)
	check(t, err == nil, "plate: %v", err)
	for _, at := range [][2]float64{{0.4, 2.1}, {1, 1.5}, {0, 0.9}} {
		u, ue := NavierUniform(p, [2]float64{2, 3}, 1, at, 11)
		v, ve := NavierPatch(p, [2]float64{2, 3}, 1, [4]float64{1, 1.5, 2, 3}, at, 11)
		for i, a := range u {
			check(t, ue == nil && ve == nil && math.Abs(a-v[i]) <= 1e-13*math.Abs(a), "whole patch: %v %v", u, v)
		}
	}
}

func navierError(_ [4]float64, err error) error { return err }

func TestNavierUniformNavierPatchNavierPointInputErrorsAndValidationOrder(t *testing.T) {
	p, err := NewPlate(12., 1., 0.3)
	check(t, err == nil, "plate: %v", err)
	size, at, patch := [2]float64{1, 1}, [2]float64{0.2, 0.7}, [4]float64{0.5, 0.5, 1, 1}
	nan := math.NaN()
	bad := [2]float64{nan, nan}
	for _, c := range []struct {
		err  error
		name string
	}{
		{navierError(NavierUniform(p, size, 1, at, 0)), "terms"},
		{navierError(NavierPatch(p, size, 1, patch, at, 0)), "terms"},
		{navierError(NavierPoint(p, size, 1, at, at, 0)), "terms"},
		{navierError(NavierPatch(p, size, 1, [4]float64{0, 0.5, 1, 1}, at, 1)), "patch"},
		{navierError(NavierPoint(p, size, 1, [2]float64{1.1, 0.5}, at, 1)), "load"},
		{navierError(NavierUniform(p, size, 1, [2]float64{0.5, 1.1}, 1)), "at"},
		{navierError(NavierUniform(p, [2]float64{0, 1}, nan, at, 0)), "size"},
		{navierError(NavierPatch(p, size, nan, [4]float64{nan, nan, nan, nan}, at, 0)), "q"},
		{navierError(NavierPoint(p, size, nan, bad, at, 0)), "p"},
		{navierError(NavierPatch(p, size, 1, [4]float64{nan, nan, nan, nan}, bad, 0)), "patch"},
		{navierError(NavierPoint(p, size, 1, [2]float64{math.Inf(1), math.Inf(1)}, bad, 0)), "load"},
		{navierError(NavierUniform(p, size, 1, bad, 0)), "at"},
	} {
		assertInput(t, c.err, c.name)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"circular_uniform": CircularUniform[float64], "annular_uniform": AnnularUniform[float64], "annular_inner_load": AnnularInnerLoad[float64], "circular_point": CircularPoint[float64], "circular_patch": CircularPatch[float64], "cylinder_edge": CylinderEdge[float64],
		"spherical_dome_weight": SphericalDomeWeight[float64], "spherical_dome_snow": SphericalDomeSnow[float64], "conical_roof_weight": ConicalRoofWeight[float64], "levy_simply_supported": LevySimplySupported[float64], "levy_clamped": LevyClamped[float64],
		"sphere_pressure": SpherePressure[float64], "cylinder_pressure": CylinderPressure[float64], "cone_pressure": ConePressure[float64], "ellipsoid_pressure": EllipsoidPressure[float64], "torus_pressure": TorusPressure[float64], "navier_uniform": NavierUniform[float64], "navier_patch": NavierPatch[float64], "navier_point": NavierPoint[float64],
	}
	data := repoFile(t, "src/lib.rs")
	// Generated forms follow their plain function; Go forms have separate tasks.
	generated := map[string]bool{}
	dir := os.DirFS("../src/generated")
	files, err := fs.Glob(dir, "*.rs")
	check(t, err == nil, "generated forms: %v", err)
	for _, name := range files {
		text, err := fs.ReadFile(dir, name)
		check(t, err == nil, "generated form %s: %v", name, err)
		for _, match := range regexp.MustCompile(`(?m)^pub fn (\w+)`).FindAllStringSubmatch(string(text), -1) {
			generated[match[1]] = true
		}
	}
	exports := map[string]bool{}
	ident := regexp.MustCompile(`[A-Za-z_][A-Za-z_0-9]*`)
	for _, m := range regexp.MustCompile(`(?s)pub use\s+[A-Za-z_][A-Za-z_0-9]*::([^;]+);`).FindAllStringSubmatch(string(data), -1) {
		for _, name := range ident.FindAllString(m[1], -1) {
			if !generated[name] && name != "Error" && name != "Float" && name != "Edge" && name != "Plate" && name != "BatchError" && name != "ExactNumber" && name != "Fraction" && name != "batch_kernel" && !strings.HasSuffix(name, "_batch") {
				exports[name] = true
			}
		}
	}
	check(t, len(exports) == 19 && len(ports) == len(exports), "exports=%v ports=%d", exports, len(ports))
	for name := range exports {
		check(t, ports[name] != nil, "missing Go port for %s", name)
	}
}
