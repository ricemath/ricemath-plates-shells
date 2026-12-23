package platesshells

import (
	"errors"
	"fmt"
	"math"
)

// This file is the optional first-order uncertainty layer. The plain functions do not use it.
// Var(output) = sum over i, j of g[i] g[j] u[i] u[j] r[i][j]; r is the identity when none is given.

// Measured is a nominal value with its standard deviation (same unit as the value).
type Measured[T Float] struct{ Value, StdDev T }

// Exact makes a measured input with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// NewMeasured makes a measured input. It gives a *StdDevError when stdDev is negative, infinite or NaN.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &StdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Warning says that the nominal value +/- 2 standard deviations of an input leaves its range,
// or crosses a seam (Input "r/c" for the patch load).
type Warning struct{ Input string }

// String gives the text "near_limit: input".
func (w Warning) String() string { return "near_limit: " + w.Input }

// Result is one output with its standard deviation and full gradient (in input order).
// An unavailable output has NaN in Value and StdDev, and the reason in Err.
// Gradient is nil for the U form; the Propagate form fills it.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String gives "value +/- std_dev" and the warning, or the reason that the output is unavailable.
func (r Result[T]) String() string {
	if r.Err != nil {
		return r.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// StdDevError says that a standard deviation is negative, infinite or NaN; Input may be empty.
type StdDevError struct{ Input string }

// Error names std_dev, and the input when it is known.
func (e *StdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// CorrelationError says that the correlation matrix is not valid.
type CorrelationError struct{ Reason string }

// Error gives the text of the Rust Display.
func (e *CorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError says that first-order uncertainty cannot represent an output.
type UnavailableError struct{ Reason string }

// Error gives the text of the Rust Display.
func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

const missingReason = "no finite uncertainty or gradient in the output type"

// MeasuredPlate holds the measured material inputs of the plate functions.
type MeasuredPlate[T Float] struct {
	E, H, Nu Measured[T]
	Rigidity Result[T]
	Plain    *Plate[T]
}

// NewPlateU is NewPlate with measured e, h and nu.
func NewPlateU[T Float](e, h, nu Measured[T]) (*MeasuredPlate[T], error) {
	out, err := propagate(kPlate, EdgeClamped, []T{e.Value, h.Value, nu.Value},
		[]T{e.StdDev, h.StdDev, nu.StdDev}, nil, false, 1)
	if err != nil {
		return nil, err
	}
	if out[0].Err != nil {
		return nil, out[0].Err
	}
	plain, err := NewPlate(e.Value, h.Value, nu.Value)
	if err != nil {
		return nil, err
	}
	return &MeasuredPlate[T]{E: e, H: h, Nu: nu, Rigidity: out[0], Plain: plain}, nil
}

// NewPlatePropagate gives the rigidity with its full gradient for x = [e, h, nu].
func NewPlatePropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kPlate, EdgeClamped, x, u, corr, true, 1)
}

func plainOf[T Float](k kind, edge Edge, x []T) ([]T, error) {
	if k == kPlate {
		p, err := NewPlate(x[0], x[1], x[2])
		if err != nil {
			return nil, err
		}
		return []T{p.D}, nil
	}
	if k >= kUniform && k <= kInner {
		p, err := NewPlate(x[0], x[1], x[2])
		if err != nil {
			return nil, err
		}
		return plainPlate(k, p, edge, x)
	}
	return plainShell(k, x)
}

func plainPlate[T Float](k kind, p *Plate[T], edge Edge, x []T) ([]T, error) {
	var five [5]T
	var err error
	switch k {
	case kUniform:
		five, err = CircularUniform(p, edge, x[3], x[4], x[5])
	case kPoint:
		five, err = CircularPoint(p, edge, x[3], x[4], x[5])
	case kPatch:
		five, err = CircularPatch(p, edge, x[3], x[4], x[5], x[6])
	case kAnnular:
		five, err = AnnularUniform(p, edge, x[3], x[4], x[5], x[6])
	case kInner:
		five, err = AnnularInnerLoad(p, edge, x[3], x[4], x[5], x[6])
	case kSphere, kCylinder, kCone, kEllipsoid, kTorus, kWeight, kSnow, kRoof, kPlate:
	}
	return five[:], err
}

func plainShell[T Float](k kind, x []T) ([]T, error) {
	var two [2]T
	var err error
	switch k {
	case kSphere:
		two, err = SpherePressure(x[0], x[1])
	case kCylinder:
		two, err = CylinderPressure(x[0], x[1])
	case kCone:
		two, err = ConePressure(x[0], x[1], x[2])
	case kEllipsoid:
		two, err = EllipsoidPressure(x[0], x[1], x[2], x[3])
	case kTorus:
		two, err = TorusPressure(x[0], x[1], x[2], x[3])
	case kWeight:
		two, err = SphericalDomeWeight(x[0], x[1], x[2])
	case kSnow:
		two, err = SphericalDomeSnow(x[0], x[1], x[2])
	case kRoof:
		two, err = ConicalRoofWeight(x[0], x[1], x[2])
	case kUniform, kPoint, kPatch, kAnnular, kInner, kPlate:
	}
	return two[:], err
}

func checkCorrelation(r [][]float64) error {
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	for i, row := range r {
		for j, v := range row {
			if math.IsNaN(v) || math.IsInf(v, 0) || math.Abs(v-r[j][i]) > 0 {
				return bad("is not finite and symmetric")
			}
			if i == j && math.Abs(v-1) > 0 {
				return bad("has a diagonal other than 1")
			}
			if math.Abs(v) > 1 {
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// correlation checks r (identity when nil): finite, symmetric, unit diagonal, positive semidefinite.
func correlation[T Float](n int, in [][]T) ([][]float64, error) {
	bad := func(reason string) error { return &CorrelationError{Reason: reason} }
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		if in == nil {
			r[i][i] = 1
		}
	}
	if in != nil {
		if len(in) != n {
			return nil, bad("has invalid dimensions")
		}
		for i, row := range in {
			if len(row) != n {
				return nil, bad("has invalid dimensions")
			}
			for j, v := range row {
				r[i][j] = float64(v)
			}
		}
	}
	if err := checkCorrelation(r); err != nil {
		return nil, err
	}
	// Unpivoted LDL^T also accepts singular PSD matrices. A zero pivot needs a zero residual column.
	const tol = 64 * 0x1p-52
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	d := make([]float64, n)
	for j := 0; j < n; j++ {
		pivot := 1.0
		for k := 0; k < j; k++ {
			pivot -= l[j][k] * l[j][k] * d[k]
		}
		if pivot < -tol {
			return nil, bad("is not positive semidefinite")
		}
		pivot = math.Max(pivot, 0)
		d[j] = pivot
		for i := j + 1; i < n; i++ {
			residual := r[j][i]
			for k := 0; k < j; k++ {
				residual -= l[i][k] * l[j][k] * d[k]
			}
			if pivot == 0 && math.Abs(residual) > tol {
				return nil, bad("is not positive semidefinite")
			}
			if pivot > 0 {
				l[i][j] = residual / pivot
			}
		}
	}
	return r, nil
}

func deviation(g, u []float64, r [][]float64) float64 {
	scale := 0.0
	for i := range g {
		if u[i] != 0 {
			scale = math.Max(scale, math.Abs(g[i]*u[i]))
		}
	}
	if scale == 0 {
		return 0
	}
	sum := 0.0
	for i := range g {
		for j := range g {
			if u[i] > 0 && u[j] > 0 {
				sum += (g[i] * u[i] / scale) * (g[j] * u[j] / scale) * r[i][j]
			}
		}
	}
	return scale * math.Sqrt(math.Max(sum, 0))
}

func near(x dual, u []float64, r [][]float64) bool {
	s := deviation(x.g[:len(u)], u, r)
	return s > 0 && math.Abs(x.v) <= 2*s
}

type derivative struct {
	g  []float64
	s  float64
	ok bool
}

func corner(k kind, edge Edge, x *[7]dual, u []float64, r [][]float64, crossing bool) [5]derivative {
	n := len(u)
	y := evaluate(k, edge, x, 0)
	var left, right, atLeft, atRight [5]dual
	if crossing {
		left, right = evaluate(k, edge, x, 2), evaluate(k, edge, x, 1)
		at := *x
		at[6] = at[5]
		atLeft, atRight = evaluate(k, edge, &at, 2), evaluate(k, edge, &at, 1)
	}
	var out [5]derivative
	for i := range out {
		g := append([]float64(nil), y[i].g[:n]...)
		s := deviation(g, u, r)
		if crossing {
			gl, gr := left[i].g[:n], right[i].g[:n]
			sl, sr := deviation(gl, u, r), deviation(gr, u, r)
			if sl >= sr {
				g, s = append([]float64(nil), gl...), sl
			} else {
				g, s = append([]float64(nil), gr...), sr
			}
			// The step compares the side values at the switching surface, never extrapolated nominal values.
			step := math.Abs(atLeft[i].v - atRight[i].v)
			if step > 0.01*s {
				continue
			}
			if s > 0 {
				factor := (s + step) / s
				for j := range g {
					g[j] *= factor
				}
				s += step
			}
		}
		out[i] = derivative{g: g, s: s, ok: true}
	}
	return out
}

func unavailable[T Float](reason string) Result[T] {
	nan := T(math.NaN())
	return Result[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}
}

func finish[T Float](d derivative, nominal T, warning *Warning, u []float64, full bool) (Result[T], bool) {
	bad := false
	for j, g := range d.g {
		if (math.IsNaN(g) || math.IsInf(g, 0)) && (full || u[j] > 0) {
			bad = true
		}
	}
	std := T(d.s)
	bad = bad || !isFinite(std)
	if full {
		for _, g := range d.g {
			bad = bad || !isFinite(T(g))
		}
	}
	if bad {
		return Result[T]{}, false
	}
	res := Result[T]{Value: nominal, StdDev: std, Warning: warning}
	if full {
		res.Gradient = make([]T, len(d.g))
		for j, g := range d.g {
			res.Gradient[j] = T(g)
		}
	}
	return res, true
}

func checkStds[T Float](names []string, values, stds []T) error {
	n := len(names)
	if len(values) != n {
		return &InvalidInputError{Name: "values", Reason: fmt.Sprintf("must have %d entries", n)}
	}
	if len(stds) != n {
		return &InvalidInputError{Name: "std_devs", Reason: fmt.Sprintf("must have %d entries", n)}
	}
	for i, s := range stds {
		if !isFinite(s) || s < 0 {
			return &StdDevError{Input: names[i]}
		}
	}
	return nil
}

func setup[T Float](k kind, values, stds []T, r [][]float64) ([]float64, [7]dual, *Warning, bool) {
	n := len(k.names())
	u := make([]float64, n)
	var x [7]dual
	for i := range x {
		v := 0.0
		if i < n {
			v = float64(values[i])
			u[i] = float64(stds[i])
		}
		x[i] = variable(v, i)
	}
	var warning *Warning
	for _, l := range k.limits(&x) {
		if near(l.d, u, r) && warning == nil {
			warning = &Warning{Input: l.name}
		}
	}
	seam, has := k.seam(&x)
	crossing := has && near(seam, u, r)
	if crossing {
		warning = &Warning{Input: "r/c"}
	}
	return u, x, warning, crossing
}

func propagate[T Float](k kind, edge Edge, values, stds []T, matrix [][]T, full bool, outputs int) ([]Result[T], error) {
	names := k.names()
	n := len(names)
	if err := checkStds(names, values, stds); err != nil {
		return nil, err
	}
	r, err := correlation(n, matrix)
	if err != nil {
		return nil, err
	}
	nominal, err := plainOf(k, edge, values)
	if err != nil {
		return nil, err
	}
	allZero := true
	for _, s := range stds {
		allZero = allZero && s == 0
	}
	out := make([]Result[T], outputs)
	if !full && allZero {
		for i := range out {
			out[i] = Result[T]{Value: nominal[i]}
		}
		return out, nil
	}
	u, x, warning, crossing := setup(k, values, stds, r)
	derivatives := corner(k, edge, &x, u, r, crossing)
	failed := 0
	for i := range out {
		d := derivatives[i]
		if !d.ok {
			out[i] = unavailable[T]("r/c seam has an output jump")
			failed++
			continue
		}
		res, ok := finish(d, nominal[i], warning, u, full)
		if !ok {
			out[i] = unavailable[T](missingReason)
			failed++
			continue
		}
		out[i] = res
	}
	if failed == outputs {
		return nil, &UnavailableError{Reason: missingReason}
	}
	return out, nil
}

// IsUnavailable reports whether err is an UnavailableError.
func IsUnavailable(err error) bool {
	var u *UnavailableError
	return errors.As(err, &u)
}

func flat[T Float](plate *MeasuredPlate[T], m ...Measured[T]) (x, u []T) {
	for _, p := range []Measured[T]{plate.E, plate.H, plate.Nu} {
		x, u = append(x, p.Value), append(u, p.StdDev)
	}
	for _, v := range m {
		x, u = append(x, v.Value), append(u, v.StdDev)
	}
	return x, u
}

func plain2[T Float](k kind, m ...Measured[T]) ([2]Result[T], error) {
	x := make([]T, len(m))
	u := make([]T, len(m))
	for i, v := range m {
		x[i], u[i] = v.Value, v.StdDev
	}
	out, err := propagate(k, EdgeClamped, x, u, nil, false, 2)
	if err != nil {
		return [2]Result[T]{}, err
	}
	return [2]Result[T]{out[0], out[1]}, nil
}

func plate5[T Float](k kind, plate *MeasuredPlate[T], edge Edge, m ...Measured[T]) ([5]Result[T], error) {
	x, u := flat(plate, m...)
	out, err := propagate(k, edge, x, u, nil, false, 5)
	if err != nil {
		return [5]Result[T]{}, err
	}
	return [5]Result[T]{out[0], out[1], out[2], out[3], out[4]}, nil
}

// CircularUniformU is CircularUniform with measured inputs; the order is that of the plain call.
func CircularUniformU[T Float](plate *MeasuredPlate[T], edge Edge, a, q, r Measured[T]) ([5]Result[T], error) {
	return plate5(kUniform, plate, edge, a, q, r)
}

// CircularPointU is CircularPoint with measured inputs.
func CircularPointU[T Float](plate *MeasuredPlate[T], edge Edge, a, p, r Measured[T]) ([5]Result[T], error) {
	return plate5(kPoint, plate, edge, a, p, r)
}

// CircularPatchU is CircularPatch with measured inputs.
func CircularPatchU[T Float](plate *MeasuredPlate[T], edge Edge, a, q, c, r Measured[T]) ([5]Result[T], error) {
	return plate5(kPatch, plate, edge, a, q, c, r)
}

// AnnularUniformU is AnnularUniform with measured inputs.
func AnnularUniformU[T Float](plate *MeasuredPlate[T], edge Edge, a, b, q, r Measured[T]) ([5]Result[T], error) {
	return plate5(kAnnular, plate, edge, a, b, q, r)
}

// AnnularInnerLoadU is AnnularInnerLoad with measured inputs.
func AnnularInnerLoadU[T Float](plate *MeasuredPlate[T], edge Edge, a, b, p, r Measured[T]) ([5]Result[T], error) {
	return plate5(kInner, plate, edge, a, b, p, r)
}

// SpherePressureU is SpherePressure with measured inputs.
func SpherePressureU[T Float](p, radius Measured[T]) ([2]Result[T], error) {
	return plain2(kSphere, p, radius)
}

// CylinderPressureU is CylinderPressure with measured inputs.
func CylinderPressureU[T Float](p, radius Measured[T]) ([2]Result[T], error) {
	return plain2(kCylinder, p, radius)
}

// ConePressureU is ConePressure with measured inputs.
func ConePressureU[T Float](p, alpha, r0 Measured[T]) ([2]Result[T], error) {
	return plain2(kCone, p, alpha, r0)
}

// EllipsoidPressureU is EllipsoidPressure with measured inputs.
func EllipsoidPressureU[T Float](p, a, b, phi Measured[T]) ([2]Result[T], error) {
	return plain2(kEllipsoid, p, a, b, phi)
}

// TorusPressureU is TorusPressure with measured inputs.
func TorusPressureU[T Float](p, a, r0, phi Measured[T]) ([2]Result[T], error) {
	return plain2(kTorus, p, a, r0, phi)
}

// SphericalDomeWeightU is SphericalDomeWeight with measured inputs.
func SphericalDomeWeightU[T Float](g, radius, phi Measured[T]) ([2]Result[T], error) {
	return plain2(kWeight, g, radius, phi)
}

// SphericalDomeSnowU is SphericalDomeSnow with measured inputs.
func SphericalDomeSnowU[T Float](s, radius, phi Measured[T]) ([2]Result[T], error) {
	return plain2(kSnow, s, radius, phi)
}

// ConicalRoofWeightU is ConicalRoofWeight with measured inputs.
func ConicalRoofWeightU[T Float](g, alpha, s Measured[T]) ([2]Result[T], error) {
	return plain2(kRoof, g, alpha, s)
}

// The Propagate forms take x (values), u (standard deviations) and an optional correlation matrix
// (nil is the identity), all in the order of the plain call; for the plate functions x starts with e, h, nu.
// Each result has the full gradient, also for exact inputs.

// CircularUniformPropagate is the slice form of CircularUniformU; x = [e, h, nu, a, q, r].
func CircularUniformPropagate[T Float](edge Edge, x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kUniform, edge, x, u, corr, true, 5)
}

// CircularPointPropagate is the slice form of CircularPointU; x = [e, h, nu, a, p, r].
func CircularPointPropagate[T Float](edge Edge, x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kPoint, edge, x, u, corr, true, 5)
}

// CircularPatchPropagate is the slice form of CircularPatchU; x = [e, h, nu, a, q, c, r].
func CircularPatchPropagate[T Float](edge Edge, x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kPatch, edge, x, u, corr, true, 5)
}

// AnnularUniformPropagate is the slice form of AnnularUniformU; x = [e, h, nu, a, b, q, r].
func AnnularUniformPropagate[T Float](edge Edge, x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kAnnular, edge, x, u, corr, true, 5)
}

// AnnularInnerLoadPropagate is the slice form of AnnularInnerLoadU; x = [e, h, nu, a, b, p, r].
func AnnularInnerLoadPropagate[T Float](edge Edge, x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kInner, edge, x, u, corr, true, 5)
}

