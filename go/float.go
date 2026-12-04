package platesshells

import "math"

// Wrappers of the Rust Float trait. Exact or correctly rounded as libm, also for float32:
// abs, sqrt (a float64 root rounded to float32 is the correctly rounded root), fmin, fmax,
// isFinite, isNaN. Other algorithms than libm (for float32 they are computed in float64 and
// rounded once): ln, ln1p, hypot, exp, expm1, sin, cos. Results agree with the Rust within
// the fixture tolerances.

func is32[T Float]() bool {
	v := float64(1<<24 + 1)
	return float64(T(v)) != v
}

func epsilon[T Float]() T {
	if is32[T]() {
		return T(math.Ldexp(1, -23))
	}
	return T(math.Ldexp(1, -52))
}

func fromF64[T Float](v float64) T { return T(v) }

// fmin is a < b ? a : b, as src/float.rs (NaN gives b).
func fmin[T Float](a, b T) T {
	if a < b {
		return a
	}
	return b
}

// fmax is a > b ? a : b, as src/float.rs (NaN gives b).
func fmax[T Float](a, b T) T {
	if a > b {
		return a
	}
	return b
}

func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }

func abs[T Float](x T) T      { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T     { return T(math.Sqrt(float64(x))) }
func ln[T Float](x T) T       { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T     { return T(math.Log1p(float64(x))) }
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T      { return T(math.Exp(float64(x))) }
func expm1[T Float](x T) T    { return T(math.Expm1(float64(x))) }
func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }

// lnRatio is ln(x / y) for x, y > 0: ln1p((x - y) / y) when y / 2 <= x <= 2 y, else ln(x / y).
func lnRatio[T Float](x, y T) T {
	if y/2 <= x && x <= 2*y {
		return ln1p((x - y) / y)
	}
	return ln(x / y)
}

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite"}
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func checkRange[T Float](name string, v, lo, hi T) error {
	if isFinite(v) && v >= lo && v <= hi {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and in its stated range"}
}
