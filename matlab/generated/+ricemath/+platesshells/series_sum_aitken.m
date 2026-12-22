function result = series_sum_aitken(max_terms, rel_tol, term)
%SERIES_SUM_AITKEN Sum term(k) from k = 0 with Aitken delta-squared (A2).
%   result = ricemath.platesshells.series_sum_aitken(max_terms, rel_tol, term)
%
% Inputs (numeric scalars are converted to double; no array expansion):
%   max_terms: integer scalar, 1..2^32-1 for ST, 3..2^32-1 for Aitken
%   rel_tol: finite positive relative tolerance (dimensionless scalar)
%   term: function handle: term(k), with k counted from zero; one real finite scalar
%
% Outputs:
%   result: struct with the fields sum, terms (the C field names).
%   sum: dimensionless double; terms: number used (double integer).
%   Only the double precision C export is available.
%   A callback exception is rethrown after the C call returns.
%   Invalid input, a non-finite sum, or no stop rule gives invalid_input.
%   ST is not a divergence test; check convergence separately.
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('series_sum_aitken', max_terms, rel_tol, term);
end
