package platesshells

import "math"

// abs and finite/NaN checks are exact; sqrt is correctly rounded (float32 via float64).
// The other math wrappers use Go algorithms rather than Rust libm, evaluated in float64
// and converted back to T for float32. Fixture tolerances cover rounding differences.
func is32[T Float]() bool { return float64(fromF64[T](1<<24+1)) != 1<<24+1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(math.Ldexp(1, -23))
	}
	return T(math.Ldexp(1, -52))
}
func fromF64[T Float](v float64) T { return T(v) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln_1p[T Float](x T) T         { return T(math.Log1p(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func exp_m1[T Float](x T) T        { return T(math.Expm1(float64(x))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func lnRatio[T Float](x, y T) T {
	if 0.5*y <= x && x <= 2*y {
		return ln_1p((x - y) / y)
	}
	return ln(x / y)
}
func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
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
