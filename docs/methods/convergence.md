# Methods: convergence

## series_sum_st

**Definition.** It adds the terms `t_0, t_1, ...` in order into the partial sum `S_k`. After each term it stops when `|t_k| <= rel_tol * |S_k|` and gives `(S_k, k + 1)`. The terms and the sum have no unit; the caller scales them.

Steps of the code: check `rel_tol` finite and > 0 and `max_terms >= 1`; add each term, rejecting a term or a sum that is not finite; test the stop rule; when no stop rule holds in `max_terms` terms, give an error and no partial sum. The error of the sum is about the size of the tail; the last term does not bound the tail of a slowly converging series.

## series_sum_aitken

Calculates the sum of a series with the Aitken delta-squared process.

Equation: `S'_k = S_k - (S_k - S_{k-1})^2 / (S_k - 2 S_{k-1} + S_{k-2})` from three partial sums. The code stops when two successive `S'` agree to `rel_tol` and gives the last `S'` and the number of terms used. It is exact for a geometric sequence of partial sums.

Range: `rel_tol` finite and > 0, `max_terms >= 3`, every term and sum finite; no stop within `max_terms` gives an error.

**Derivation.** Suppose three partial sums have an exact geometric
remainder `S_k=S+c r^k`, with `r!=1`. Then
`d1=S_k-S_(k-1)=c r^(k-1)(r-1)` and
`dd=S_k-2S_(k-1)+S_(k-2)=c r^(k-2)(r-1)^2`.
For nonzero `dd`, division gives `d1^2/dd=c r^k`, so
`S_k-d1^2/dd=S`. This proves exact extrapolation for a geometric
remainder; it does not prove convergence for arbitrary input sequences.
For remainders approaching a fixed ratio of magnitude below one the
leading geometric component is removed. In the implementation the first
estimate is made after three terms, and at least two estimates are needed
to stop: `abs(est-old)<=rel_tol*abs(est)`.
If `dd=0`, the estimate is the unmodified partial sum, avoiding division
by zero; a zero newer estimate requires exact agreement. Terms, partial
sums and estimates must all be finite, `rel_tol>0`, `max_terms>=3`.
The returned count includes every consumed term. Exhaustion, including
three terms with only one estimate, is an error rather than a claimed
converged sum. An all-zero sequence stops on the fourth term.