// SpherePressurePropagate is the slice form of SpherePressureU; x = [p, radius].
func SpherePressurePropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kSphere, EdgeClamped, x, u, corr, true, 2)
}

// CylinderPressurePropagate is the slice form of CylinderPressureU; x = [p, radius].
func CylinderPressurePropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kCylinder, EdgeClamped, x, u, corr, true, 2)
}

// ConePressurePropagate is the slice form of ConePressureU; x = [p, alpha, r0].
func ConePressurePropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kCone, EdgeClamped, x, u, corr, true, 2)
}

// EllipsoidPressurePropagate is the slice form of EllipsoidPressureU; x = [p, a, b, phi].
func EllipsoidPressurePropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kEllipsoid, EdgeClamped, x, u, corr, true, 2)
}

// TorusPressurePropagate is the slice form of TorusPressureU; x = [p, a, r0, phi].
func TorusPressurePropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kTorus, EdgeClamped, x, u, corr, true, 2)
}

// SphericalDomeWeightPropagate is the slice form of SphericalDomeWeightU; x = [g, radius, phi].
func SphericalDomeWeightPropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kWeight, EdgeClamped, x, u, corr, true, 2)
}

// SphericalDomeSnowPropagate is the slice form of SphericalDomeSnowU; x = [s, radius, phi].
func SphericalDomeSnowPropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kSnow, EdgeClamped, x, u, corr, true, 2)
}

// ConicalRoofWeightPropagate is the slice form of ConicalRoofWeightU; x = [g, alpha, s].
func ConicalRoofWeightPropagate[T Float](x, u []T, corr [][]T) ([]Result[T], error) {
	return propagate(kRoof, EdgeClamped, x, u, corr, true, 2)
}
