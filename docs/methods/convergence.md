# Methods: convergence

## series_sum_st

**Definition.** It adds the terms `t_0, t_1, ...` in order into the partial sum `S_k`. After each term it stops when `|t_k| <= rel_tol * |S_k|` and gives `(S_k, k + 1)`. The terms and the sum have no unit; the caller scales them.

Steps of the code: check `rel_tol` finite and > 0 and `max_terms >= 1`; add each term, rejecting a term or a sum that is not finite; test the stop rule; when no stop rule holds in `max_terms` terms, give an error and no partial sum. The error of the sum is about the size of the tail; the last term does not bound the tail of a slowly converging series.

## series_sum_aitken

Calculates the sum of a series with the Aitken delta-squared process.

Equation: `S'_k = S_k - (S_k - S_{k-1})^2 / (S_k - 2 S_{k-1} + S_{k-2})` from three partial sums. The code stops when two successive `S'` agree to `rel_tol` and gives the last `S'` and the number of terms used. It is exact for a geometric sequence of partial sums.

Range: `rel_tol` finite and > 0, `max_terms >= 3`, every term and sum finite; no stop within `max_terms` gives an error.

Source: A. C. Aitken, 1926. No text of it was read, so there is no locator. Open gap.
