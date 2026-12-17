package platesshells

// SeriesSumST sums term(0) + term(1) + ... with the small-term stop (method ST, as the
// Rust series_sum_st): stop after term k when |term(k)| <= relTol*|sum|. Not a divergence test.
// Returns the sum and the number of terms used.
func SeriesSumST[T Float](maxTerms uint32, relTol T, term func(k uint32) T) (sum T, terms uint32, err error) {
	if err := checkRelTol(relTol); err != nil {
		return 0, 0, err
	}
	if maxTerms == 0 {
		return 0, 0, &InvalidInputError{Name: "max_terms", Reason: "must be at least 1"}
	}
	for k := range maxTerms {
		t := term(k)
		if err := checkFinite("term", t); err != nil {
			return 0, 0, err
		}
		sum += t
		if err := checkFinite("sum", sum); err != nil {
			return 0, 0, err
		}
		if abs(t) <= relTol*abs(sum) {
			return sum, k + 1, nil
		}
	}
	return 0, 0, &InvalidInputError{Name: "max_terms", Reason: "no stop rule holds within max_terms terms"}
}

// SeriesSumAitken sums the series with Aitken delta-squared extrapolation (method A2, as the
// Rust series_sum_aitken). Stops when two successive extrapolated values agree to relTol.
// Needs maxTerms >= 3. Not a divergence test. Returns the sum and the number of terms used.
func SeriesSumAitken[T Float](maxTerms uint32, relTol T, term func(k uint32) T) (sum T, terms uint32, err error) {
	if err := checkRelTol(relTol); err != nil {
		return 0, 0, err
	}
	if maxTerms < 3 {
		return 0, 0, &InvalidInputError{Name: "max_terms", Reason: "Aitken needs at least 3 terms"}
	}
	var prev1, prev2, last T
	haveLast := false
	for k := range maxTerms {
		t := term(k)
		if err := checkFinite("term", t); err != nil {
			return 0, 0, err
		}
		sum += t
		if err := checkFinite("sum", sum); err != nil {
			return 0, 0, err
		}
		if k >= 2 {
			d1 := sum - prev1
			dd := sum - T(2*prev1) + prev2
			est := sum
			if dd != 0 {
				est = sum - T(d1*d1)/dd
			}
			if err := checkFinite("extrapolated sum", est); err != nil {
				return 0, 0, err
			}
			if haveLast && abs(est-last) <= relTol*abs(est) {
				return est, k + 1, nil
			}
			last, haveLast = est, true
		}
		prev2, prev1 = prev1, sum
	}
	return 0, 0, &InvalidInputError{Name: "max_terms", Reason: "extrapolated sums do not agree within max_terms terms"}
}

// checkRelTol requires relTol finite and greater than 0.
func checkRelTol[T Float](relTol T) error {
	if err := checkFinite("rel_tol", relTol); err != nil {
		return err
	}
	return checkPositive("rel_tol", relTol)
}
