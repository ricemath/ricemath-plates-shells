package platesshells

import "math"

// Helpers of the Rust Float trait. isFinite is exact as libm, also for float32. Wrappers of
// other algorithms than libm (ln, exp, sin; float64, rounded once) come with their first user.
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
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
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
