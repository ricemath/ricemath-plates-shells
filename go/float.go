package platesshells

import "math"

// Helpers of the Rust Float trait that the code uses. fmin, fmax and isFinite are exact as
// libm, also for float32. Wrappers with another algorithm than libm (ln, hypot, exp, sin and
// the like; for float32 computed in float64, rounded once) are added with the first function
// that needs them, so results agree with the Rust within the fixture tolerances.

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
