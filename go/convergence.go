package platesshells

// SeriesSumST sums the series term(0) + term(1) + ... with the small-term stop
// (method ST, the port of the Rust series_sum_st). The sum stops after term k
// when |term(k)| <= relTol*|sum|. It gives the sum and the number of terms used.
// It is not a divergence test: a slowly divergent series can satisfy the rule.
// Units are dimensionless. InvalidInputError checks "rel_tol" finite and greater
// than 0, then "max_terms" >= 1, then each term and the running sum finite. When no
// stop rule holds within max_terms terms it gives an InvalidInputError named
// "max_terms".
func SeriesSumST[T Float](maxTerms uint32, relTol T, term func(k uint32) T) (T, uint32, error) {
	if err := checkRelTol("rel_tol", relTol); err != nil {
		return 0, 0, err
	}
	if maxTerms == 0 {
		return 0, 0, &InvalidInputError{Name: "max_terms", Reason: "must be at least 1"}
	}
	var sum T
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

// SeriesSumAitken sums the series term(0) + term(1) + ... with Aitken
// delta-squared extrapolation (method A2, the port of the Rust series_sum_aitken).
// After the third term the extrapolated value of the last three partial sums is
// p(n) - (p(n)-p(n-1))^2/(p(n)-2p(n-1)+p(n-2)), or p(n) when the denominator is 0.
// The sum stops when two successive extrapolated values differ by at most relTol
// times the newer one. It gives the extrapolated sum and the number of terms used.
// It is not a divergence test. Units are dimensionless. InvalidInputError checks
// "rel_tol" finite and greater than 0, then "max_terms" >= 3, then each term and the
// running sum finite. When the extrapolated values do not agree within max_terms
// terms it gives an InvalidInputError named "max_terms".
func SeriesSumAitken[T Float](maxTerms uint32, relTol T, term func(k uint32) T) (T, uint32, error) {
	if err := checkRelTol("rel_tol", relTol); err != nil {
		return 0, 0, err
	}
	if maxTerms < 3 {
		return 0, 0, &InvalidInputError{Name: "max_terms", Reason: "Aitken needs at least 3 terms"}
	}
	var sum, prev1, prev2, last T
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

// checkRelTol checks the relative tolerance of both methods: finite and greater than 0.
func checkRelTol[T Float](name string, relTol T) error {
	if err := checkFinite(name, relTol); err != nil {
		return err
	}
	return checkPositive(name, relTol)
}
